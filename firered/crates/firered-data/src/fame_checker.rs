//! FAME CHECKER (fame_checker.c): 16 notable trainers, each with 6 flavor
//! text pages. Meeting the person records page 0; talking to special
//! "Pokémon Journal" NPCs (scripts with `famechecker FAMECHECKER_X, N`)
//! unlocks the deeper pages. This module carries the person roster and the
//! extracted text (data/text/fame_checker.inc → assets/fame_checker.json).

use serde::Deserialize;

const FAME_JSON: &str = include_str!("../../../assets/fame_checker.json");

#[derive(Deserialize)]
struct FameFile {
    #[serde(flatten)]
    people: std::collections::BTreeMap<String, Vec<String>>,
}

/// Display names in FAMECHECKER_* order (constants/fame_checker.h 0..15).
pub static PEOPLE: [(&str, &str); 16] = [
    ("OAK", "PROF. OAK"),
    ("DAISY", "DAISY"),
    ("BROCK", "BROCK"),
    ("MISTY", "MISTY"),
    ("LTSURGE", "LT. SURGE"),
    ("ERIKA", "ERIKA"),
    ("KOGA", "KOGA"),
    ("SABRINA", "SABRINA"),
    ("BLAINE", "BLAINE"),
    ("LORELEI", "LORELEI"),
    ("BRUNO", "BRUNO"),
    ("AGATHA", "AGATHA"),
    ("LANCE", "LANCE"),
    ("BILL", "BILL"),
    ("MRFUJI", "MR. FUJI"),
    ("GIOVANNI", "GIOVANNI"),
];

pub struct FameChecker {
    /// person key -> [page0..page5]
    pages: std::collections::BTreeMap<String, Vec<String>>,
}

impl FameChecker {
    pub fn load() -> Self {
        let f: FameFile = serde_json::from_str(FAME_JSON).expect("fame checker parse");
        Self { pages: f.people }
    }

    /// Which (person, page) pairs each script grants (data/scripts
    /// famechecker calls; assets/fame_grants.json from the converter scan).
    pub fn grants_for(script: &str) -> Vec<(String, usize)> {
        const STATIC_FAME_GRANTS: &[(&str, &[(&str, usize)])] = &[
            ("CeladonCity_Condominiums_1F_EventScript_TeaWomanMentionDaisy", &[("DAISY", 4)]),
            ("CeladonCity_EventScript_GymSign", &[("ERIKA", 0)]),
            ("CeladonCity_Gym_EventScript_DefeatedErika", &[("ERIKA", 1)]),
            ("CeladonCity_Gym_EventScript_Erika", &[("ERIKA", 4)]),
            ("CeladonCity_Gym_EventScript_Lisa", &[("ERIKA", 2)]),
            ("CeladonCity_Gym_EventScript_Tamia", &[("ERIKA", 3)]),
            ("CeruleanCity_EventScript_GymSign", &[("MISTY", 0)]),
            ("CeruleanCity_EventScript_Rival", &[("BILL", 0)]),
            ("CeruleanCity_Gym_EventScript_Luis", &[("MISTY", 2)]),
            ("CeruleanCity_Gym_EventScript_MistyDefeated", &[("MISTY", 1)]),
            ("CeruleanCity_PokemonCenter_1F_EventScript_Youngster", &[("BILL", 1)]),
            ("CinnabarIsland_EventScript_GymSign", &[("BLAINE", 0)]),
            ("CinnabarIsland_EventScript_Woman", &[("BLAINE", 3)]),
            ("CinnabarIsland_Gym_EventScript_DefeatedBlaine", &[("BLAINE", 1)]),
            ("CinnabarIsland_Gym_EventScript_Derek", &[("BLAINE", 2)]),
            ("FiveIsland_RocketWarehouse_EventScript_MentionGiovannisKid", &[("GIOVANNI", 5)]),
            ("FiveIsland_WaterLabyrinth_EventScript_MonDaisyComment", &[("DAISY", 2)]),
            ("FourIsland_EventScript_LittleGirl", &[("LORELEI", 4)]),
            ("FourIsland_EventScript_OldWomanLoreleiLeft", &[("LORELEI", 5)]),
            ("FuchsiaCity_EventScript_GymSign", &[("KOGA", 0)]),
            ("FuchsiaCity_EventScript_Lass", &[("KOGA", 3)]),
            ("FuchsiaCity_Gym_EventScript_DefeatedKoga", &[("KOGA", 1)]),
            ("FuchsiaCity_Gym_EventScript_Kirk", &[("KOGA", 2)]),
            ("FuchsiaCity_House1_EventScript_OldMan", &[("BILL", 2)]),
            ("LavenderTown_VolunteerPokemonHouse_EventScript_LittleGirl", &[("MRFUJI", 0)]),
            ("LavenderTown_VolunteerPokemonHouse_EventScript_PokemonFanMagazine", &[("MRFUJI", 2)]),
            ("OneIsland_KindleRoad_EmberSpa_EventScript_BlackBelt", &[("BRUNO", 3)]),
            ("OneIsland_PokemonCenter_1F_EventScript_BillFact1", &[("BILL", 3)]),
            ("OneIsland_PokemonCenter_1F_EventScript_BillFact2", &[("BILL", 4)]),
            ("OneIsland_PokemonCenter_1F_EventScript_CelioGiveBillFact", &[("BILL", 5)]),
            ("PalletTown_EventScript_OaksLabSign", &[("OAK", 0)]),
            ("PalletTown_ProfessorOaksLab_EventScript_Aide1GameClear", &[("OAK", 5)]),
            ("PalletTown_ProfessorOaksLab_EventScript_Aide2GameClear", &[("DAISY", 0)]),
            ("PalletTown_ProfessorOaksLab_EventScript_Aide3", &[("OAK", 2)]),
            ("PalletTown_ProfessorOaksLab_EventScript_ReceiveDexScene", &[("OAK", 1)]),
            ("PewterCity_EventScript_FatMan", &[("BROCK", 2)]),
            ("PewterCity_EventScript_GymSign", &[("BROCK", 0)]),
            ("PewterCity_Gym_EventScript_DefeatedBrock", &[("BROCK", 1)]),
            ("PokemonLeague_AgathasRoom_EventScript_Agatha", &[("AGATHA", 0), ("AGATHA", 4), ("OAK", 4)]),
            ("PokemonLeague_BrunosRoom_EventScript_Bruno", &[("BRUNO", 0), ("BRUNO", 1)]),
            ("PokemonLeague_LancesRoom_EventScript_Lance", &[("LANCE", 0), ("LANCE", 1)]),
            ("PokemonLeague_LoreleisRoom_EventScript_Lorelei", &[("LORELEI", 0), ("LORELEI", 1)]),
            ("PokemonTower_7F_EventScript_DefeatedGrunt2", &[("MRFUJI", 1)]),
            ("RocketHideout_B4F_EventScript_Giovanni", &[("GIOVANNI", 0)]),
            ("SaffronCity_EventScript_GymSign", &[("SABRINA", 0)]),
            ("SaffronCity_Gym_EventScript_DefeatedSabrina", &[("SABRINA", 2), ("SABRINA", 3)]),
            ("SaffronCity_Gym_EventScript_Tyron", &[("SABRINA", 5)]),
            ("ThreeIsland_House2_EventScript_Man", &[("SABRINA", 1)]),
            ("TwoIsland_EventScript_Beauty", &[("BRUNO", 4)]),
            ("VermilionCity_EventScript_GymSign", &[("LTSURGE", 0)]),
            ("VermilionCity_Gym_EventScript_DefeatedLtSurge", &[("LTSURGE", 1)]),
            ("VermilionCity_Gym_EventScript_DefeatedTucker", &[("LTSURGE", 2)]),
            ("VermilionCity_Gym_EventScript_Dwayne", &[("LTSURGE", 4)]),
            ("VermilionCity_Gym_EventScript_Tucker", &[("LTSURGE", 3)]),
            ("VermilionCity_PokemonFanClub_EventScript_WorkerFGameClear", &[("DAISY", 1)]),
            ("ViridianCity_Gym_EventScript_DefeatedGiovanni", &[("GIOVANNI", 3)]),
            ("ViridianCity_Gym_EventScript_GymGuyPostVictory", &[("GIOVANNI", 4)]),
        ];
        match STATIC_FAME_GRANTS.binary_search_by_key(&script, |&(k, _)| k) {
            Ok(idx) => STATIC_FAME_GRANTS[idx]
                .1
                .iter()
                .map(|&(p, n)| (p.to_owned(), n))
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Page `n` text of a person (empty string when absent).
    pub fn page(&self, key: &str, n: usize) -> &str {
        self.pages
            .get(key)
            .and_then(|p| p.get(n))
            .map(|s| s.as_str())
            .unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_and_text_load() {
        let fc = FameChecker::load();
        assert_eq!(PEOPLE.len(), 16);
        assert_eq!(fc.page("LANCE", 0).len() > 0, true);
        assert!(fc.page("LANCE", 0).contains("ELITE FOUR"));
        assert_eq!(fc.page("OAK", 0).len() > 0, true);
        assert_eq!(fc.page("NOBODY", 0), "");
        // Every person has all six pages.
        for (k, _) in PEOPLE {
            for n in 0..6 {
                assert!(!fc.page(k, n).is_empty(), "{k} page {n} empty");
            }
        }
    }
}
