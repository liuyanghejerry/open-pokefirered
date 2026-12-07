//! Stable metadata for editor-authored species; native indices are never shifted.
use std::collections::BTreeMap;
use std::sync::OnceLock;
#[derive(serde::Deserialize)]
struct Entry { #[serde(default)] display_name: Option<String>, graphics_source: String, cry_source: String, #[serde(default)] custom: bool, #[serde(default)] studio_retired: bool }
#[derive(serde::Deserialize)]
struct Document { species: BTreeMap<String,Entry> }
fn entries() -> &'static BTreeMap<String,Entry> {
    #[cfg(target_os = "none")]
    {
        static EMPTY: BTreeMap<String, Entry> = BTreeMap::new();
        return &EMPTY;
    }
    #[cfg(not(target_os = "none"))]
    {
        static DATA: OnceLock<Document> = OnceLock::new();
        &DATA.get_or_init(||{
            let raw = include_str!("../../../assets/editor/species.json");
            if raw.trim() == "{\"version\":1,\"species\":{}}" {
                return Document { species: BTreeMap::new() };
            }
            serde_json::from_str(raw).expect("Studio species metadata")
        }).species
    }
}
pub fn graphics_source(name: &str) -> &str {entries().get(name).map(|e|e.graphics_source.as_str()).unwrap_or(name)}
pub fn cry_source(name: &str) -> &str {entries().get(name).map(|e|e.cry_source.as_str()).unwrap_or(name)}
pub fn custom_names() -> Vec<String> {entries().iter().filter(|(_,e)|e.custom && !e.studio_retired).map(|(n,_)|n.clone()).collect()}

/// Authored visible label, independent of species identity and save keys.
pub fn display_name(name: &str) -> Option<&'static str> {entries().get(name).filter(|e|!e.studio_retired).and_then(|e|e.display_name.as_deref()).filter(|s|!s.is_empty())}
