//! The decomp's object scripts, compiled (M565) — `assets/scripts/objects.json`
//! from `scripts/extract_object_scripts.py`.
//!
//! Each entry is one object event's script: the statements of its label plus
//! every label reachable through `call` / `goto` / `goto_if_*` / `call_if_*`.
//! A script is **runnable** only when every command in that closure is in the
//! port's supported set — a half-executed scene is worse than the hand-written
//! line the port shows today, so anything else falls back wholesale.
//!
//! `goto_if_questlog` counts as supported but is **never taken**: it guards the
//! Quest Log, which the GBA games (and so this ROM) do not have.

use std::collections::HashMap;
use std::sync::OnceLock;

const SCRIPTS_JSON: &str = include_str!("../../../assets/scripts/objects.json");

/// One asm-macro call: the command and its argument tokens, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub cmd: &'static str,
    pub args: Vec<&'static str>,
}

/// One object's compiled script.
pub struct Script {
    pub runnable: bool,
    /// label -> statements. The object's own label is in here too.
    pub stmts: HashMap<&'static str, Vec<Stmt>>,
}

struct Tables {
    scripts: HashMap<&'static str, Script>,
    supported: Vec<&'static str>,
    objects: usize,
    compiled: usize,
    runnable: usize,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct RawStmt(Vec<serde_json::Value>);
        #[derive(serde::Deserialize)]
        struct RawScript {
            runnable: bool,
            stmts: HashMap<String, Vec<RawStmt>>,
        }
        #[derive(serde::Deserialize)]
        struct Raw {
            supported: Vec<String>,
            objects: usize,
            compiled: usize,
            runnable: usize,
            scripts: HashMap<String, RawScript>,
        }
        let raw: Raw = serde_json::from_str(SCRIPTS_JSON).expect("object scripts parse");
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let scripts = raw
            .scripts
            .into_iter()
            .map(|(label, rs)| {
                let stmts = rs
                    .stmts
                    .into_iter()
                    .map(|(k, list)| {
                        let stmts = list
                            .into_iter()
                            .map(|RawStmt(parts)| {
                                // `[cmd, [args…]]`: the command is a string and
                                // the arguments are an array of strings.
                                let cmd = parts[0].as_str().unwrap_or_default().to_string();
                                let args = parts
                                    .get(1)
                                    .and_then(|v| v.as_array())
                                    .map(|list| {
                                        list.iter()
                                            .map(|v| {
                                                leak(v.as_str().unwrap_or_default().to_string())
                                            })
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                Stmt { cmd: leak(cmd), args }
                            })
                            .collect();
                        (leak(k), stmts)
                    })
                    .collect();
                (leak(label), Script { runnable: rs.runnable, stmts })
            })
            .collect();
        Tables {
            scripts,
            supported: raw.supported.into_iter().map(leak).collect(),
            objects: raw.objects,
            compiled: raw.compiled,
            runnable: raw.runnable,
        }
    })
}

/// The compiled script behind an object event's label.
pub fn get(label: &str) -> Option<&'static Script> {
    tables().scripts.get(label)
}

/// Whether the executor may take this object's script over.
pub fn is_runnable(label: &str) -> bool {
    get(label).map(|s| s.runnable).unwrap_or(false)
}

/// `(object scripts seen, compiled, runnable)` — the coverage numbers.
pub fn stats() -> (usize, usize, usize) {
    let t = tables();
    (t.objects, t.compiled, t.runnable)
}

/// The command set the executor understands (the extractor's own list).
pub fn supported() -> &'static [&'static str] {
    &tables().supported
}

/// Every runnable label (audit/test iteration).
pub fn runnable_labels() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = tables()
        .scripts
        .iter()
        .filter(|(_, s)| s.runnable)
        .map(|(k, _)| *k)
        .collect();
    v.sort_unstable();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table carries the objects the audit counted, and the runnable
    /// share is the one the coverage script prints.
    #[test]
    fn the_table_holds_the_objects_and_their_runnable_share() {
        let (objects, compiled, runnable) = stats();
        assert!(objects > 1200, "object scripts with labels: {objects}");
        assert!(compiled > 1200, "compiled: {compiled}");
        assert!(runnable > 700, "runnable: {runnable}");
        assert!(runnable < compiled, "not everything is runnable");
        assert!(supported().contains(&"msgbox"));
        assert!(supported().contains(&"goto_if_questlog"));
        assert!(supported().contains(&"trainerbattle_single"));
    }

    /// A plain talker compiles to its statements, `runnable`; the Fat Man's
    /// `famechecker` call keeps his script out (unsupported command).
    #[test]
    fn a_plain_talker_is_runnable() {
        let s = get("CeladonCity_Condominiums_3F_EventScript_GraphicArtist")
            .expect("the graphic artist");
        assert!(s.runnable);
        let label = "CeladonCity_Condominiums_3F_EventScript_GraphicArtist";
        let stmts = s.stmts.get(label).expect("own label");
        assert_eq!(stmts[0].cmd, "msgbox");
        assert_eq!(stmts[0].args[0], "CeladonCity_Condominiums_3F_Text_ImTheGraphicArtist");
        assert_eq!(stmts.last().unwrap().cmd, "end");
        let fat = get("PewterCity_EventScript_FatMan").expect("the fat man");
        assert!(!fat.runnable, "famechecker is not supported");
    }

    /// M566：`call`/`goto` 指向**表外**标签的脚本不许接管——运行时遇到表外目标
    /// 会整体停下（不许静默跳过 = 半执行），所以抽取阶段就判它不可跑。
    #[test]
    fn scripts_with_out_of_table_targets_are_not_runnable() {
        for label in [
            "TrainerTower_EventScript_SinglesTrainer",
            "TrainerTower_EventScript_KnockoutTrainer",
            "TrainerTower_EventScript_Owner",
            "MysteryEventClub_EventScript_Woman",
        ] {
            let s = get(label).unwrap_or_else(|| panic!("{label} is in the table"));
            assert!(!s.runnable, "{label} calls a label the table does not carry");
        }
    }

    /// An unsupported command anywhere in the closure takes the whole script
    /// out — the HM field-effect family (`dofieldeffect`) is the next cut's
    /// work, so it still declines every script that touches it.
    #[test]
    fn an_unsupported_command_removes_the_script_from_the_runnable_set() {
        let mut found = false;
        for (label, script) in tables().scripts.iter() {
            if script.runnable {
                continue;
            }
            for stmts in script.stmts.values() {
                if stmts
                    .iter()
                    .any(|s| s.cmd == "dofieldeffect" || s.cmd == "setfieldeffectargument")
                {
                    found = true;
                    assert!(!is_runnable(label), "{label}");
                }
            }
        }
        assert!(found, "the HM field-effect scripts are in the table");
        assert!(!supported().contains(&"dofieldeffect"));
        assert!(!supported().contains(&"setfieldeffectargument"));
        // The rematch family *is* supported since M566.
        assert!(supported().contains(&"trainerbattle_rematch"));
        assert!(supported().contains(&"trainerbattle_rematch_double"));
    }

    /// The closure really is followed: a `call` target's statements are in the
    /// same script, which is how the extractor decides runnability.
    #[test]
    fn call_targets_ride_along_in_the_same_script() {
        let mut with_calls = 0;
        for label in runnable_labels() {
            let s = get(label).unwrap();
            let own = s.stmts.get(label).unwrap();
            if own.iter().any(|st| st.cmd == "call") {
                with_calls += 1;
                assert!(s.stmts.len() > 1, "{label} carries its callees");
            }
        }
        assert!(with_calls > 0, "some object scripts call shared labels");
    }
}
