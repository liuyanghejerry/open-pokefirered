//! The in-game trades (M576): `sInGameTrades` from `src/data/ingame_trades.h`.
//!
//! `GetInGameTradeSpeciesInfo` / `CreateInGameTradePokemon` /
//! `DoInGameTradeScene` (`src/trade_scene.c`) index the table with the id the
//! scripts put in `VAR_0x8004` (`INGAME_TRADE_*`,
//! `include/constants/trade.h`). The extractor resolves the file's
//! `#if defined(FIRERED)` branches into `assets/ingame_trades.json`.

use std::sync::OnceLock;
pub mod graphics;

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
    #[serde(default)]
    mail_word_ids: std::collections::BTreeMap<String, [u16; 9]>,
}

/// The table, keyed by its `INGAME_TRADE_*` id.
pub struct TradeDb {
    trades: std::collections::BTreeMap<u16, Trade>,
    mail_word_ids: std::collections::BTreeMap<u8, [u16; 9]>,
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
                mail_word_ids: raw.mail_word_ids.into_iter()
                    .filter_map(|(k, v)| k.parse::<u8>().ok().map(|id| (id, v)))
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

    fn matching_mail_word_ids(&self, id: u8, words: &[String]) -> Option<[u16; 9]> {
        let ids = self.mail_word_ids.get(&id)?;
        let db = crate::easy_chat::WordDb::shared();
        // Studio can edit the string-only template. Only the unchanged original
        // has proven numeric identities; never reverse-map ambiguous words.
        (words.len() == ids.len() && ids.iter().zip(words)
            .all(|(&id, word)| db.word(id) == Some(word.as_str()))).then_some(*ids)
    }
}

/// Original numeric mail words, if the authored template is still unchanged.
pub fn native_mail_words(id: u8) -> Option<[u16; 9]> {
    TradeDb::load().matching_mail_word_ids(id, &mail_words(id)?)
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
    fn original_mail_ids_do_not_guess_authored_word_identity() {
        assert_eq!(native_mail_words(0), Some([
            0x0e1d, 0x1020, 0x141b, 0x2a7c, 0x0c00, 0x1006, 0x143f, 0x102f, 0x1029,
        ]));
        assert_eq!(native_mail_words(255), None);
        let mut words = mail_words(0).unwrap();
        words[3] = "ABRA".into();
        assert_eq!(TradeDb::load().matching_mail_word_ids(0, &words), None);
        assert_eq!(TradeDb::load().matching_mail_word_ids(1, &words), None);
    }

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
