//! Dedicated atomic file rendezvous (`<link_dir>/mg_wireless.json`) for 2-instance
//! wireless Mystery Gift `SEND` / `RECEIVE` (Wonder Cards, Stamp Cards & Wonder News).
//! Keeps `link_session.rs` untouched while allowing independent processes sharing
//! `--link-dir` / `FIRERED_LINK_DIR` to exchange gifts deterministically.

use firered_data::SaveState;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(feature = "std")]
pub type LinkDir = std::path::PathBuf;
#[cfg(not(feature = "std"))]
pub type LinkDir = String;

#[cfg(feature = "std")]
pub type LinkPath = std::path::Path;
#[cfg(not(feature = "std"))]
pub type LinkPath = str;

#[cfg(all(feature = "std", not(target_arch = "wasm32")))]
const WIRELESS_FILE: &str = "mg_wireless.json";
static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WirelessOffer {
    pub offer_id: u64,
    /// `"card"` or `"news"`.
    pub kind: String,
    pub sender_name: String,
    pub sender_trainer_id: u16,
    pub sender_species_icon: u16,
    pub game_version: u8,
    #[serde(default)]
    pub card_bytes: Vec<u8>,
    #[serde(default)]
    pub ram_script_bytes: Vec<u8>,
    #[serde(default)]
    pub news_bytes: Vec<u8>,
    /// `"waiting"` | `"ask_toss"` | `"accepted"` | `"already_had"` | `"canceled"` | `"cant_accept"`.
    pub state: String,
    #[serde(default)]
    pub recipient_name: String,
    #[serde(default)]
    pub recipient_trainer_id: u16,
    #[serde(default)]
    pub recipient_species_icon: u16,
}

pub fn default_link_dir() -> Option<LinkDir> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        std::env::var_os("FIRERED_LINK_DIR")
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    }
    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    {
        None
    }
}

pub fn next_offer_id() -> u64 {
    let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        nanos ^ ((std::process::id() as u64) << 32) ^ seq
    }
    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    {
        seq
    }
}

pub fn save_player_name(save: &SaveState) -> String {
    if save.player_name.is_empty() {
        if save.player_female { "LEAF" } else { "RED" }.into()
    } else {
        save.player_name.clone()
    }
}

pub fn save_trainer_id(save: &SaveState) -> u16 {
    let lo = save.trainer_id as u16;
    if lo != 0 {
        lo
    } else {
        let hi = (save.trainer_id >> 16) as u16;
        if hi != 0 { hi } else { 1 }
    }
}

pub fn save_species_icon(save: &SaveState) -> u16 {
    let dex = firered_data::Pokedex::shared();
    for mon in &save.party {
        if !mon.is_egg && !mon.species.is_empty() && mon.species != "NONE" {
            if let Some(id) = dex.native_species_id(&mon.species) {
                if (1..412).contains(&id) {
                    return id;
                }
            }
        }
    }
    if let Some(gift) = &save.mystery_gift {
        let sp = gift.card().icon_species();
        if (1..412).contains(&sp) {
            return sp;
        }
    }
    25 // SPECIES_PIKACHU fallback
}

pub fn read_offer(dir: &LinkPath) -> Option<WirelessOffer> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        let raw = std::fs::read_to_string(dir.join(WIRELESS_FILE)).ok()?;
        serde_json::from_str(&raw).ok()
    }
    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    {
        let _ = dir;
        None
    }
}

pub fn write_offer(dir: &LinkPath, offer: &WirelessOffer) -> Result<(), String> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = dir.join(format!("{WIRELESS_FILE}.tmp.{}.{seq}", std::process::id()));
        let json = serde_json::to_string(offer).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dir.join(WIRELESS_FILE)).map_err(|e| e.to_string())
    }
    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    {
        let _ = (dir, offer);
        Err("wireless link file unavailable".into())
    }
}

pub fn remove_offer_if_id(dir: &LinkPath, offer_id: u64) {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        if read_offer(dir).is_some_and(|o| o.offer_id == offer_id) {
            let _ = std::fs::remove_file(dir.join(WIRELESS_FILE));
        }
    }
    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    {
        let _ = (dir, offer_id);
    }
}
