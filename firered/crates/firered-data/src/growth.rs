//! Pokémon growth: experience gain, level-up (stat recompute + learn moves),
//! evolution, and IV generation — following the decomp:
//!
//! - exp gain: `expYield * level / 7` (battle_script_commands.c:3166)
//! - growth curves: experience_tables.h formulas (MEDIUM_SLOW / MEDIUM_FAST /
//!   FAST / SLOW / ERRATIC / FLUCTUATING)
//! - learn: level_up_learnsets.h LEVEL_UP_MOVE(level, move)
//! - evolve: evolution.h EVO_LEVEL / EVO_ITEM

use crate::pokedex::{Mon, Pokedex};
use serde::Deserialize;

pub static GROWTH_JSON: &str = include_str!("../../../assets/growth.json");

include!(concat!(env!("OUT_DIR"), "/static_growth.rs"));

#[derive(Deserialize, Clone, Debug)]
pub struct EvolutionEntry {
    pub kind: String,
    pub param: String,
    pub to: String,
}

impl EvolutionEntry {
    pub fn is_level(&self, level: u8) -> bool {
        self.kind == "EVO_LEVEL"
            && self.param.parse::<u8>().map(|p| p <= level).unwrap_or(false)
    }

    pub fn is_item(&self, item_id: &str) -> bool {
        self.kind == "EVO_ITEM" && self.param == item_id
    }
}

#[inline]
fn level_ok_str(param: &str, level: u8) -> bool {
    param.parse::<u8>().map(|p| p <= level).unwrap_or(false)
}

/// What one recipient's exp did (`Cmd_getexp` cases 3-4, src/battle_script_commands.c:
/// 3238-3353 + the level-up pipeline).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExpResult {
    /// Levels gained (0 = the exp only filled the bar).
    pub levels: u8,
    /// The mon's level after the gain.
    pub level: u8,
    /// "Learned EMBER!" rows for the moves that fit a free slot.
    pub learned: Vec<String>,
    /// Moves a full moveset could not take: the caller asks the player
    /// through the summary's `PSS_MODE_SELECT_MOVE`.
    pub asks: Vec<String>,
    /// The species the new level opens: the caller plays the evolution scene
    /// (`TryEvolvePokemon`'s own gate is a *won* battle).
    pub evolves_to: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GrowthCurve {
    Fast = 0,
    MediumSlow = 1,
    Slow = 2,
    Erratic = 3,
    Fluctuating = 4,
    MediumFast = 5,
}

impl GrowthCurve {
    #[inline]
    fn from_name(s: &str) -> Self {
        match s {
            "GROWTH_FAST" => Self::Fast,
            "GROWTH_MEDIUM_SLOW" => Self::MediumSlow,
            "GROWTH_SLOW" => Self::Slow,
            "GROWTH_ERRATIC" => Self::Erratic,
            "GROWTH_FLUCTUATING" => Self::Fluctuating,
            _ => Self::MediumFast,
        }
    }

    #[inline]
    fn from_u8(id: u8) -> Self {
        match id {
            0 => Self::Fast,
            1 => Self::MediumSlow,
            2 => Self::Slow,
            3 => Self::Erratic,
            4 => Self::Fluctuating,
            _ => Self::MediumFast,
        }
    }

    #[cfg(test)]
    fn as_str(self) -> &'static str {
        match self {
            Self::Fast => "GROWTH_FAST",
            Self::MediumSlow => "GROWTH_MEDIUM_SLOW",
            Self::Slow => "GROWTH_SLOW",
            Self::Erratic => "GROWTH_ERRATIC",
            Self::Fluctuating => "GROWTH_FLUCTUATING",
            Self::MediumFast => "GROWTH_MEDIUM_FAST",
        }
    }
}

const fn compute_exp(curve: GrowthCurve, level: u8) -> u32 {
    if level == 0 {
        return 0;
    }
    if level == 1 {
        return 1;
    }
    let n = level as u32;
    let cube = n * n * n;
    match curve {
        GrowthCurve::Fast => 4 * cube / 5,
        GrowthCurve::MediumSlow => {
            let v = (6 * cube / 5) as i64 - 15 * (n * n) as i64 + 100 * n as i64 - 140;
            if v < 0 { 0 } else { v as u32 }
        }
        GrowthCurve::Slow => 5 * cube / 4,
        GrowthCurve::Erratic => {
            if n <= 50 {
                (100 - n) * cube / 50
            } else if n <= 68 {
                (150 - n) * cube / 100
            } else if n <= 98 {
                ((1911 - 10 * n) / 3) * cube / 500
            } else {
                (160 - n) * cube / 100
            }
        }
        GrowthCurve::Fluctuating => {
            if n <= 15 {
                ((n + 1) / 3 + 24) * cube / 50
            } else if n <= 36 {
                (n + 14) * cube / 50
            } else {
                (n / 2 + 32) * cube / 50
            }
        }
        GrowthCurve::MediumFast => cube,
    }
}

const fn build_curve_lut(curve: GrowthCurve) -> [u32; 101] {
    let mut lut = [0u32; 101];
    let mut lv = 0usize;
    while lv <= 100 {
        lut[lv] = compute_exp(curve, lv as u8);
        lv += 1;
    }
    lut
}

static EXP_TABLES: [[u32; 101]; 6] = [
    build_curve_lut(GrowthCurve::Fast),
    build_curve_lut(GrowthCurve::MediumSlow),
    build_curve_lut(GrowthCurve::Slow),
    build_curve_lut(GrowthCurve::Erratic),
    build_curve_lut(GrowthCurve::Fluctuating),
    build_curve_lut(GrowthCurve::MediumFast),
];

#[derive(Clone, Default)]
struct GrowthOverrides {
    learnsets: std::collections::BTreeMap<String, Vec<(u8, String)>>,
    evolutions: std::collections::BTreeMap<String, Vec<EvolutionEntry>>,
    growth_rate: std::collections::HashMap<String, GrowthCurve>,
    tmhm: std::collections::BTreeMap<String, Vec<u8>>,
}

#[derive(Clone, Default)]
pub struct Growth {
    overrides: Option<Box<GrowthOverrides>>,
}

/// Owned growth data for one species, shared by authoring previews and runtime catalogs.
#[derive(Clone, Debug, Deserialize)]
pub struct SpeciesGrowth {
    pub growth_rate: String,
    pub learnset: Vec<(u8, String)>,
    pub evolutions: Vec<EvolutionEntry>,
    pub machines: Vec<u8>,
}

#[inline]
fn static_species_growth(species: &str) -> Option<&'static StaticSpeciesGrowth> {
    STATIC_GROWTH
        .binary_search_by_key(&species, |row| row.species)
        .ok()
        .map(|i| &STATIC_GROWTH[i])
}

impl Growth {
    /// Immutable default catalog; callers clone the Arc, never a process-global mutable table.
    pub fn shared() -> std::sync::Arc<Self> {
        static SHARED: std::sync::OnceLock<std::sync::Arc<Growth>> = std::sync::OnceLock::new();
        SHARED.get_or_init(|| std::sync::Arc::new(Self::load())).clone()
    }

    pub(crate) fn apply_species(&mut self, name: String, data: SpeciesGrowth) {
        let ov = self
            .overrides
            .get_or_insert_with(|| Box::new(GrowthOverrides::default()));
        ov.learnsets.insert(name.clone(), data.learnset);
        ov.evolutions.insert(name.clone(), data.evolutions);
        ov.growth_rate
            .insert(name.clone(), GrowthCurve::from_name(&data.growth_rate));
        ov.tmhm.insert(name, data.machines);
    }

    pub fn load() -> Self {
        Self { overrides: None }
    }

    #[inline]
    fn curve_for(&self, species: &str) -> GrowthCurve {
        if let Some(ov) = &self.overrides {
            if let Some(&c) = ov.growth_rate.get(species) {
                return c;
            }
        }
        static_species_growth(species)
            .map(|r| GrowthCurve::from_u8(r.curve))
            .unwrap_or(GrowthCurve::MediumFast)
    }

    /// Iterate evolution `(kind, param, to)` triples for `species` without heap allocation.
    fn with_evolutions<R>(
        &self,
        species: &str,
        f: impl FnOnce(&mut dyn Iterator<Item = (&str, &str, &str)>) -> R,
    ) -> Option<R> {
        if let Some(ov) = &self.overrides {
            if let Some(entries) = ov.evolutions.get(species) {
                let mut iter = entries
                    .iter()
                    .map(|e| (e.kind.as_str(), e.param.as_str(), e.to.as_str()));
                return Some(f(&mut iter));
            }
        }
        let row = static_species_growth(species)?;
        if row.evolutions.is_empty() {
            return None;
        }
        let mut iter = row.evolutions.iter().copied();
        Some(f(&mut iter))
    }

    /// TM/HM compatibility (decomp sTMHMLearnsets): machine 1..58 — TM01..50
    /// then HM51..58. Unknown species learn nothing.
    pub fn can_learn_machine(&self, species: &str, machine: u8) -> bool {
        if let Some(ov) = &self.overrides {
            if let Some(list) = ov.tmhm.get(species) {
                return list.contains(&machine);
            }
        }
        if machine >= 64 {
            return false;
        }
        static_species_growth(species)
            .map(|r| (r.tmhm_mask & (1u64 << machine)) != 0)
            .unwrap_or(false)
    }

    /// Cumulative exp at `level` for a species' growth rate (Gen III formulas
    /// from experience_tables.h).
    #[inline]
    pub fn exp_for_level(&self, species: &str, level: u8) -> u32 {
        let curve = self.curve_for(species);
        if level <= 100 {
            EXP_TABLES[curve as usize][level as usize]
        } else {
            compute_exp(curve, level)
        }
    }

    /// Resolve a mon's level (1..=100) from cumulative exp via binary search
    /// on the precomputed growth curve table.
    #[inline]
    pub fn level_from_exp(&self, species: &str, exp: u32) -> u8 {
        let curve = self.curve_for(species);
        let lut = &EXP_TABLES[curve as usize];
        lut[1..=100].partition_point(|&req| req <= exp).max(1) as u8
    }

    /// Cumulative exp for a growth rate (decomp constant like
    /// "GROWTH_ERRATIC"). All curves follow src/data/pokemon/experience_tables.h
    /// with C integer-division order (multiply first, then truncate).
    #[inline]
    pub fn exp_for_growth(growth: &str, level: u8) -> u32 {
        let curve = GrowthCurve::from_name(growth);
        if level <= 100 {
            EXP_TABLES[curve as usize][level as usize]
        } else {
            compute_exp(curve, level)
        }
    }

    /// GetEggSpecies (daycare.c:647): walk backwards up the evolution
    /// chain at most five times — the egg is the baby-most form of the
    /// line (Pikachu → Pichu; Raichu → Pichu).
    pub fn baby_species(&self, species: &str) -> String {
        let mut cur = species.to_string();
        for _ in 0..5 {
            let mut found: Option<String> = None;
            if let Some(ov) = &self.overrides {
                for (j, entries) in &ov.evolutions {
                    if entries.iter().any(|e| e.to == cur) {
                        found = Some(j.clone());
                        break;
                    }
                }
            }
            if found.is_none() {
                for row in STATIC_GROWTH {
                    if self
                        .overrides
                        .as_ref()
                        .is_some_and(|ov| ov.evolutions.contains_key(row.species))
                    {
                        continue;
                    }
                    if row.evolutions.iter().any(|&(_, _, to)| to == cur) {
                        found = Some(row.species.to_string());
                        break;
                    }
                }
            }
            match found {
                Some(prev) => cur = prev,
                None => break,
            }
        }
        cur
    }

    /// Exp earned from fainting a wild mon: `expYield * level / 7`.
    pub fn exp_gain(&self, exp_yield: u16, level: u8) -> u32 {
        ((exp_yield as u32 * level as u32) / 7).max(1)
    }

    /// Recompute all stats from species base + the mon's level/IVs/EVs/
    /// nature (CalculateMonStats core). SHEDINJA's max HP pins to 1;
    /// DEOXYS battle-ready mons use the FRLG ATTACK forme (GetDeoxysStat,
    /// same rule as Mon::new_with_ivs).
    pub fn recalc_stats(&self, mon: &mut Mon, dex: &Pokedex) {
        let old_max_hp = mon.max_hp;
        let s = dex.species(&mon.species).unwrap(); // exists by construction
        if s.base_hp > 0 {
            let (b_hp, b_atk, b_def, b_spe, b_spa, b_spd) = if mon.species == "DEOXYS" {
                (50, 180, 20, 150, 180, 20)
            } else {
                (
                    s.base_hp,
                    s.base_atk,
                    s.base_def,
                    s.base_speed,
                    s.base_spatk,
                    s.base_spdef,
                )
            };
            let max_hp = if mon.species == "SHEDINJA" {
                1
            } else {
                stat_hp_full(b_hp, mon.level, mon.ivs[0], mon.evs[0])
            };
            mon.max_hp = max_hp;
            // `CalculateMonStats`'s own HP rule (src/pokemon.c:2167-2178):
            // the current HP rises with the max it just gained — the level-up
            // "you gain N HP" every player knows — while a fainted mon stays
            // down and SHEDINJA keeps its one HP.
            if mon.hp > 0 && mon.max_hp > old_max_hp {
                mon.hp = (mon.hp + (mon.max_hp - old_max_hp)).min(mon.max_hp);
            }
            if mon.hp > mon.max_hp {
                mon.hp = max_hp;
            }
            mon.attack = stat_other_full(b_atk, mon.level, mon.ivs[1], mon.evs[1], mon.nature, 0);
            mon.defense = stat_other_full(b_def, mon.level, mon.ivs[2], mon.evs[2], mon.nature, 1);
            mon.speed = stat_other_full(b_spe, mon.level, mon.ivs[3], mon.evs[3], mon.nature, 2);
            mon.sp_atk = stat_other_full(b_spa, mon.level, mon.ivs[4], mon.evs[4], mon.nature, 3);
            mon.sp_def = stat_other_full(b_spd, mon.level, mon.ivs[5], mon.evs[5], mon.nature, 4);
        }
    }

    /// Moves learned at `level` (level <= lv), in learnset order.
    pub fn moves_at_level(&self, species: &str, level: u8) -> Vec<&str> {
        if let Some(ov) = &self.overrides {
            if let Some(v) = ov.learnsets.get(species) {
                return v
                    .iter()
                    .take_while(|(lv, _)| *lv <= level)
                    .map(|(_, m)| m.as_str())
                    .collect();
            }
        }
        static_species_growth(species)
            .map(|r| {
                r.learnset
                    .iter()
                    .take_while(|(lv, _)| *lv <= level)
                    .map(|&(_, m)| m)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The moves a mon created at `level` starts with: `CreateBoxMon`'s last
    /// line is `GiveBoxMonInitialMoveset(boxMon)` (src/pokemon.c:1861, :2265),
    /// which walks the level-up table in order and hands each row at or below
    /// the level to `GiveMoveToBoxMon` (:2213).  That one *skips a move the mon
    /// already knows* (`MON_ALREADY_KNOWS_MOVE`) and, when all four slots are
    /// taken, drops the first slot for the newcomer
    /// (`DeleteFirstMoveAndGiveMoveToBoxMon`, :2347) — so a species whose table
    /// lists the same move twice (METAPOD/KAKUNA's HARDEN at 1 and 7,
    /// SMEARGLE's SKETCH every ten levels) keeps it *once*, and a table longer
    /// than four rows keeps the last four *distinct* rows.
    ///
    /// Taking the raw learnset tail instead (`.rev().take(4).rev()`, what
    /// `start_wild_battle` and `TrainerDb::build_party` did before M1011)
    /// invents duplicate slots the ROM never had: measured against the ROM at
    /// KAKUNA L7 (Viridian Forest's BUG CATCHER DOUG), KAKUNA L9 and SMEARGLE
    /// L24 (wild) the port would have handed out two HARDEN / three SKETCH.
    pub fn initial_moveset_at_level(&self, species: &str, level: u8) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for mv in self.moves_at_level(species, level) {
            if out.contains(&mv) {
                continue;
            }
            if out.len() == 4 {
                out.remove(0);
            }
            out.push(mv);
        }
        out
    }

    /// The rows a species' table lists for exactly `level` (ordinary level-up
    /// and evolution, `MonTryLearningNewMove`'s `(lv << 9) == level << 9`
    /// scan, src/pokemon.c:2298-2307).
    pub fn moves_at_exact_level(&self, species: &str, level: u8) -> Vec<String> {
        if let Some(ov) = &self.overrides {
            if let Some(v) = ov.learnsets.get(species) {
                return v
                    .iter()
                    .filter(|(lv, _)| *lv == level)
                    .map(|(_, m)| m.clone())
                    .collect();
            }
        }
        static_species_growth(species)
            .map(|r| {
                r.learnset
                    .iter()
                    .filter(|(lv, _)| *lv == level)
                    .map(|&(_, m)| m.to_string())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The MOVE MANIAC's list for a mon (`GetMoveRelearnerMoves`,
    /// pokemon.c:5741): every level-up move the species learns at or below
    /// the mon's level that the mon does NOT currently know, in learnset
    /// order, deduplicated — not just the moves it once forgot.
    pub fn relearner_moves(&self, species: &str, level: u8, known: &[String]) -> Vec<&str> {
        let current: Vec<&str> = known.iter().map(String::as_str).collect();
        let mut out: Vec<&str> = Vec::new();
        for mv in self.moves_at_level(species, level) {
            if current.contains(&mv) || out.contains(&mv) {
                continue;
            }
            out.push(mv);
        }
        out
    }

    #[cfg(test)]
    pub(crate) fn learnset_rows(&self, species: &str) -> Option<Vec<(u8, String)>> {
        if let Some(ov) = &self.overrides {
            if let Some(v) = ov.learnsets.get(species) {
                return Some(v.clone());
            }
        }
        static_species_growth(species).map(|r| {
            r.learnset
                .iter()
                .map(|&(lv, m)| (lv, m.to_string()))
                .collect()
        })
    }

    /// Evolution at `level` (EVO_LEVEL with `param <= level`, decomp
    /// GetEvolutionTargetSpecies), if any.
    pub fn evolve_at_level(&self, species: &str, level: u8) -> Option<String> {
        self.with_evolutions(species, |entries| {
            for (kind, param, to) in entries {
                if kind == "EVO_LEVEL" && level_ok_str(param, level) {
                    return Some(to.to_string());
                }
            }
            None
        })
        .flatten()
    }

    /// Item-triggered evolution (EVO_ITEM): `item_id` is the decomp constant
    /// ("ITEM_THUNDER_STONE"). None when the species doesn't evolve that way.
    pub fn evolve_at_item(&self, species: &str, item_id: &str) -> Option<String> {
        self.with_evolutions(species, |entries| {
            for (kind, param, to) in entries {
                if kind == "EVO_ITEM" && param == item_id {
                    return Some(to.to_string());
                }
            }
            None
        })
        .flatten()
    }

    /// One recipient's share of a battle's exp, applied to the party record
    /// (`gPlayerParty[i]` is what `Cmd_getexp` writes,
    /// src/battle_script_commands.c:3242-3353): the exp, the level-ups it buys
    /// with their stat recompute and friendship growth, the moves a level
    /// owes, and the evolution the new level opens (`GetEvolutionTargetSpecies`
    /// — the scene itself belongs to the caller, `TryEvolvePokemon`).
    pub fn grant_exp(&self, mon: &mut Mon, gained: u32, dex: &Pokedex) -> ExpResult {
        mon.exp = mon.exp.saturating_add(gained);
        let start_level = mon.level;
        let mut learned = Vec::new();
        let mut asks = Vec::new();
        let mut evolves_to = None;
        while mon.level < 100 {
            let next_needed = self.exp_for_level(&mon.species, mon.level + 1);
            if mon.exp < next_needed {
                break;
            }
            let (l, a) = self.apply_level_up_asking(mon, dex, mon.level + 1);
            learned.extend(l);
            asks.extend(a);
            // `AdjustFriendship(&gPlayerParty[...], FRIENDSHIP_EVENT_GROW_LEVEL)`
            // once per level gained: +5 below 100, +3 below 200, +2 above, plus
            // Soothe Bell ×1.5 (floor) and Luxury Ball +1.
            apply_grow_level_friendship(mon, None);
            if let Some(evolved) = self.evolve_normal_target(mon) {
                evolves_to = Some(evolved);
            }
        }
        ExpResult {
            levels: mon.level - start_level,
            level: mon.level,
            learned,
            asks,
            evolves_to,
        }
    }

    /// Level a mon up to `new_level`, recomputing stats and learning moves.
    /// Returns the moves learned along the way (in order).
    pub fn apply_level_up(&self, mon: &mut Mon, dex: &Pokedex, new_level: u8) -> Vec<String> {
        self.level_up_pipeline(mon, dex, new_level, true).0
    }

    /// The same pipeline with the player in the loop
    /// (`gText_PkmnNeedsToReplaceMove`): a move learned while all four slots
    /// are full comes back in the second list *instead of* replacing the
    /// oldest one, for the caller to place through the summary's
    /// `PSS_MODE_SELECT_MOVE` (battle_script_commands.c:5194's
    /// `ShowSelectMovePokemonSummaryScreen`).
    pub fn apply_level_up_asking(
        &self,
        mon: &mut Mon,
        dex: &Pokedex,
        new_level: u8,
    ) -> (Vec<String>, Vec<String>) {
        self.level_up_pipeline(mon, dex, new_level, false)
    }

    fn level_up_pipeline(
        &self,
        mon: &mut Mon,
        dex: &Pokedex,
        new_level: u8,
        replace_oldest: bool,
    ) -> (Vec<String>, Vec<String>) {
        let old = mon.level;
        mon.level = new_level;
        // Recompute stats at the new level from the mon's identity.
        self.recalc_stats(mon, dex);
        // Learn any new moves between old+1..new_level.
        self.learn_moves_in_range(mon, dex, old + 1, new_level, replace_oldest)
    }

    /// The evolution scene's own learn step
    /// (`MonTryLearningNewMove(mon, TRUE)`, src/evolution_scene.c:781-831):
    /// once the species has flipped, the *new* species' table is consulted
    /// again at the level the mon already has — which is where a Caterpie
    /// that became Butterfree at 10 picks up CONFUSION. A full moveset comes
    /// back in the second list for the player's slot pick, exactly like a
    /// level-up learn.
    pub fn learn_moves_at_current_level(
        &self,
        mon: &mut Mon,
        dex: &Pokedex,
    ) -> (Vec<String>, Vec<String>) {
        let level = mon.level;
        // Exactly this level's rows: `MonTryLearningNewMove`'s scan matches
        // `(lv << 9) == level << 9` (src/pokemon.c:2298-2307), so a move from
        // an earlier level that was once declined is NOT offered again here.
        let rows: Vec<String> = self.moves_at_exact_level(&mon.species, level);
        let (mut learned, mut pending) = (Vec::new(), Vec::new());
        for mv in &rows {
            Self::place_level_move(mon, dex, mv, false, &mut learned, &mut pending);
        }
        (learned, pending)
    }

    fn learn_moves_in_range(
        &self,
        mon: &mut Mon,
        dex: &Pokedex,
        from: u8,
        to: u8,
        replace_oldest: bool,
    ) -> (Vec<String>, Vec<String>) {
        let mut learned = Vec::new();
        let mut pending = Vec::new();
        for lv in from..=to {
            // MonTryLearningNewMove scans only rows equal to this level.
            // Earlier declined/deleted moves belong to the Move Reminder;
            // replaying the cumulative table also repeats full-set asks at
            // every level within one EXP award.
            let rows = self.moves_at_exact_level(&mon.species, lv);
            for mv in &rows {
                Self::place_level_move(mon, dex, mv, replace_oldest, &mut learned, &mut pending);
            }
        }
        (learned, pending)
    }

    /// One level-up move the mon is owed: a free slot takes it, a full set
    /// either replaces the oldest slot or comes back in `pending` for the
    /// player's pick. A move it already knows is dropped (the ROM's
    /// MON_ALREADY_KNOWS_MOVE).
    fn place_level_move(
        mon: &mut Mon,
        dex: &Pokedex,
        name: &str,
        replace_oldest: bool,
        learned: &mut Vec<String>,
        pending: &mut Vec<String>,
    ) {
        use crate::pokedex::GiveMoveError;
        let pp = dex.move_(name).map(|mv| mv.pp).unwrap_or(0);
        match mon.give_level_move(name, pp) {
            Ok(_) => {}
            Err(GiveMoveError::AlreadyKnown) => return,
            Err(GiveMoveError::Full) if replace_oldest => {
                let old_name = mon.remove_move_slot(0).expect("full moveset").0;
                if !mon.known_moves.contains(&old_name) {
                    mon.known_moves.push(old_name);
                }
                mon.moves.push((name.to_string(), pp));
            }
            Err(GiveMoveError::Full) => {
                pending.push(name.to_string());
                return;
            }
        }
        learned.push(name.to_string());
    }

    /// Trigger evolution at level-up; returns the new species when it happens.
    pub fn evolve(&self, mon: &mut Mon, dex: &Pokedex) -> Option<String> {
        let new_species = self.evolve_normal_target(mon)?;
        self.evolve_to(mon, dex, &new_species);
        Some(new_species)
    }

    /// EVO_MODE_NORMAL (pokemon.c GetEvolutionTargetSpecies, case 0): the
    /// level-up evolution checks. Every entry is evaluated (the decomp
    /// overwrites `targetSpecies` without breaking); the level/branch
    /// conditions are mutually exclusive for the real table. An EVERSTONE
    /// (HOLD_EFFECT_PREVENT_EVOLVE) blocks the whole mode. FRLG deliberately
    /// dead: EVO_FRIENDSHIP_DAY/NIGHT are commented out in the decomp (no
    /// RTC), so Espeon/Umbreon are unobtainable — and EVO_LEVEL_SHEDINJA has
    /// no case at all (the shell is granted separately by CreateShedinja).
    pub fn evolve_normal_target(&self, mon: &Mon) -> Option<String> {
        if mon.held_behavior() == Some("EVERSTONE") {
            return None;
        }
        self.with_evolutions(&mon.species, |entries| {
            let mut target = None;
            for (kind, param, to) in entries {
                let hit = match kind {
                    "EVO_FRIENDSHIP" => mon.friendship >= 220,
                    // FR/LG removed the time of day evolutions due to no RTC.
                    "EVO_FRIENDSHIP_DAY" | "EVO_FRIENDSHIP_NIGHT" => false,
                    "EVO_LEVEL" => level_ok_str(param, mon.level),
                    "EVO_LEVEL_ATK_GT_DEF" => {
                        level_ok_str(param, mon.level) && mon.attack > mon.defense
                    }
                    "EVO_LEVEL_ATK_EQ_DEF" => {
                        level_ok_str(param, mon.level) && mon.attack == mon.defense
                    }
                    "EVO_LEVEL_ATK_LT_DEF" => {
                        level_ok_str(param, mon.level) && mon.attack < mon.defense
                    }
                    // Wurmple's split: upper personality % 10 (<= 4 = Silcoon).
                    "EVO_LEVEL_SILCOON" => {
                        level_ok_str(param, mon.level) && (mon.personality >> 16) % 10 <= 4
                    }
                    "EVO_LEVEL_CASCOON" => {
                        level_ok_str(param, mon.level) && (mon.personality >> 16) % 10 > 4
                    }
                    "EVO_LEVEL_NINJASK" => level_ok_str(param, mon.level),
                    "EVO_BEAUTY" => param.parse::<u8>().map(|p| p <= mon.beauty).unwrap_or(false),
                    _ => false,
                };
                if hit {
                    target = Some(to.to_string());
                }
            }
            target
        })
        .flatten()
    }

    pub fn evolve_trade(&self, mon: &mut Mon, national_dex: bool) -> Option<String> {
        if mon.held_behavior() == Some("EVERSTONE") {
            return None;
        }
        let (target, consume_item) = self.with_evolutions(&mon.species, |entries| {
            let mut target = None;
            let mut consume_item = false;
            for (kind, param, to) in entries {
                match kind {
                    "EVO_TRADE" => target = Some(to.to_string()),
                    "EVO_TRADE_ITEM" => {
                        let held = mon.held_item.as_deref().unwrap_or("");
                        let held = held.strip_prefix("ITEM_").unwrap_or(held);
                        let required = param.strip_prefix("ITEM_").unwrap_or(param);
                        let behavior = mon.held_behavior().unwrap_or(held);
                        let behavior = behavior.strip_prefix("ITEM_").unwrap_or(behavior);
                        if national_dex && (required == held || required == behavior) {
                            target = Some(to.to_string());
                            consume_item = true;
                        }
                    }
                    _ => {}
                }
            }
            (target, consume_item)
        })?;
        if let (Some(_), true) = (&target, consume_item) {
            mon.held_item = None;
        }
        target
    }

    pub fn evolve_trade_scene(&self, mon: &mut Mon, national_dex: bool) -> Option<String> {
        if mon.held_behavior() == Some("EVERSTONE") {
            return None;
        }
        let (target, consume_item) = self.with_evolutions(&mon.species, |entries| {
            let mut target = None;
            let mut consume_item = false;
            for (kind, param, to) in entries {
                match kind {
                    "EVO_TRADE" => target = Some(to.to_string()),
                    "EVO_TRADE_ITEM" => {
                        let held = mon.held_item.as_deref().unwrap_or("");
                        let held = held.strip_prefix("ITEM_").unwrap_or(held);
                        let required = param.strip_prefix("ITEM_").unwrap_or(param);
                        let behavior = mon.held_behavior().unwrap_or(held);
                        let behavior = behavior.strip_prefix("ITEM_").unwrap_or(behavior);
                        if required == held || required == behavior {
                            target = Some(to.to_string());
                            if national_dex {
                                consume_item = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            (target, consume_item)
        })?;
        if let (Some(_), true) = (&target, consume_item) {
            mon.held_item = None;
        }
        target
    }

    /// Change species on the existing mon, adding the HP-capacity difference
    /// and carrying the old moveset over (shared with the item path). The
    /// individual's identity travels with it (decomp keeps every mon-data
    /// field except species/stats): exp total, IVs, friendship, moves,
    /// shininess, held item, traded flag, personality, beauty.
    pub fn evolve_to(&self, mon: &mut Mon, dex: &Pokedex, new_species: &str) {
        // Native evolution changes species on the existing mon; its origin,
        // nickname, status, PP bonuses and all other identity survive.
        let old_species=mon.species.clone();
        let old_hp=mon.hp;let old_max=mon.max_hp;
        let mut derived=Mon::new(dex,new_species,mon.level,&[]);
        derived.apply_personality(mon.personality,dex);
        mon.species=new_species.into();
        mon.type_ids=derived.type_ids;mon.ability=derived.ability;mon.female=derived.female;
        if mon.nickname==old_species {mon.nickname.clear();}
        self.recalc_stats(mon,dex);
        // CalculateMonStats adds the HP-capacity difference, not an HP ratio.
        mon.hp=if old_hp==0 {0} else if new_species=="SHEDINJA" {1}
            else {old_hp.wrapping_add(mon.max_hp.wrapping_sub(old_max))};
    }
}

pub fn stat_hp(base: u16, level: u8) -> u16 {
    ((2 * base as u32) * level as u32 / 100 + level as u32 + 10) as u16
}

pub fn stat_other(base: u16, level: u8) -> u16 {
    ((2 * base as u32) * level as u32 / 100 + 5) as u16
}

/// IV-bearing mon stats: Gen III formula with explicit IVs (0..31 each,
/// EV 0). `n = 2*base + iv` (pokemon.c CalculateMonStats — IV is single
/// weighted inside the ×2 base term, not doubled).
pub fn stat_hp_iv(base: u16, level: u8, iv: u8) -> u16 {
    ((2 * base as u32 + iv as u32) * level as u32 / 100 + level as u32 + 10) as u16
}

pub fn stat_other_iv(base: u16, level: u8, iv: u8) -> u16 {
    ((2 * base as u32 + iv as u32) * level as u32 / 100 + 5) as u16
}

/// Nature table (pokemon.c sNatureStatTable): rows in decomp NATURE_*
/// order — HARDY, LONELY, BRAVE, ADAMANT, NAUGHTY, BOLD, DOCILE, RELAXED,
/// IMPISH, LAX, TIMID, HASTY, SERIOUS, JOLLY, NAIVE, MODEST, MILD, QUIET,
/// BASHFUL, RASH, CALM, GENTLE, SASSY, CAREFUL, QUIRKY. Columns
/// [Atk, Def, Spe, SpA, SpD] (HP is never nature-modified); +1 = ×110/100,
/// -1 = ×90/100.
pub const NATURE_TABLE: [[i8; 5]; 25] = [
    [0, 0, 0, 0, 0],    // HARDY
    [1, -1, 0, 0, 0],   // LONELY
    [1, 0, -1, 0, 0],   // BRAVE
    [1, 0, 0, -1, 0],   // ADAMANT
    [1, 0, 0, 0, -1],   // NAUGHTY
    [-1, 1, 0, 0, 0],   // BOLD
    [0, 0, 0, 0, 0],    // DOCILE
    [0, 1, -1, 0, 0],   // RELAXED
    [0, 1, 0, -1, 0],   // IMPISH
    [0, 1, 0, 0, -1],   // LAX
    [-1, 0, 1, 0, 0],   // TIMID
    [0, -1, 1, 0, 0],   // HASTY
    [0, 0, 0, 0, 0],    // SERIOUS
    [0, 0, 1, -1, 0],   // JOLLY
    [0, 0, 1, 0, -1],   // NAIVE
    [-1, 0, 0, 1, 0],   // MODEST
    [0, -1, 0, 1, 0],   // MILD
    [0, 0, -1, 1, 0],   // QUIET
    [0, 0, 0, 0, 0],    // BASHFUL
    [0, 0, 0, 1, -1],   // RASH
    [-1, 0, 0, 0, 1],   // CALM
    [0, -1, 0, 0, 1],   // GENTLE
    [0, 0, -1, 0, 1],   // SASSY
    [0, 0, 0, -1, 1],   // CAREFUL
    [0, 0, 0, 0, 0],    // QUIRKY
];

/// Decomp NATURE_* display names, indexed like [`NATURE_TABLE`].
pub const NATURE_NAMES: [&str; 25] = [
    "HARDY", "LONELY", "BRAVE", "ADAMANT", "NAUGHTY", "BOLD", "DOCILE",
    "RELAXED", "IMPISH", "LAX", "TIMID", "HASTY", "SERIOUS", "JOLLY",
    "NAIVE", "MODEST", "MILD", "QUIET", "BASHFUL", "RASH", "CALM", "GENTLE",
    "SASSY", "CAREFUL", "QUIRKY",
];

/// ModifyStatByNature: ×110/100 on +, ×90/100 on -, HP excluded.
/// `stat_index` 0 = Atk … 4 = SpD.
pub fn modify_by_nature(nature: u8, stat: u16, stat_index: usize) -> u16 {
    let row = NATURE_TABLE[(nature as usize) % 25];
    match row[stat_index % 5] {
        1 => (stat as u32 * 110 / 100) as u16,
        -1 => (stat as u32 * 90 / 100) as u16,
        _ => stat,
    }
}

/// The full Gen III non-HP stat (CalculateMonStats CALC_STAT): pre-nature
/// `(2*base + IV + EV/4) * level / 100 + 5`, then the nature modifier.
/// `stat_index` 0 = Atk … 4 = SpD.
pub fn stat_other_full(base: u16, level: u8, iv: u8, ev: u8, nature: u8, stat_index: usize) -> u16 {
    let n = ((2 * base as u32 + iv as u32 + ev as u32 / 4) * level as u32 / 100 + 5) as u16;
    modify_by_nature(nature, n, stat_index)
}

/// The full Gen III HP stat: `(2*base + IV + EV/4) * level / 100 + level + 10`
/// (never nature-modified).
pub fn stat_hp_full(base: u16, level: u8, iv: u8, ev: u8) -> u16 {
    ((2 * base as u32 + iv as u32 + ev as u32 / 4) * level as u32 / 100
        + level as u32
        + 10) as u16
}

/// `AdjustFriendship(..., FRIENDSHIP_EVENT_GROW_LEVEL)` (`src/pokemon.c:5440-5505`):
/// +5 (<100), +3 (<200), +2 (200+), scaled ×1.5 (floor) for SOOTHE_BELL /
/// hold-effect-46 Enigma Berry, then +1 for LUXURY_BALL (11) and +1 when
/// `current_section` matches `mon.met_location`.
pub fn apply_grow_level_friendship(mon: &mut Mon, current_section: Option<u8>) {
    if mon.is_egg || mon.is_bad_egg {
        return;
    }
    let mut delta: i32 = if mon.friendship < 100 {
        5
    } else if mon.friendship < 200 {
        3
    } else {
        2
    };
    let soothe = mon.held_behavior() == Some("SOOTHE_BELL")
        || (mon.held_item.as_deref() == Some("ENIGMA_BERRY")
            && mon
                .enigma_berry
                .as_ref()
                .is_some_and(|e| e.is_valid() && e.hold_effect == 46));
    if soothe {
        delta = 150 * delta / 100;
    }
    let mut next_f = i32::from(mon.friendship) + delta;
    if mon.pokeball == 11 {
        next_f += 1;
    }
    if let (Some(cur), Some(met)) = (current_section, mon.met_location) {
        if cur == met {
            next_f += 1;
        }
    }
    mon.friendship = next_f.clamp(0, 255) as u8;
}

/// `AdjustFriendshipOnBattleFaint` (`src/battle_script_commands.c:3092`):
/// when `opposing_level - mon_level >= 30`, applies `FRIENDSHIP_EVENT_FAINT_LARGE`
/// (-5 below 200, -10 at 200+); otherwise `FRIENDSHIP_EVENT_FAINT_SMALL` (-1).
pub fn battle_faint_friendship_loss(friendship: u8, mon_level: u8, opposing_level: u8) -> u8 {
    if opposing_level.saturating_sub(mon_level) >= 30 {
        if friendship >= 200 {
            10
        } else {
            5
        }
    } else {
        1
    }
}

/// Compatibility entry for a receiver that has never had PKRS.
pub fn gain_evs(evs: &mut [u8; 6], yield_: &[u8; 6], macho_brace: bool) {
    gain_evs_with_pokerus(evs, yield_, macho_brace, 0);
}

/// MonGainEVs (pokemon.c:5512): active or cured raw PKRS doubles the
/// species' effort yield, then MACHO_BRACE doubles it again. Apply the
/// total 510 and per-stat 255 caps in the original stat order.
pub fn gain_evs_with_pokerus(
    evs: &mut [u8; 6], yield_: &[u8; 6], macho_brace: bool, pokerus: u8,
) {
    let mut total: u32 = evs.iter().map(|&e| e as u32).sum();
    for i in 0..6 {
        if total >= 510 {
            break;
        }
        let mut inc = yield_[i] as u32;
        if pokerus != 0 {
            inc *= 2;
        }
        if macho_brace {
            inc *= 2;
        }
        if total + inc > 510 {
            inc = 510 - total;
        }
        if evs[i] as u32 + inc > 255 {
            inc = 255 - evs[i] as u32;
        }
        evs[i] += inc as u8;
        total += inc;
    }
}

/// Vitamin cap (EV_ITEM_RAISE_LIMIT): items may only push a stat to 100.
pub const EV_ITEM_RAISE_LIMIT: u8 = 100;

/// Rolling a wild mon's IVs (one draw per stat).
pub fn roll_ivs(rolls: [u32; 6]) -> [u8; 6] {
    let mut out = [0u8; 6];
    for (i, r) in rolls.iter().enumerate() {
        out[i] = (r % 32) as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_data_loads() {
        assert!(STATIC_GROWTH.iter().filter(|r| !r.learnset.is_empty()).count() > 380);
        assert!(STATIC_GROWTH.iter().filter(|r| !r.evolutions.is_empty()).count() > 150);
    }

    /// The starter's own row: `[SPECIES_BULBASAUR]` puts its brace on the
    /// next line, which an earlier extractor pattern missed — the entry then
    /// landed under a `NONE` key and BULBASAUR fell back to MEDIUM_FAST
    /// (species_info.h GROWTH_MEDIUM_SLOW is the real one).
    #[test]
    fn bulbasaur_growth_is_medium_slow() {
        let g = Growth::load();
        assert_eq!(g.curve_for("BULBASAUR").as_str(), "GROWTH_MEDIUM_SLOW");
        assert!(
            !STATIC_GROWTH.iter().any(|r| r.species == "NONE" && r.has_rate),
            "no placeholder row"
        );
        assert_eq!(
            STATIC_GROWTH.iter().filter(|r| r.has_rate).count(),
            386,
            "every species carries a rate"
        );
        // The curve difference is visible: medium-slow sits below medium-fast
        // at the same level (slower early growth).
        assert!(g.exp_for_level("BULBASAUR", 20) < g.exp_for_level("CHARMANDER", 20) + 1);
        assert!(g.exp_for_level("BULBASAUR", 20) < g.exp_for_level("RATTATA", 20));
    }

    #[test]
    fn charmander_learnset_and_evolution() {
        let g = Growth::load();
        let lv7 = g.moves_at_level("CHARMANDER", 7);
        assert!(lv7.contains(&"EMBER"));
        assert!(lv7.contains(&"SCRATCH"));
        assert!(!g.moves_at_level("CHARMANDER", 6).contains(&"EMBER"));
        let evo = g.evolve_at_level("CHARMANDER", 16);
        assert_eq!(evo.as_deref(), Some("CHARMELEON"));
        assert!(g.evolve_at_level("CHARMANDER", 15).is_none());
        // Rattata learns nothing at 1? (its learnset starts TACKLE 1)
        assert!(!g.moves_at_level("RATTATA", 1).is_empty());
    }

    /// `GiveBoxMonInitialMoveset` (src/pokemon.c:2265-2286) against the ROM's
    /// own party structures: every row below was read out of a live
    /// `gPlayerParty` / `gEnemyParty` with
    /// `tools/mgba/initial_moveset_probe.lua` (M1011, docs/regression-m1011
    /// §1) — a trainer battle, a wild encounter, or the lab's own `givemon`.
    /// The PP in the measurement is the ROM's `gBattleMoves[move].pp`, which
    /// this table's PP also is (checked for every move named here).
    #[test]
    fn initial_moveset_follows_give_box_mon_initial_moveset() {
        let g = Growth::load();
        // Fewer than four rows, no duplicates: the whole table, in order.
        assert_eq!(g.initial_moveset_at_level("PIDGEY", 4), ["TACKLE"]);
        assert_eq!(g.initial_moveset_at_level("CHARMANDER", 5), ["SCRATCH", "GROWL"]);
        assert_eq!(g.initial_moveset_at_level("SQUIRTLE", 5), ["TACKLE", "TAIL_WHIP"]);
        assert_eq!(
            g.initial_moveset_at_level("SPINARAK", 9),
            ["POISON_STING", "STRING_SHOT", "SCARY_FACE"]
        );
        // A row repeated at a later level is skipped, never a second slot:
        // KAKUNA's HARDEN at 1 and 7 (METAPOD's table is the same shape).
        assert_eq!(g.initial_moveset_at_level("KAKUNA", 7), ["HARDEN"]);
        assert_eq!(g.initial_moveset_at_level("KAKUNA", 9), ["HARDEN"]);
        assert_eq!(g.initial_moveset_at_level("METAPOD", 9), ["HARDEN"]);
        // …and SMEARGLE repeats its one move every ten levels.
        assert_eq!(g.initial_moveset_at_level("SMEARGLE", 24), ["SKETCH"]);
        // Exactly four rows fill the set (in learnset order).
        assert_eq!(
            g.initial_moveset_at_level("SPINARAK", 14),
            ["POISON_STING", "STRING_SHOT", "SCARY_FACE", "CONSTRICT"]
        );
        assert_eq!(
            g.initial_moveset_at_level("HERACROSS", 15),
            ["TACKLE", "LEER", "HORN_ATTACK", "ENDURE"]
        );
        // A fifth distinct row evicts the first (`DeleteFirstMoveAndGiveMove`
        // `ToBoxMon`): DODUO L24 drops PECK …
        assert_eq!(
            g.initial_moveset_at_level("DODUO", 24),
            ["GROWL", "PURSUIT", "FURY_ATTACK", "TRI_ATTACK"]
        );
        // … and RATICATE L27 does both — the duplicate QUICK_ATTACK is skipped
        // and TACKLE is evicted, which the raw learnset tail this replaced
        // could not do (it kept QUICK_ATTACK twice and lost TAIL_WHIP).
        assert_eq!(
            g.initial_moveset_at_level("RATICATE", 27),
            ["TAIL_WHIP", "QUICK_ATTACK", "HYPER_FANG", "SCARY_FACE"]
        );
        assert_eq!(
            g.moves_at_level("RATICATE", 27),
            ["TACKLE", "TAIL_WHIP", "QUICK_ATTACK", "QUICK_ATTACK", "HYPER_FANG", "SCARY_FACE"]
        );
        // M1013 read the *other* derivations of the same function out of the
        // live structures the same way (`tools/mgba/initial_moveset_paths_
        // probe.lua`; docs/regression-m1013 §1): the gift path (`givemon`) and
        // four in-game-trade mons, including the two tables whose rows repeat
        // (JYNX, ELECTRODE — the `MON_ALREADY_KNOWS_MOVE` skip in the flesh).
        assert_eq!(
            g.initial_moveset_at_level("EEVEE", 25),
            ["HELPING_HAND", "SAND_ATTACK", "GROWL", "QUICK_ATTACK"]
        );
        assert_eq!(
            g.initial_moveset_at_level("MR_MIME", 15),
            ["CONFUSION", "SUBSTITUTE", "MEDITATE", "DOUBLE_SLAP"]
        );
        assert_eq!(
            g.initial_moveset_at_level("MR_MIME", 20),
            ["MEDITATE", "DOUBLE_SLAP", "LIGHT_SCREEN", "REFLECT"]
        );
        assert_eq!(
            g.initial_moveset_at_level("NIDORAN_F", 20),
            ["TAIL_WHIP", "DOUBLE_KICK", "POISON_STING", "BITE"]
        );
        assert_eq!(
            g.initial_moveset_at_level("JYNX", 20),
            ["POUND", "LICK", "LOVELY_KISS", "POWDER_SNOW"]
        );
        assert_eq!(
            g.moves_at_level("JYNX", 20),
            ["POUND", "LICK", "LOVELY_KISS", "POWDER_SNOW", "LOVELY_KISS", "POWDER_SNOW"]
        );
        // ELECTRODE L21 does both in one set: the repeated SCREECH/SONIC_BOOM
        // rows are skipped and CHARGE is evicted by SPARK.
        assert_eq!(
            g.initial_moveset_at_level("ELECTRODE", 21),
            ["TACKLE", "SCREECH", "SONIC_BOOM", "SPARK"]
        );
        assert_eq!(
            g.moves_at_level("ELECTRODE", 21),
            ["CHARGE", "TACKLE", "SCREECH", "SONIC_BOOM", "SCREECH", "SONIC_BOOM", "SPARK"]
        );
        // The rule's own shape, over the whole table: no duplicates, never
        // more than four, and always a subsequence of the learnset rows.
        for row in STATIC_GROWTH.iter().filter(|r| !r.learnset.is_empty()) {
            let species = row.species;
            let level = row.learnset.last().map(|(lv, _)| *lv).unwrap_or(1).min(100);
            let set = g.initial_moveset_at_level(species, level);
            assert!(set.len() <= 4, "{species} L{level}: {set:?}");
            let mut seen: Vec<&str> = Vec::new();
            let rows = g.moves_at_level(species, level);
            for mv in &set {
                assert!(!seen.contains(mv), "{species} L{level}: duplicate {mv}");
                seen.push(mv);
                assert!(rows.contains(mv), "{species} L{level}: {mv} not a row");
            }
            assert_eq!(set, g.initial_moveset_at_level(species, level), "stable");
        }
    }

    /// The roamer path (M1013 §1): `CreateRoamerMonInstance` (src/roamer.c:206-211)
    /// rebuilds the beast through `CreateMonWithIVsPersonality` → `CreateMon` →
    /// `CreateBoxMon`'s `GiveBoxMonInitialMoveset` (src/pokemon.c:1861) — the same
    /// rule every freshly created mon follows. It cannot be read off the ROM
    /// (`InitRoamer` only runs in the post-game Network Machine scene,
    /// data/maps/OneIsland_PokemonCenter_1F/scripts.inc:280), so the path's
    /// evidence is its source line plus this data equivalence: each beast's
    /// table lists six rows by `ROAMER_LEVEL` and repeats none of them, so the
    /// rule and the "latest four rows" the port used to take agree exactly —
    /// that change was uniform, not a behaviour change.
    #[test]
    fn roamer_beasts_movesets_are_unchanged_by_the_uniform_rule() {
        let g = Growth::load();
        let level = crate::roamer::ROAMER_LEVEL;
        for (species, want) in [
            ("RAIKOU", ["THUNDER_SHOCK", "ROAR", "QUICK_ATTACK", "SPARK"]),
            ("ENTEI", ["EMBER", "ROAR", "FIRE_SPIN", "STOMP"]),
            ("SUICUNE", ["BUBBLE_BEAM", "RAIN_DANCE", "GUST", "AURORA_BEAM"]),
        ] {
            let rows = g.moves_at_level(species, level);
            assert_eq!(rows.len(), 6, "{species} L{level}: {rows:?}");
            let tail: Vec<&str> = rows.iter().rev().take(4).rev().copied().collect();
            assert_eq!(
                g.initial_moveset_at_level(species, level),
                want,
                "{species} L{level}"
            );
            assert_eq!(tail, want, "{species} L{level}: the old tail-of-table rule agreed");
        }
    }

    #[test]
    fn exp_curves_match_decomp_formulas() {
        let g = Growth::load();
        // Charmander is MEDIUM_SLOW: (6n^3)/5 - 15n^2 + 100n - 140, integer.
        for level in [5u8, 10, 16, 20] {
            let n = level as i64;
            let expected = ((6 * n * n * n) as f32 / 5.0) as i64 - 15 * n * n + 100 * n - 140;
            let got = g.exp_for_level("CHARMANDER", level) as i64;
            assert!(
                (got - expected).abs() <= 2,
                "level {level}: got {got}, expected ~{expected}"
            );
        }
        // Rattata is MEDIUM_FAST: n^3.
        assert_eq!(g.exp_for_level("RATTATA", 10), 1000);
    }

    /// The stat formulas weight the IV term single-weighted —
    /// `(2B + IV + EV/4) * L / 100 + 5` (pokemon.c CalculateMonStats).
    /// GAP row 1's regression lock: the M292-audit form `2*(base+iv)` would
    /// yield 13 here instead of 11.
    #[test]
    fn stat_formulas_weight_iv_once() {
        // CHARMANDER atk base 52, level 5, IV 31: (104+31)*5/100 + 5 = 11.
        assert_eq!(stat_other_full(52, 5, 31, 0, 0, 0), 11);
        // EV/4 floors into the same sum: EV 100 → +25 → (104+31+25)=160*5/100+5 = 13.
        assert_eq!(stat_other_full(52, 5, 31, 100, 0, 0), 13);
        // HP: (2B + IV) * L / 100 + L + 10 → (78+31)*5/100 + 5 + 10 = 20.
        assert_eq!(stat_hp_full(39, 5, 31, 0), 20);
    }

    #[test]
    fn erratic_fluctuating_curves_match_decomp() {
        // Spot values evaluated with the C macro semantics from
        // src/data/pokemon/experience_tables.h (multiply first, truncate).
        // ERRATIC: ≤50 (100-n)n³/50; ≤68 (150-n)n³/100;
        //          ≤98 ((1911-10n)/3)n³/500; else (160-n)n³/100.
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 50), 125_000);
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 51), 131_324);
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 69), 267_406);
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 98), 583_539);
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 99), 591_882);
        assert_eq!(Growth::exp_for_growth("GROWTH_ERRATIC", 100), 600_000);
        // FLUCTUATING: ≤15 ((n+1)/3+24)n³/50; ≤36 (n+14)n³/50;
        //              else (n/2+32)n³/50.
        assert_eq!(Growth::exp_for_growth("GROWTH_FLUCTUATING", 15), 1_957);
        assert_eq!(Growth::exp_for_growth("GROWTH_FLUCTUATING", 16), 2_457);
        assert_eq!(Growth::exp_for_growth("GROWTH_FLUCTUATING", 36), 46_656);
        assert_eq!(Growth::exp_for_growth("GROWTH_FLUCTUATING", 50), 142_500);
        assert_eq!(Growth::exp_for_growth("GROWTH_FLUCTUATING", 100), 1_640_000);
        // Routed through the species table: Chansey is FAST (800k@100),
        // and the erratic/fluctuating species exist in growth.json.
        let g = Growth::load();
        assert_eq!(g.exp_for_level("CHANSEY", 100), 800_000);
        assert!(STATIC_GROWTH
            .iter()
            .filter(|r| r.has_rate)
            .map(|r| GrowthCurve::from_u8(r.curve))
            .any(|r| r == GrowthCurve::Erratic || r == GrowthCurve::Fluctuating));
    }

    #[test]
    fn exp_gain_formula() {
        let g = Growth::load();
        // Pidgey expYield 55, level 3: 55*3/7 = 23 (int div).
        assert_eq!(g.exp_gain(55, 3), 23);
        assert_eq!(g.exp_gain(55, 7), 55);
        // min 1.
        assert_eq!(g.exp_gain(4, 1), 1);
    }

    #[test]
    fn ordinary_level_up_does_not_replay_earlier_missing_moves() {
        let g=Growth::load();let d=Pokedex::load();
        let mut mon=Mon::new(&d,"CHARMANDER",6,&["SCRATCH"]);
        let (learned,pending)=g.apply_level_up_asking(&mut mon,&d,13);
        assert_eq!(learned,["EMBER","METAL_CLAW"]);
        assert!(pending.is_empty());
        assert_eq!(mon.moves.iter().map(|(n,_)|n.as_str()).collect::<Vec<_>>(),
            ["SCRATCH","EMBER","METAL_CLAW"]);
        assert!(!mon.moves.iter().any(|(n,_)|n=="GROWL"),"level-one row must not return");
    }

    #[test]
    fn full_set_exp_award_offers_each_levels_rows_once() {
        let g=Growth::load();let d=Pokedex::load();
        let mut mon=Mon::new(&d,"CHARMANDER",6,&["SCRATCH","GROWL","SNORE","TACKLE"]);
        mon.exp=g.exp_for_level("CHARMANDER",6);mon.pp_ups=[3,1,2,3];
        let moves=mon.moves.clone();
        let award=g.exp_for_level("CHARMANDER",13)-mon.exp;
        let result=g.grant_exp(&mut mon,award,&d);
        assert_eq!(result.levels,7);
        assert_eq!(result.asks,["EMBER","METAL_CLAW"]);
        assert!(result.learned.is_empty());assert_eq!(mon.moves,moves);
        assert_eq!(mon.pp_ups,[3,1,2,3]);
        let (learned,pending)=g.apply_level_up_asking(&mut mon,&d,18);
        assert!(learned.is_empty() && pending.is_empty(),"declined rows must not return at 14..18");
        assert_eq!(mon.moves,moves);assert_eq!(mon.pp_ups,[3,1,2,3]);
    }

    #[test]
    fn exhausted_moves_still_learn_and_oldest_replacement_shifts_bonuses() {
        let g = Growth::load();
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "CHARMANDER", 6,
            &["SCRATCH", "GROWL", "SMOKESCREEN", "METAL_CLAW"]);
        m.pp_ups = [3, 1, 2, 3];
        for (_, pp) in &mut m.moves { *pp = 0; }
        let mut automatic = m.clone();
        let (learned, pending) = g.apply_level_up_asking(&mut m, &d, 7);
        assert!(learned.is_empty());
        assert_eq!(pending, ["EMBER"]);
        assert_eq!(m.pp_ups, [3, 1, 2, 3]);
        assert_eq!(g.apply_level_up(&mut automatic, &d, 7), ["EMBER"]);
        assert_eq!(automatic.moves.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            ["GROWL", "SMOKESCREEN", "METAL_CLAW", "EMBER"]);
        assert_eq!(automatic.pp_ups, [1, 2, 3, 0]);
        assert_eq!(automatic.moves[3].1, 25);
    }

    #[test]
    fn level_up_learns_and_evolves() {
        let g = Growth::load();
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH", "GROWL"]);
        assert_eq!(m.moves.len(), 2);
        let learned = g.apply_level_up(&mut m, &d, 8);
        // Between 6..8: EMBER at lv7; SCRATCH/GROWL already known.
        assert!(learned.contains(&"EMBER".to_string()), "learned: {learned:?}");
        assert!(m.moves.iter().any(|(n, _)| n == "EMBER"));
        assert_eq!(m.level, 8);
        // Stats recomputed to lv8.
        assert!(m.max_hp > Mon::new(&d, "CHARMANDER", 5, &[]).max_hp);
        // Evolution at 16.
        let mut evo_mon = m.clone();
        evo_mon.level = 15;
        assert!(g.evolve(&mut evo_mon, &d).is_none());
        evo_mon.level = 16;
        let evolved = g.evolve(&mut evo_mon, &d);
        assert_eq!(evolved.as_deref(), Some("CHARMELEON"));
        assert_eq!(evo_mon.species, "CHARMELEON");
    }

    /// The evolution scene's own learn step
    /// (`MonTryLearningNewMove(mon, TRUE)`, src/evolution_scene.c:781-831):
    /// with the species already flipped, the *new* species' table is consulted
    /// again at the level the mon has. METAPOD's L7 row is HARDEN — the move a
    /// Caterpie that evolved at 7 is owed (its own row has nothing at 7) —
    /// and BUTTERFREE's L10 row is CONFUSION for the next step. A full moveset
    /// comes back as an ask instead, like any level-up learn.
    #[test]
    fn evolution_scene_learns_the_new_species_level_move() {
        let g = Growth::load();
        let d = Pokedex::load();
        // Caterpie -> Metapod at 7: HARDEN (nothing from Caterpie's own row).
        let mut m = Mon::new(&d, "CATERPIE", 7, &["TACKLE", "STRING_SHOT"]);
        assert!(g.moves_at_exact_level("CATERPIE", 7).is_empty());
        g.evolve_to(&mut m, &d, "METAPOD");
        let (learned, asks) = g.learn_moves_at_current_level(&mut m, &d);
        assert_eq!(learned, vec!["HARDEN".to_string()]);
        assert!(asks.is_empty());
        assert!(m.moves.iter().any(|(n, _)| n == "HARDEN"));
        // Metapod -> Butterfree at 10: CONFUSION.
        let mut b = Mon::new(&d, "METAPOD", 10, &["TACKLE", "HARDEN"]);
        g.evolve_to(&mut b, &d, "BUTTERFREE");
        let (learned, _) = g.learn_moves_at_current_level(&mut b, &d);
        assert_eq!(learned, vec!["CONFUSION".to_string()]);
        // …but a level with no row of its own learns nothing (Charmeleon has
        // no L16 entry), and an already-known move is not re-taught.
        let mut c = Mon::new(&d, "CHARMANDER", 16, &["SCRATCH"]);
        g.evolve_to(&mut c, &d, "CHARMELEON");
        assert!(g.learn_moves_at_current_level(&mut c, &d).0.is_empty());
        let mut k = Mon::new(&d, "CATERPIE", 7, &["TACKLE", "STRING_SHOT", "HARDEN", "SNORE"]);
        g.evolve_to(&mut k, &d, "METAPOD");
        let (learned, asks) = g.learn_moves_at_current_level(&mut k, &d);
        assert!(learned.is_empty() && asks.is_empty(), "already knows it");
        // Full moveset without the move: the ask comes back for the summary.
        let mut f = Mon::new(&d, "CATERPIE", 7, &["TACKLE", "STRING_SHOT", "SNORE", "SWIFT"]);
        g.evolve_to(&mut f, &d, "METAPOD");
        let (learned, asks) = g.learn_moves_at_current_level(&mut f, &d);
        assert!(learned.is_empty());
        assert_eq!(asks, vec!["HARDEN".to_string()]);
        assert!(!f.moves.iter().any(|(n, _)| n == "HARDEN"), "nothing placed yet");
    }

    /// `CalculateMonStats`'s HP rule (src/pokemon.c:2167-2178): a level-up
    /// raises the current HP by the max the level bought — the "you gain N HP"
    /// every player knows — while a fainted mon stays down.
    #[test]
    fn a_level_up_adds_the_hp_the_level_bought() {
        let g = Growth::load();
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "CHARMANDER", 10, &[]);
        m.hp = 10;
        let before_max = m.max_hp;
        g.apply_level_up(&mut m, &d, 20);
        assert!(m.max_hp > before_max, "the level raised the max");
        assert_eq!(
            m.hp,
            10 + (m.max_hp - before_max),
            "the level's HP rides along"
        );
        // A fainted mon does not get up from the level-up.
        let mut f = Mon::new(&d, "CHARMANDER", 10, &[]);
        f.hp = 0;
        g.apply_level_up(&mut f, &d, 20);
        assert_eq!(f.hp, 0);
        // …and a mon at full HP stays at full.
        let mut full = Mon::new(&d, "CHARMANDER", 10, &[]);
        full.hp = full.max_hp;
        g.apply_level_up(&mut full, &d, 11);
        assert_eq!(full.hp, full.max_hp);
    }

    #[test]
    fn iv_rolls_and_stats() {
        let d = Pokedex::load();
        let ivs = roll_ivs([0, 31, 31, 15, 10, 5]);
        assert_eq!(ivs[0], 0);
        assert_eq!(ivs[1], 31);
        // IV 31 raises HP beyond the IV-0 value.
        let mon_iv0 = crate::pokedex::Mon::new(&d, "PIDGEY", 5, &[]);
        assert_eq!(mon_iv0.max_hp, stat_hp(40, 5));
        assert!(stat_hp_iv(40, 5, 31) > stat_hp(40, 5));
        assert!(stat_other_iv(40, 5, 31) > stat_other(40, 5));
    }

    fn make(d: &Pokedex, species: &str, level: u8) -> Mon {
        Mon::new(d, species, level, &[])
    }

    #[test]
    fn level_up_friendship_caps_without_wrapping_at_255() {
        let g=Growth::load();let d=Pokedex::load();
        for friendship in [253,254,255] {
            let mut mon=Mon::new(&d,"GOLBAT",23,&["TACKLE"]);
            mon.friendship=friendship;mon.exp=g.exp_for_level("GOLBAT",24)-1;
            let result=g.grant_exp(&mut mon,1,&d);
            assert_eq!(mon.friendship,255);assert_eq!(mon.level,24);
            assert_eq!(result.evolves_to.as_deref(),Some("CROBAT"));
        }
    }

    #[test]
    fn friendship_evolution_and_everstone() {
        let d = Pokedex::load();
        let g = Growth::load();
        // Golbat needs friendship >= 220 (EVO_FRIENDSHIP).
        let mut m = make(&d, "GOLBAT", 40);
        m.friendship = 219;
        assert!(g.evolve_normal_target(&m).is_none());
        m.friendship = 220;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("CROBAT"));
        // EVERSTONE (HOLD_EFFECT_PREVENT_EVOLVE) blocks the whole mode.
        m.held_item = Some("EVERSTONE".into());
        assert!(g.evolve_normal_target(&m).is_none());
    }

    #[test]
    fn frlg_has_no_day_night_friendship_evolutions() {
        let d = Pokedex::load();
        let g = Growth::load();
        // FRLG commented out EVO_FRIENDSHIP_DAY/NIGHT (no RTC): max
        // friendship Eevee never becomes Espeon/Umbreon.
        let mut eevee = make(&d, "EEVEE", 30);
        eevee.friendship = 255;
        assert!(g.evolve_normal_target(&eevee).is_none());
        // The stone entries stay reachable through the item mode.
        assert_eq!(
            g.evolve_at_item("EEVEE", "ITEM_THUNDER_STONE").as_deref(),
            Some("JOLTEON")
        );
    }

    #[test]
    fn tyrogue_branches_on_attack_vs_defense() {
        let d = Pokedex::load();
        let g = Growth::load();
        let mut m = make(&d, "TYROGUE", 20);
        m.attack = 20;
        m.defense = 18;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("HITMONLEE"));
        m.attack = 15;
        m.defense = 15;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("HITMONTOP"));
        m.attack = 10;
        m.defense = 14;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("HITMONCHAN"));
        // Below the entry level (20): no branch fires.
        m.level = 19;
        assert!(g.evolve_normal_target(&m).is_none());
    }

    #[test]
    fn wurmple_split_by_upper_personality() {
        let d = Pokedex::load();
        let g = Growth::load();
        let mut m = make(&d, "WURMPLE", 7);
        // Upper % 10 == 4 → Silcoon; == 5 → Cascoon.
        m.personality = 4 << 16;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("SILCOON"));
        m.personality = 5 << 16;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("CASCOON"));
        // Two identical-level wild Wurmple with different IVs can differ.
        let a = Mon::new(&d, "WURMPLE", 7, &[]);
        let mut b = a.clone();
        b.ivs = [3, 7, 1, 12, 0, 31];
        b.personality = Mon::personality_from(&b.ivs);
        let picks = [a, b].iter().filter(|m| {
            g.evolve_normal_target(m).as_deref() == Some("SILCOON")
        }).count();
        assert!(picks >= 1, "at least one lands in each bucket family");
    }

    #[test]
    fn nincada_gives_ninjask_not_shedinja() {
        let d = Pokedex::load();
        let g = Growth::load();
        // EVO_LEVEL_SHEDINJA has no case in GetEvolutionTargetSpecies: the
        // shell is created separately (CreateShedinja), never targeted here.
        let m = make(&d, "NINCADA", 20);
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("NINJASK"));
    }

    #[test]
    fn feebas_needs_beauty_170() {
        let d = Pokedex::load();
        let g = Growth::load();
        let mut m = make(&d, "FEEBAS", 20);
        m.beauty = 169;
        assert!(g.evolve_normal_target(&m).is_none());
        m.beauty = 170;
        assert_eq!(g.evolve_normal_target(&m).as_deref(), Some("MILOTIC"));
    }

    #[test]
    fn trade_evolutions_and_national_gate() {
        let d = Pokedex::load();
        let g = Growth::load();
        // Plain EVO_TRADE targets are all Kanto: no National Dex needed.
        let mut m = make(&d, "KADABRA", 40);
        assert_eq!(g.evolve_trade(&mut m, false).as_deref(), Some("ALAKAZAM"));
        // EVO_TRADE_ITEM targets are all cross-generation: gated until the
        // National Pokédex is enabled.
        let mut s = make(&d, "SCYTHER", 40);
        s.held_item = Some("ITEM_METAL_COAT".into());
        assert!(g.evolve_trade(&mut s, false).is_none(), "locked without the national dex");
        assert_eq!(s.held_item.as_deref(), Some("ITEM_METAL_COAT"), "item kept when gated");
        assert_eq!(g.evolve_trade(&mut s, true).as_deref(), Some("SCIZOR"));
        assert_eq!(s.held_item, None, "the catalyst item is consumed");
        // Everstone blocks trade evolutions too.
        let mut k = make(&d, "HAUNTER", 40);
        k.held_item = Some("EVERSTONE".into());
        assert!(g.evolve_trade(&mut k, true).is_none());
    }

    #[test]
    fn nature_table_matches_decomp() {
        // Spot rows from sNatureStatTable: ADAMANT +Atk -SpA, TIMID
        // +Spe -Atk, CALM -Atk +SpD, the five neutrals all zero.
        assert_eq!(NATURE_TABLE[3], [1, 0, 0, -1, 0]);
        assert_eq!(NATURE_TABLE[10], [-1, 0, 1, 0, 0]);
        assert_eq!(NATURE_TABLE[20], [-1, 0, 0, 0, 1]);
        for n in [0usize, 6, 12, 18, 24] {
            assert!(NATURE_TABLE[n].iter().all(|&v| v == 0), "neutral {n}");
        }
        assert_eq!(NATURE_NAMES[0], "HARDY");
        assert_eq!(NATURE_NAMES[24], "QUIRKY");
        // ModifyStatByNature: x110/100, x90/100, HP untouched (100 -> 109/90).
        assert_eq!(modify_by_nature(3, 100, 0), 110);
        assert_eq!(modify_by_nature(3, 100, 3), 90);
        assert_eq!(modify_by_nature(10, 100, 2), 110);
        assert_eq!(modify_by_nature(10, 100, 0), 90);
        assert_eq!(modify_by_nature(0, 100, 0), 100);
    }

    #[test]
    fn full_stat_formula_matches_decomp() {
        // CALC_STAT: n = (2*base + iv + ev/4)*level/100 + 5, then nature.
        // HP: + level + 10, no nature. Spot: base 100, iv 31, ev 252, L50:
        // n = (200+31+63)*50/100 + 5 = 294*50/100 + 5 = 147+5 = 152.
        assert_eq!(stat_other_full(100, 50, 31, 252, 0, 0), 152);
        assert_eq!(stat_other_full(100, 50, 31, 252, 3, 0), 152 * 110 / 100);
        assert_eq!(stat_other_full(100, 50, 31, 252, 3, 3), 152 * 90 / 100);
        // HP ignores nature: (200+31+63)*50/100 + 50 + 10 = 147+60 = 207.
        assert_eq!(stat_hp_full(100, 50, 31, 252), 207);
        // EV/4 truncates: 253/4 == 63.
        assert_eq!(stat_other_full(100, 50, 31, 253, 0, 0), 152);
        // Old iv-only helpers are the EV-0/HARDY special case.
        assert_eq!(stat_hp_iv(40, 5, 0), stat_hp_full(40, 5, 0, 0));
        assert_eq!(stat_other_iv(40, 5, 31), stat_other_full(40, 5, 31, 0, 0, 0));
    }

    #[test]
    fn gain_evs_caps_like_mongainevas() {
        let mut evs = [250, 0, 0, 0, 0, 0];
        // RATTATA yields 1 Speed: HP capped at 255, speed +1.
        gain_evs(&mut evs, &[0, 0, 0, 1, 0, 0], false);
        assert_eq!(evs[0], 250, "non-matching stat untouched");
        assert_eq!(evs[3], 1);
        // Total cap: 510. At 509 total a 2-yield defeat truncates to +1.
        let mut near_cap = [100, 100, 100, 100, 105, 4];
        gain_evs(&mut near_cap, &[2, 0, 0, 0, 0, 0], false);
        let total: u32 = near_cap.iter().map(|&e| e as u32).sum();
        assert_eq!(total, 510, "total clamps to 510");
        assert_eq!(near_cap[0], 101, "only +1 landed");
        // At the cap nothing more is gained.
        gain_evs(&mut near_cap, &[2, 0, 0, 0, 0, 0], false);
        assert_eq!(near_cap[0], 101);
        // Per-stat cap 255 with a big yield: 2 HP yield at 254 -> 255 only.
        let mut near = [254, 0, 0, 0, 0, 0];
        gain_evs(&mut near, &[2, 0, 0, 0, 0, 0], false);
        assert_eq!(near[0], 255);
        // MACHO_BRACE doubles.
        let mut m = [0, 0, 0, 0, 0, 0];
        gain_evs(&mut m, &[1, 0, 0, 0, 0, 0], true);
        assert_eq!(m[0], 2);
        // Vitamin cap: items stop at 100 (constant).
        assert_eq!(EV_ITEM_RAISE_LIMIT, 100);
    }

    #[test]
    fn evolution_carries_identity() {
        let d = Pokedex::load();
        let g = Growth::load();
        let mut m = Mon::new_with_ivs(&d, "CHARMANDER", 16, &["SCRATCH"], [31, 30, 29, 28, 27, 26]);
        m.exp = 4321;
        m.friendship = 99;
        m.traded = true;
        m.held_item = Some("MIRACLE_SEED".into());
        m.beauty = 12;
        m.nickname="EMBER".into();m.pp_ups=[2,0,0,0];
        m.status=Some(crate::StatusCondition::Poison);m.champion_ribbon=true;
        m.markings=0xa5;m.pokerus=0x10;
        m.met_place="PalletTown".into();m.met_level=5;m.language=3;
        m.hp=m.max_hp-7;let old_hp=m.hp;let old_max=m.max_hp;
        g.evolve_to(&mut m, &d, "CHARMELEON");
        assert_eq!(m.species, "CHARMELEON");
        assert_eq!(m.exp, 4321);
        assert_eq!(m.ivs, [31, 30, 29, 28, 27, 26]);
        assert_eq!(m.friendship, 99);
        assert!(m.traded);
        assert_eq!(m.held_item.as_deref(), Some("MIRACLE_SEED"));
        assert_eq!(m.beauty, 12);
        assert_eq!(m.nickname,"EMBER");assert_eq!(m.pp_ups,[2,0,0,0]);
        assert_eq!(m.status,Some(crate::StatusCondition::Poison));assert!(m.champion_ribbon);
        assert_eq!((m.markings,m.pokerus),(0xa5,0x10));
        assert_eq!((&*m.met_place,m.met_level,m.language),("PalletTown",5,3));
        assert_eq!(m.hp,old_hp+m.max_hp-old_max);
        assert!(m.moves.iter().any(|(n, _)| n == "SCRATCH"));
    }
}

#[cfg(test)]
mod raw_pokerus_ev_tests {
    use super::{gain_evs, gain_evs_with_pokerus};

    // Complete original-C MonGainEVs body executed in a separate host;
    // raw getters/item/species leaves only are adapted. Exact fixtures:
    // f25cf0a5..., full 4096-row trace 1c938d9c..., host 7a932b6e....
    // Reproducible source and compiler receipt are in
    // assets/recreation-summary-indicators/oracle/raw-getters-audit.md.
    const ORIGINAL_C: [([u8; 6], [u8; 6], bool, u8, [u8; 6]); 64] = [
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], false, 0, [1, 2, 3, 1, 2, 3]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], false, 1, [2, 4, 6, 2, 4, 6]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], false, 16, [2, 4, 6, 2, 4, 6]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], false, 255, [2, 4, 6, 2, 4, 6]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], true, 0, [2, 4, 6, 2, 4, 6]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], true, 1, [4, 8, 12, 4, 8, 12]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], true, 16, [4, 8, 12, 4, 8, 12]),
        ([0, 0, 0, 0, 0, 0], [1, 2, 3, 1, 2, 3], true, 255, [4, 8, 12, 4, 8, 12]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], false, 0, [255, 2, 1, 3, 2, 1]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], false, 1, [255, 4, 2, 6, 4, 2]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], false, 16, [255, 4, 2, 6, 4, 2]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], false, 255, [255, 4, 2, 6, 4, 2]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], true, 0, [255, 4, 2, 6, 4, 2]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], true, 1, [255, 8, 4, 12, 8, 4]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], true, 16, [255, 8, 4, 12, 8, 4]),
        ([254, 0, 0, 0, 0, 0], [3, 2, 1, 3, 2, 1], true, 255, [255, 8, 4, 12, 8, 4]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 0, [253, 253, 3, 1, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 1, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 16, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 255, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 0, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 1, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 16, [255, 255, 0, 0, 0, 0]),
        ([250, 250, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 255, [255, 255, 0, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 0, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 1, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 16, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 255, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 0, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 1, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 16, [252, 254, 4, 0, 0, 0]),
        ([250, 254, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 255, [252, 254, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 0, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 1, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 16, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 255, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 0, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 1, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 16, [255, 251, 4, 0, 0, 0]),
        ([255, 250, 4, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 255, [255, 251, 4, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 0, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 1, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 16, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 255, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 0, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 1, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 16, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 0, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 255, [255, 255, 0, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 0, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 1, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 16, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], false, 255, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 0, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 1, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 16, [255, 255, 1, 0, 0, 0]),
        ([255, 255, 1, 0, 0, 0], [3, 3, 3, 3, 3, 3], true, 255, [255, 255, 1, 0, 0, 0]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], false, 0, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], false, 1, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], false, 16, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], false, 255, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], true, 0, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], true, 1, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], true, 16, [1, 2, 3, 4, 5, 6]),
        ([1, 2, 3, 4, 5, 6], [0, 0, 0, 0, 0, 0], true, 255, [1, 2, 3, 4, 5, 6]),
    ];

    #[test]
    fn effort_caps_active_cured_and_brace_match_complete_original_c() {
        for (initial, yield_, brace, raw, expected) in ORIGINAL_C {
            let mut actual = initial;
            gain_evs_with_pokerus(&mut actual, &yield_, brace, raw);
            assert_eq!(actual, expected, "initial {initial:?}, brace {brace}, raw {raw}");
            if raw == 1 {
                // The actual C trace verifies all nonzero bytes give these
                // EVs for each profile/item. Include cured and high-bit data.
                for all_raw in 1u16..=255 {
                    let mut expanded = initial;
                    gain_evs_with_pokerus(&mut expanded, &yield_, brace, all_raw as u8);
                    assert_eq!(expanded, expected, "raw {all_raw}");
                }
            } else if raw == 0 {
                let mut compatible = initial;
                gain_evs(&mut compatible, &yield_, brace);
                assert_eq!(compatible, expected, "legacy wrapper");
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/growth_learnsets_source_original_tests.rs"]
mod learnsets_source_original_tests;
