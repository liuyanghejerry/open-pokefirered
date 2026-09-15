//! The move tutors (M576): `sTutorMoves` + `sTutorLearnsets` from
//! `src/data/pokemon/tutor_learnsets.h`.
//!
//! `ChooseMonForMoveTutor` (`src/party_menu.c:5793-5812`) reads the tutor id
//! the script wrote in `VAR_0x8005`; `GetTutorMove` (:1892-1905) turns it into
//! a move and `CanLearnTutorMove` (:1907-1930) answers whether the picked mon
//! may learn it (`1 << TUTOR_MOVE_*` in the species' bitmask, plus the three
//! starter-only tutors 15-17). `scripts/extract_tutor_learnsets.py` resolves
//! both into `assets/tutor_learnsets.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

const TUTORS_JSON: &str = include_str!("../../../assets/tutor_learnsets.json");

#[derive(serde::Deserialize)]
struct Raw {
    tutor_move_count: u8,
    moves: HashMap<String, String>,
    learnsets: HashMap<String, u32>,
}

pub struct TutorDb {
    moves: Vec<Option<String>>,
    /// `TUTOR_MOVE_COUNT` (15): ids at or above it are the starter tutors.
    regular: u8,
    learnsets: HashMap<String, u32>,
}

impl TutorDb {
    pub fn load() -> &'static TutorDb {
        static DB: OnceLock<TutorDb> = OnceLock::new();
        DB.get_or_init(|| {
            let raw: Raw = serde_json::from_str(TUTORS_JSON).expect("tutor table parse");
            let max = raw
                .moves
                .keys()
                .filter_map(|k| k.parse::<usize>().ok())
                .max()
                .unwrap_or(0);
            let mut moves = vec![None; max + 1];
            for (k, v) in raw.moves {
                if let Ok(i) = k.parse::<usize>() {
                    moves[i] = Some(v);
                }
            }
            TutorDb { moves, regular: raw.tutor_move_count, learnsets: raw.learnsets }
        })
    }

    /// `GetTutorMove(tutor)`: the move a tutor id teaches.
    pub fn move_for(&self, tutor: u8) -> Option<&str> {
        self.moves.get(tutor as usize).and_then(|m| m.as_deref())
    }

    /// `CanLearnTutorMove(species, tutor)`: the species' bitmask, with the
    /// three starter tutors (15-17) hard-coded to VENUSAUR / CHARIZARD /
    /// BLASTOISE (`src/party_menu.c:1907-1930`).
    pub fn can_learn(&self, species: &str, tutor: u8) -> bool {
        match tutor {
            15 => return species == "VENUSAUR",
            16 => return species == "CHARIZARD",
            17 => return species == "BLASTOISE",
            _ => {}
        }
        if tutor >= self.regular {
            return false;
        }
        self.learnsets
            .get(species)
            .map(|mask| mask & (1 << tutor) != 0)
            .unwrap_or(false)
    }

    pub fn regular_count(&self) -> u8 {
        self.regular
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tutor_table_matches_the_decomp() {
        let db = TutorDb::load();
        assert_eq!(db.regular_count(), 15);
        assert_eq!(db.move_for(0), Some("MEGA_PUNCH"));
        assert_eq!(db.move_for(5), Some("COUNTER"));
        assert_eq!(db.move_for(14), Some("SUBSTITUTE"));
        assert_eq!(db.move_for(15), Some("FRENZY_PLANT"));
        assert_eq!(db.move_for(17), Some("HYDRO_CANNON"));
        assert_eq!(db.move_for(18), None);
        // BULBASAUR: SWORDS_DANCE(1), BODY_SLAM(3), DOUBLE_EDGE(4), MIMIC(7),
        // SUBSTITUTE(14) — the decomp's five.
        for tutor in [1u8, 3, 4, 7, 14] {
            assert!(db.can_learn("BULBASAUR", tutor), "tutor {tutor}");
        }
        assert!(!db.can_learn("BULBASAUR", 0), "no MEGA PUNCH");
        // ABRA's list (tutor_learnsets.h:453-463) has no SWORDS_DANCE.
        assert!(!db.can_learn("ABRA", 1), "no SWORDS DANCE for ABRA");
        assert!(db.can_learn("ABRA", 14), "but SUBSTITUTE is on it");
        // The starter tutors are the species' own, not a learnset bit.
        assert!(db.can_learn("VENUSAUR", 15));
        assert!(!db.can_learn("CHARIZARD", 15));
        assert!(db.can_learn("BLASTOISE", 17));
        assert!(!db.can_learn("NOPE", 1));
    }
}
