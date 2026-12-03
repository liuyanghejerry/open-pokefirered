//! Game Corner prize counters (from the PrizeRoom script's FireRed branch:
//! `setvar VAR_TEMP_1, ITEM_X / SPECIES_X` + `setvar VAR_TEMP_2, <coins>`
//! pairs). The room runs three separate counters — the monster prizes (with
//! the level their own `givemon` hands over), the five TMs and the battle
//! items — each one its own `multichoice` list.

use serde::Deserialize;
use std::collections::BTreeMap;

const PRIZES_JSON: &str = include_str!("../../../assets/prizes.json");

/// One monster prize: the coins it costs and the level it arrives at.
#[derive(Deserialize, Debug, Clone, Copy)]
pub struct PrizeMon {
    pub coins: u32,
    pub level: u8,
}

#[derive(Deserialize, Debug, Clone, Default)]
pub struct PrizeEntry {
    #[serde(default)]
    pub mons: BTreeMap<String, PrizeMon>,
    #[serde(default)]
    pub tms: BTreeMap<String, u32>,
    #[serde(default)]
    pub items: BTreeMap<String, u32>,
    #[serde(default)]
    pub order: BTreeMap<String,Vec<String>>,
}

impl PrizeEntry {
    pub fn rows(&self, kind:&str)->Vec<(String,u32)> {
        let values:BTreeMap<String,u32>=match kind {"mons"=>self.mons.iter().map(|(k,v)|(k.clone(),v.coins)).collect(),"tms"=>self.tms.clone(),_=>self.items.clone()};
        let native:&[&str]=match kind {"mons"=>&["ABRA","CLEFAIRY","DRATINI","SCYTHER","PORYGON"],"tms"=>&["TM13","TM23","TM24","TM30","TM35"],_=>&["SMOKE_BALL","MIRACLE_SEED","CHARCOAL","MYSTIC_WATER","YELLOW_FLUTE"]};
        let order=self.order.get(kind).cloned().unwrap_or_else(||native.iter().map(|s|s.to_string()).collect());
        let mut seen=std::collections::HashSet::new();
        order.into_iter().chain(values.keys().cloned()).filter_map(|key|{if !seen.insert(key.clone()){return None} values.get(&key).map(|coins|(key.clone(),*coins))}).collect()
    }
}

#[derive(Clone)]
pub struct PrizeTables {
    maps: std::sync::Arc<BTreeMap<String, PrizeEntry>>,
}

impl PrizeTables {
    pub fn shared() -> &'static Self {
        static SHARED: std::sync::OnceLock<PrizeTables> = std::sync::OnceLock::new();
        SHARED.get_or_init(|| {
            let maps: BTreeMap<String, PrizeEntry> =
                serde_json::from_str(PRIZES_JSON).expect("prizes parse");
            Self {
                maps: std::sync::Arc::new(maps),
            }
        })
    }

    pub fn load() -> Self {
        Self::shared().clone()
    }

    pub fn get(&self, map_name: &str) -> Option<&PrizeEntry> {
        self.maps.get(map_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn authored_order_prices_and_empty_counters_are_data_driven(){
        let p:PrizeEntry=serde_json::from_value(serde_json::json!({"mons":{"RATTATA":{"coins":123,"level":17},"ABRA":{"coins":456,"level":8}},"items":{},"tms":{},"order":{"mons":["RATTATA","ABRA"]}})).unwrap();
        assert_eq!(p.rows("mons"),vec![("RATTATA".into(),123),("ABRA".into(),456)]);assert!(p.rows("items").is_empty());
    }

    /// The room's three counters carry the FireRed values: five monsters with
    /// their own level (the LeafGreen-only PINSIR is not among them), the five
    /// TMs and the five battle items.
    #[test]
    fn prize_room_lists_are_the_firered_ones() {
        let tables = PrizeTables::load();
        let room = tables
            .get("CeladonCity_GameCorner_PrizeRoom")
            .expect("the prize room");
        let mons: Vec<(&str, u32, u8)> = room
            .mons
            .iter()
            .map(|(k, m)| (k.as_str(), m.coins, m.level))
            .collect();
        assert_eq!(
            mons,
            vec![
                ("ABRA", 180, 9),
                ("CLEFAIRY", 500, 8),
                ("DRATINI", 2800, 18),
                ("PORYGON", 9999, 26),
                ("SCYTHER", 5500, 25),
            ]
        );
        assert_eq!(
            room.tms.keys().cloned().collect::<Vec<_>>(),
            vec!["TM13", "TM23", "TM24", "TM30", "TM35"]
        );
        assert_eq!(room.tms.get("TM30"), Some(&4500));
        assert_eq!(room.items.get("SMOKE_BALL"), Some(&800));
        assert_eq!(room.items.get("YELLOW_FLUTE"), Some(&1600));
    }
}
