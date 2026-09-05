//! Trainer data for the gym slice: parsed roster from trainers.h/parties.h
//! (see assets/trainers.json) with the party per trainer.

use crate::pokedex::Mon;
use serde::Deserialize;

const TRAINERS_JSON: &str = include_str!("../../../assets/trainers.json");

#[derive(Deserialize, Debug, Clone)]
pub struct TrainerMon {
    pub level: u8,
    pub species: String,
    #[serde(default)]
    pub moves: Vec<String>,
    #[serde(default)]
    pub iv: u8,
}

#[derive(Deserialize, Debug, Clone)]
pub struct TrainerData {
    pub id: String,
    pub name: String,
    pub class: String,
    /// Prize multiplier by class (`gTrainerMoneyTable`): prize =
    /// 4 * lastMonLevel * money_mult.
    #[serde(default)]
    pub money_mult: u8,
    pub party: Vec<TrainerMon>,
    /// AI script flags (battle_ai.h): bit0 CHECK_BAD_MOVE, bit1
    /// CHECK_VIABILITY, bit2 TRY_TO_FAINT. 643 rows use plain
    /// CHECK_BAD_MOVE; 99 strong rows (gym leaders, Elite Four, bosses)
    /// add TRY_TO_FAINT | CHECK_VIABILITY.
    #[serde(default)]
    pub ai_flags: u8,
    /// Items the trainer may use mid-battle (decomp .items, max 4):
    /// potions heal the active mon below 1/4 HP, FULL_HEAL cures status
    /// (battle_ai_switch_items.c ShouldUseItem).
    #[serde(default)]
    pub items: Vec<String>,
}

pub struct TrainerDb {
    trainers: Vec<TrainerData>,
}

impl TrainerDb {
    pub fn load() -> Self {
        let trainers: Vec<TrainerData> =
            serde_json::from_str(TRAINERS_JSON).expect("trainers parse");
        Self { trainers }
    }

    pub fn get(&self, id: &str) -> Option<&TrainerData> {
        self.trainers.iter().find(|t| t.id == id)
    }

    /// Lead mons for a trainer (the battle runs the party one at a time).
    pub fn build_party(&self, dex: &crate::pokedex::Pokedex, id: &str) -> Vec<Mon> {
        self.get(id)
            .map(|t| {
                t.party
                    .iter()
                    .map(|m| {
                        let moves: Vec<&str> = m.moves.iter().map(String::as_str).collect();
                        Mon::new_with_ivs(dex, &m.species, m.level, &moves, [m.iv; 6])
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pokedex::Pokedex;

    #[test]
    fn roster_loads_with_brock() {
        let db = TrainerDb::load();
        assert!(db.trainers.len() > 700);
        let t = db.get("LEADER_BROCK").expect("Brock present");
        assert_eq!(t.name, "BROCK");
        assert_eq!(t.party.len(), 2);
        assert_eq!(t.party[0].species, "GEODUDE");
        assert_eq!(t.party[0].level, 12);
        assert_eq!(t.party[1].species, "ONIX");
        assert_eq!(t.party[1].level, 14);
        assert!(t.party[1].moves.contains(&"ROCK_TOMB".to_string()));
    }

    #[test]
    fn builds_party_mons() {
        let db = TrainerDb::load();
        let d = Pokedex::load();
        let party = db.build_party(&d, "LEADER_BROCK");
        assert_eq!(party.len(), 2);
        assert_eq!(party[0].species, "GEODUDE");
        assert_eq!(party[0].level, 12);
        assert_eq!(party[1].species, "ONIX");
        assert!(party[1].moves.iter().any(|(n, _)| n == "ROCK_TOMB"));
    }
}
