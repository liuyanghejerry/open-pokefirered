//! The object-event local-ID table (`LOCALID_*`): the name -> number map of
//! `include/constants/map_event_ids.h` (`assets/local_ids.json`, M719).
//!
//! `tools/mapjson` gives every object event in `data/maps/*/map.json` a
//! `local_id` name and numbers it by its 1-based index in `object_events`
//! (tools/mapjson/mapjson.cpp:415-416). The scripts use both spellings:
//!
//! * by name — `removeobject LOCALID_OAKS_LAB_RIVAL`, `applymovement
//!   LOCALID_PLAYER, …`;
//! * by number through a var — `setvar VAR_TEMP_4, LOCALID_CHARMANDER_BALL`
//!   then `removeobject VAR_TEMP_4` (data/maps/PalletTown_ProfessorOaksLab/
//!   scripts.inc:1104,1178), which is how a script picks one of three objects
//!   apart at run time.
//!
//! The ROM resolves the second form with `GetObjectEventIdByLocalIdAndMap`
//! (`src/event_object_movement.c`), matching the number against the current
//! map's own object events — the numbers are per map, so [`number_of`] is the
//! only direction that makes sense globally, and "which NPC is `7`?" is a
//! question for the NPC list, not this table.
//!
//! `LOCALID_PLAYER` (255), `LOCALID_CAMERA` (127), `LOCALID_NONE` (0) live in
//! `include/constants/event_objects.h` rather than the generated header, so
//! they are written in here.

use std::collections::HashMap;
use std::sync::OnceLock;

const LOCAL_IDS_JSON: &str = include_str!("../../../assets/local_ids.json");

#[derive(serde::Deserialize)]
struct Raw {
    count: usize,
    local_ids: HashMap<String, u16>,
}

pub struct LocalIds {
    by_name: HashMap<&'static str, u16>,
    count: usize,
}

impl LocalIds {
    pub fn shared() -> &'static LocalIds {
        static TABLE: OnceLock<LocalIds> = OnceLock::new();
        TABLE.get_or_init(|| {
            let raw: Raw = serde_json::from_str(LOCAL_IDS_JSON).expect("local id table parses");
            LocalIds {
                by_name: raw
                    .local_ids
                    .into_iter()
                    .map(|(k, v)| (Box::leak(k.into_boxed_str()) as &'static str, v))
                    .collect(),
                count: raw.count,
            }
        })
    }

    /// Generated map IDs plus the reserved native event_objects.h IDs.
    pub fn number_of(&self, name: &str) -> Option<u16> {
        match name {
            "LOCALID_PLAYER" => return Some(255),
            "LOCALID_CAMERA" => return Some(127),
            "LOCALID_NONE" => return Some(0),
            _ => {}
        }
        self.by_name.get(name).copied()
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

/// `LOCALID_CHARMANDER_BALL` -> 7. `None` for a name the header does not carry.
pub fn number_of(name: &str) -> Option<u16> {
    LocalIds::shared().number_of(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_carries_the_lab_and_the_player() {
        let ids = LocalIds::shared();
        assert!(ids.count() > 150, "{} local ids", ids.count());
        assert_eq!(ids.number_of("LOCALID_CHARMANDER_BALL"), Some(7));
        assert_eq!(ids.number_of("LOCALID_OAKS_LAB_PROF_OAK"), Some(4));
        // The two the generated header leaves to event_objects.h.
        assert_eq!(ids.number_of("LOCALID_PLAYER"), Some(255));
        assert_eq!(ids.number_of("LOCALID_NONE"), Some(0));
        assert_eq!(ids.number_of("LOCALID_CAMERA"), Some(127));
        assert_eq!(ids.number_of("LOCALID_NOT_A_THING"), None);
    }
}
