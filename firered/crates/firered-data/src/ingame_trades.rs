//! The in-game trades (M576): `sInGameTrades` from `src/data/ingame_trades.h`.
//!
//! `GetInGameTradeSpeciesInfo` / `CreateInGameTradePokemon` /
//! `DoInGameTradeScene` (`src/trade_scene.c`) index the table with the id the
//! scripts put in `VAR_0x8004` (`INGAME_TRADE_*`,
//! `include/constants/trade.h`). The extractor resolves the file's
//! `#if defined(FIRERED)` branches into `assets/ingame_trades.json`.

use std::sync::OnceLock;

const TRADES_JSON: &str = include_str!("../../../assets/ingame_trades.json");

#[derive(Clone, serde::Deserialize)]
pub struct Trade {
    pub name: String,
    pub nickname: String,
    pub species: String,
    #[serde(default)]
    pub ivs: Vec<u8>,
    pub ability_num: u8,
    pub ot_id: u32,
    #[serde(default)]
    pub conditions: Vec<u8>,
    pub personality: u32,
    pub held_item: String,
    pub mail_num: u8,
    pub ot_name: String,
    pub ot_gender: String,
    pub sheen: u8,
    pub requested_species: String,
}

#[derive(serde::Deserialize)]
struct Raw {
    trades: std::collections::BTreeMap<String, Trade>,
}

/// The table, keyed by its `INGAME_TRADE_*` id.
pub struct TradeDb {
    trades: std::collections::BTreeMap<u16, Trade>,
}

impl TradeDb {
    pub fn load() -> &'static TradeDb {
        static DB: OnceLock<TradeDb> = OnceLock::new();
        DB.get_or_init(|| {
            let raw: Raw = serde_json::from_str(TRADES_JSON).expect("in-game trade parse");
            TradeDb {
                trades: raw
                    .trades
                    .into_iter()
                    .filter_map(|(k, v)| k.parse::<u16>().ok().map(|id| (id, v)))
                    .collect(),
            }
        })
    }

    pub fn get(&self, id: u16) -> Option<&Trade> {
        self.trades.get(&id)
    }

    pub fn len(&self) -> usize {
        self.trades.len()
    }

    pub fn is_empty(&self) -> bool {
        self.trades.is_empty()
    }
}

/// Resolve a script's `INGAME_TRADE_*` name from the saved table, including
/// Studio-authored records, while preserving the original numeric IDs.
pub fn id_of(name: &str) -> Option<u16> {
    if !name.starts_with("INGAME_TRADE_") { return None; }
    TradeDb::load().trades.iter().find_map(|(id,trade)| (trade.name==name).then_some(*id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nine_trades_are_there() {
        let db = TradeDb::load();
        assert_eq!(db.len(), 9);
        assert_eq!(id_of("INGAME_TRADE_MR_MIME"), Some(0));
        assert_eq!(id_of("INGAME_TRADE_SEEL"), Some(8));
        assert_eq!(id_of("INGAME_TRADE_NOPE"), None);
        let mime = db.get(0).expect("MR_MIME");
        assert_eq!(mime.species, "MR_MIME");
        assert_eq!(mime.requested_species, "ABRA");
        assert_eq!(mime.nickname, "MIMIEN");
        assert_eq!(mime.ot_name, "REYLEY");
        assert_eq!(mime.ivs, [20, 15, 17, 24, 23, 22]);
        // FireRed's half of the version-split entries.
        assert_eq!(db.get(2).expect("NIDORAN").species, "NIDORAN_F");
        assert_eq!(db.get(2).unwrap().requested_species, "NIDORAN_M");
        assert_eq!(db.get(5).expect("LICKITUNG").requested_species, "GOLDUCK");
        assert_eq!(db.get(8).expect("SEEL").requested_species, "PONYTA");
    }
}


/// Authored mail templates indexed by the trade's mail_num (255 means none).
pub fn mail_words(id: u8) -> Option<Vec<String>> {
    #[derive(serde::Deserialize)] struct Message { words: Vec<String> }
    let rows: std::collections::BTreeMap<String, Message> = serde_json::from_str(include_str!("../../../assets/ingame_trade_mail.json")).expect("trade mail templates");
    rows.get(&id.to_string()).map(|m| m.words.clone())
}
