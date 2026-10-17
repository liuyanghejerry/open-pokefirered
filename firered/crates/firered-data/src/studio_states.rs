//! Name migrations for editor-authored story state. Applied before map spawning.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Default, serde::Deserialize)]
struct Document {
    #[serde(default)]
    aliases: BTreeMap<String, String>,
}

fn aliases() -> &'static BTreeMap<String, String> {
    static DOC: OnceLock<Document> = OnceLock::new();
    &DOC.get_or_init(|| serde_json::from_str(include_str!("../../../assets/editor/story-state.json"))
        .expect("validated Studio story state")).aliases
}

fn migrated_flags(flags: &[String], aliases: &BTreeMap<String, String>) -> Vec<String> {
    flags.iter().map(|name| {
        let (prefix, key) = name.strip_prefix("hidden:").map_or(("", name.as_str()), |key| ("hidden:", key));
        format!("{prefix}{}", aliases.get(key).map_or(key, String::as_str))
    }).collect::<BTreeSet<_>>().into_iter().collect()
}

fn migrated_vars(vars: &[(String, u16)], aliases: &BTreeMap<String, String>) -> Vec<(String, u16)> {
    let mut result = BTreeMap::new();
    for (key, value) in vars {
        result.insert(aliases.get(key).unwrap_or(key).clone(), *value);
    }
    // An explicitly saved current name wins, including zero. Never resurrect
    // an older non-zero value after the player has cleared the current state.
    for (key, value) in vars {
        if !aliases.contains_key(key) { result.insert(key.clone(), *value); }
    }
    result.into_iter().collect()
}

pub fn flags(flags: &[String]) -> Vec<String> { migrated_flags(flags, aliases()) }
pub fn vars(vars: &[(String, u16)]) -> Vec<(String, u16)> { migrated_vars(vars, aliases()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_save_state_migrates_without_overwriting_current_values() {
        let aliases = BTreeMap::from([
            ("VAR_OLD".into(), "VAR_NEW".into()),
            ("VAR_INTERMEDIATE".into(), "VAR_NEW".into()),
            ("FLAG_OLD".into(), "FLAG_NEW".into()),
        ]);
        let old = vec![("VAR_OLD".into(), 7), ("VAR_OTHER".into(), 3)];
        let migrated = migrated_vars(&old, &aliases);
        assert_eq!(migrated, vec![("VAR_NEW".into(), 7), ("VAR_OTHER".into(), 3)]);
        assert_eq!(migrated_vars(&migrated, &aliases), migrated);
        assert_eq!(migrated_vars(&[("VAR_NEW".into(), 0), ("VAR_OLD".into(), 7)], &aliases), vec![("VAR_NEW".into(), 0)]);
        let flags = migrated_flags(&["FLAG_OLD".into(), "FLAG_NEW".into(), "hidden:FLAG_OLD".into(), "got_pokedex".into()], &aliases);
        assert_eq!(flags, vec!["FLAG_NEW", "got_pokedex", "hidden:FLAG_NEW"]);
        assert_eq!(migrated_flags(&flags, &aliases), flags);
        assert_eq!(old[0].0, "VAR_OLD");
    }
}
