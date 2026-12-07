//! Authored new-game entry points. Save restoration deliberately does not use these.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};
#[derive(Debug, Deserialize)]
pub struct StartPoint {
    pub enabled: bool,
    pub map: String,
    pub x: i32,
    pub y: i32,
    pub facing: String,
    pub heal_location: Option<String>,
    #[serde(default)]
    pub party: Option<Vec<StartMon>>,
    #[serde(default)]
    pub bag: Option<Vec<StartItem>>,
    #[serde(default)]
    pub money: Option<u32>,
}
#[derive(Debug, Deserialize)]
pub struct StartMon {
    pub species: String,
    pub level: u8,
    pub moves: Option<Vec<String>>,
    pub held_item: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct StartItem { pub item: String, pub quantity: u16 }
#[derive(Deserialize)]
struct File { profiles: BTreeMap<String, StartPoint> }
pub fn get(profile: &str) -> Option<&'static StartPoint> {
    let raw = include_str!("../../../assets/editor/start-points.json");
    if !raw.contains("\"enabled\": true") && !raw.contains("\"enabled\":true") {
        return None;
    }
    static DATA: OnceLock<File> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(raw)
        .expect("validated Studio start points")).profiles.get(profile).filter(|point| point.enabled)
}
