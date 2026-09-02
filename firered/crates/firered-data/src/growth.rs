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

const GROWTH_JSON: &str = include_str!("../../../assets/growth.json");

#[derive(Deserialize)]
struct GrowthFile {
    learnsets: std::collections::BTreeMap<String, Vec<(u8, String)>>,
    /// Species -> its evolution entries (a species may have several, e.g.
    /// EEVEE: 3 stones + friendship; decomp evolution.h lists them all).
    evolutions: std::collections::BTreeMap<String, Vec<EvolutionEntry>>,
    growth_rate: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EvolutionEntry {
    pub kind: String,
    pub param: String,
    pub to: String,
}

impl EvolutionEntry {
    pub fn is_level(&self, level: u8) -> bool {
        self.kind == "EVO_LEVEL" && self.param == level.to_string()
    }

    pub fn is_item(&self, item_id: &str) -> bool {
        self.kind == "EVO_ITEM" && self.param == item_id
    }
}

pub struct Growth {
    learnsets: std::collections::BTreeMap<String, Vec<(u8, String)>>,
    evolutions: std::collections::BTreeMap<String, Vec<EvolutionEntry>>,
    growth_rate: std::collections::BTreeMap<String, String>,
}

impl Growth {
    pub fn load() -> Self {
        let f: GrowthFile = serde_json::from_str(GROWTH_JSON).expect("growth parse");
        Self {
            learnsets: f.learnsets,
            evolutions: f.evolutions,
            growth_rate: f.growth_rate,
        }
    }

    /// Cumulative exp at `level` for a species' growth rate (Gen III formulas
    /// from experience_tables.h).
    pub fn exp_for_level(&self, species: &str, level: u8) -> u32 {
        let rate = self
            .growth_rate
            .get(species)
            .map(String::as_str)
            .unwrap_or("GROWTH_MEDIUM_FAST");
        Self::exp_for_growth(rate, level)
    }

    /// Cumulative exp for a growth rate (decomp constant like
    /// "GROWTH_ERRATIC"). All curves follow src/data/pokemon/experience_tables.h
    /// with C integer-division order (multiply first, then truncate).
    pub fn exp_for_growth(growth: &str, level: u8) -> u32 {
        let n = level as u32;
        let cube = n * n * n;
        let v = match growth {
            "GROWTH_FAST" => 4 * cube / 5,
            "GROWTH_MEDIUM_SLOW" => {
                // (6n^3)/5 - 15n^2 + 100n - 140; negative values clamp to 0
                // (matches the u16 table starting from level 2).
                let v = (6 * cube / 5) as i64 - 15 * (n * n) as i64
                    + 100 * n as i64 - 140;
                return v.max(0) as u32;
            }
            "GROWTH_SLOW" => 5 * cube / 4,
            "GROWTH_ERRATIC" => {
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
            "GROWTH_FLUCTUATING" => {
                if n <= 15 {
                    ((n + 1) / 3 + 24) * cube / 50
                } else if n <= 36 {
                    (n + 14) * cube / 50
                } else {
                    (n / 2 + 32) * cube / 50
                }
            }
            // GROWTH_MEDIUM_FAST (and anything unknown): n^3.
            _ => cube,
        };
        v.min(u32::MAX)
    }

    /// Exp earned from fainting a wild mon: `expYield * level / 7`.
    pub fn exp_gain(&self, exp_yield: u16, level: u8) -> u32 {
        ((exp_yield as u32 * level as u32) / 7).max(1)
    }

    /// Moves learned at `level` (level <= lv), in learnset order.
    pub fn moves_at_level(&self, species: &str, level: u8) -> Vec<&str> {
        self.learnsets
            .get(species)
            .map(|v| {
                v.iter()
                    .take_while(|(lv, _)| *lv <= level)
                    .map(|(_, m)| m.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Evolution at `level` (EVO_LEVEL matching the level), if any.
    pub fn evolve_at_level(&self, species: &str, level: u8) -> Option<String> {
        self.evolutions
            .get(species)
            .and_then(|entries| entries.iter().find(|e| e.is_level(level)))
            .map(|e| e.to.clone())
    }

    /// Item-triggered evolution (EVO_ITEM): `item_id` is the decomp constant
    /// ("ITEM_THUNDER_STONE"). None when the species doesn't evolve that way.
    pub fn evolve_at_item(&self, species: &str, item_id: &str) -> Option<String> {
        self.evolutions
            .get(species)
            .and_then(|entries| entries.iter().find(|e| e.is_item(item_id)))
            .map(|e| e.to.clone())
    }

    /// Level a mon up to `new_level`, recomputing stats and learning moves.
    /// Returns the moves learned along the way (in order).
    pub fn apply_level_up(&self, mon: &mut Mon, dex: &Pokedex, new_level: u8) -> Vec<String> {
        let mut learned = Vec::new();
        let old = mon.level;
        mon.level = new_level;
        // Recompute stats with the mon's own IVs (all-zero == the old IV-0
        // path; CalculateMonStats factors IVs into every recompute).
        let s = dex.species(&mon.species).unwrap(); // exists by construction
        if s.base_hp > 0 {
            let max_hp = stat_hp_iv(s.base_hp, new_level, mon.ivs[0]);
            mon.max_hp = max_hp;
            let delta = max_hp as i32 - mon.hp as i32;
            let _ = delta;
            if mon.hp > mon.max_hp {
                mon.hp = max_hp;
            }
            mon.attack = stat_other_iv(s.base_atk, new_level, mon.ivs[1]);
            mon.defense = stat_other_iv(s.base_def, new_level, mon.ivs[2]);
            mon.speed = stat_other_iv(s.base_speed, new_level, mon.ivs[3]);
            mon.sp_atk = stat_other_iv(s.base_spatk, new_level, mon.ivs[4]);
            mon.sp_def = stat_other_iv(s.base_spdef, new_level, mon.ivs[5]);
        }
        // Learn any new moves between old+1..new_level.
        for lv in (old + 1)..=new_level {
            for mv in self.moves_at_level(&mon.species, lv) {
                if !mon.moves.iter().any(|(n, _)| n == mv)
                    && mon.moves.iter().any(|(_, pp)| *pp > 0 || mon.moves.len() < 4)
                {
                    // Learning overrides an exhausted move slot only when full.
                    let name = mv.to_string();
                    if mon.moves.len() < 4 {
                        mon.moves.push((name.clone(), dex.move_(&name).map(|m| m.pp).unwrap_or(0)));
                    } else {
                        // Replace the oldest move; remember it for relearners.
                        let old_name = mon.moves[0].0.clone();
                        if !mon.known_moves.iter().any(|k| k == &old_name) {
                            mon.known_moves.push(old_name);
                        }
                        mon.moves[0] = (name.clone(), dex.move_(&name).map(|m| m.pp).unwrap_or(0));
                    }
                    learned.push(name);
                }
            }
        }
        learned
    }

    /// Trigger evolution at level-up; returns the new species when it happens.
    pub fn evolve(&self, mon: &mut Mon, dex: &Pokedex) -> Option<String> {
        let new_species = self.evolve_at_level(&mon.species, mon.level)?;
        self.evolve_to(mon, dex, &new_species);
        Some(new_species)
    }

    /// Rebuild `mon` as `new_species` at the same level, keeping the HP ratio
    /// and carrying the old moveset over (shared with the item path).
    pub fn evolve_to(&self, mon: &mut Mon, dex: &Pokedex, new_species: &str) {
        let hp_ratio = mon.hp as f32 / mon.max_hp as f32;
        let mut new_mon = Mon::new(dex, new_species, mon.level, &[]);
        // Keep the old moves (they're often shared); refill PP from their table.
        new_mon.moves = mon.moves.clone();
        // IVs are part of the individual, not the species.
        new_mon.ivs = mon.ivs;
        new_mon.hp = ((hp_ratio * new_mon.max_hp as f32) as u16).min(new_mon.max_hp);
        *mon = new_mon;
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
        let g = Growth::load();
        assert!(g.learnsets.len() > 380);
        assert!(g.evolutions.len() > 150);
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
        assert!(g
            .growth_rate
            .values()
            .any(|r| r == "GROWTH_ERRATIC" || r == "GROWTH_FLUCTUATING"));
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
}
