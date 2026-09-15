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

/// The `INGAME_TRADE_*` id a script's `setvar` wrote (`include/constants/
/// trade.h:13-21`) — 9 trades, the id is the table index.
pub fn id_of(name: &str) -> Option<u16> {
    let name = name.strip_prefix("INGAME_TRADE_")?;
    const NAMES: [&str; 9] = [
        "MR_MIME",
        "JYNX",
        "NIDORAN",
        "FARFETCHD",
        "NIDORINOA",
        "LICKITUNG",
        "ELECTRODE",
        "TANGELA",
        "SEEL",
    ];
    NAMES.iter().position(|n| *n == name).map(|i| i as u16)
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
