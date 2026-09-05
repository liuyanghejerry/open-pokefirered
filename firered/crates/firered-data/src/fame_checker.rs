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
        static GRANTS: std::sync::OnceLock<
            std::collections::HashMap<&'static str, Vec<(String, usize)>>,
        > = std::sync::OnceLock::new();
        let g = GRANTS.get_or_init(|| {
            #[derive(serde::Deserialize)]
            struct GFile(std::collections::HashMap<String, Vec<(String, usize)>>);
            let f: GFile = serde_json::from_str(
                include_str!("../../../assets/fame_grants.json"),
            )
            .expect("fame grants parse");
            f.0.into_iter()
                .map(|(k, v)| {
                    let k: &'static str = Box::leak(k.into_boxed_str());
                    (k, v)
                })
                .collect()
        });
        g.get(script).cloned().unwrap_or_default()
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
