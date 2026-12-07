//! The decomp's object scripts, compiled (M565) — `assets/scripts/objects.json`
//! from `scripts/extract_object_scripts.py`.
//!
//! Each entry is one object event's script: the statements of its label plus
//! every label reachable through `call` / `goto` / `goto_if_*` / `call_if_*`.
//! A block that runs off its end carries the next label's statements along —
//! the assembler lays them out back to back, so that is where execution goes.
//! A script is **runnable** only when every command in that closure is in the
//! port's supported set — a half-executed scene is worse than the hand-written
//! line the port shows today, so anything else falls back wholesale.
//!
//! Both paths of `goto_if_questlog` belong to the closure. The runtime reads
//! the current Quest Log state into VAR_RESULT and jumps when it equals 2.

#[cfg(not(target_os = "none"))]
use std::collections::HashMap;
#[cfg(not(target_os = "none"))]
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/static_object_scripts.rs"));
include!(concat!(env!("OUT_DIR"), "/static_trainer_common.rs"));

#[cfg(not(target_os = "none"))]
const SCRIPTS_JSON: &str = include_str!("../../../assets/scripts/objects.json");
#[cfg(not(target_os = "none"))]
const TRIGGERS_JSON: &str = include_str!("../../../assets/scripts/triggers.json");
#[cfg(not(target_os = "none"))]
const MAP_SCRIPTS_JSON: &str = include_str!("../../../assets/scripts/map_scripts.json");

/// One asm-macro call: the command and its argument tokens, as written.
#[cfg(not(target_os = "none"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub cmd: &'static str,
    pub args: Vec<&'static str>,
}

#[cfg(target_os = "none")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stmt {
    pub cmd: &'static str,
    pub args: &'static [&'static str],
}

impl Stmt {
    #[inline]
    pub fn from_vec(cmd: &'static str, args: Vec<&'static str>) -> Self {
        #[cfg(not(target_os = "none"))]
        {
            Self { cmd, args }
        }
        #[cfg(target_os = "none")]
        {
            let args: &'static [&'static str] = if args.is_empty() {
                &[]
            } else {
                Box::leak(args.into_boxed_slice())
            };
            Self { cmd, args }
        }
    }
}

#[cfg(target_os = "none")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StmtMap(pub(crate) &'static [(&'static str, (u32, u32))]);

#[cfg(target_os = "none")]
impl StmtMap {
    #[inline]
    pub fn get(&self, label: &str) -> Option<&'static [Stmt]> {
        self.0
            .binary_search_by_key(&label, |&(k, _)| k)
            .ok()
            .map(|i| {
                let (s, e) = self.0[i].1;
                &STATIC_ALL_STMTS[s as usize..e as usize]
            })
    }

    #[inline]
    pub fn contains_key(&self, label: &str) -> bool {
        self.0.binary_search_by_key(&label, |&(k, _)| k).is_ok()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[inline]
    pub fn iter(
        &self,
    ) -> core::iter::Map<
        core::slice::Iter<'static, (&'static str, (u32, u32))>,
        fn(&'static (&'static str, (u32, u32))) -> (&'static &'static str, &'static [Stmt]),
    > {
        self.0
            .iter()
            .map(|(k, (s, e))| (k, &STATIC_ALL_STMTS[*s as usize..*e as usize]))
    }

    #[inline]
    pub fn values(
        &self,
    ) -> core::iter::Map<
        core::slice::Iter<'static, (&'static str, (u32, u32))>,
        fn(&'static (&'static str, (u32, u32))) -> &'static [Stmt],
    > {
        self.0
            .iter()
            .map(|&(_, (s, e))| &STATIC_ALL_STMTS[s as usize..e as usize])
    }
}

#[cfg(target_os = "none")]
impl<'a> IntoIterator for &'a StmtMap {
    type Item = (&'static &'static str, &'static [Stmt]);
    type IntoIter = core::iter::Map<
        core::slice::Iter<'static, (&'static str, (u32, u32))>,
        fn(&'static (&'static str, (u32, u32))) -> (&'static &'static str, &'static [Stmt]),
    >;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(target_os = "none")]
impl core::ops::Index<&str> for StmtMap {
    type Output = [Stmt];
    fn index(&self, label: &str) -> &[Stmt] {
        self.get(label).expect("script label present")
    }
}

/// One object's compiled script.
#[cfg(not(target_os = "none"))]
pub struct Script {
    pub runnable: bool,
    /// label -> statements. The object's own label is in here too.
    pub stmts: HashMap<&'static str, Vec<Stmt>>,
}

#[cfg(target_os = "none")]
pub struct Script {
    pub runnable: bool,
    pub stmts: StmtMap,
}

/// The specials whose own C function stores its answer in `gSpecialVar_Result`.
pub fn special_writes_result(name: &str) -> bool {
    STATIC_SPECIALS_WRITING_RESULT
        .binary_search_by_key(&name, |&k| k)
        .is_ok()
}

/// Whether Studio explicitly saved this script as authored content.
pub fn is_authored(label: &str) -> bool {
    STATIC_AUTHORED_SCRIPTS
        .binary_search_by_key(&label, |&k| k)
        .is_ok()
}

#[cfg(target_os = "none")]
mod gba_impl {
    use super::*;

    #[inline]
    fn find_script(table: &'static [(&'static str, Script)], label: &str) -> Option<&'static Script> {
        table
            .binary_search_by_key(&label, |(k, _)| *k)
            .ok()
            .map(|i| &table[i].1)
    }

    pub fn get(label: &str) -> Option<&'static Script> {
        find_script(STATIC_OBJ_SCRIPTS, label)
    }

    pub fn statements(root: &str, label: &str) -> Option<&'static [Stmt]> {
        if let Some(body) = find_script(STATIC_MAP_SCRIPTS, root)
            .or_else(|| get(root))
            .or_else(|| find_script(STATIC_TRIG_SCRIPTS, root))
            .and_then(|script| script.stmts.get(label))
        {
            return Some(body);
        }
        if let Some(body) = find_script(STATIC_MAP_SCRIPTS, label)
            .or_else(|| get(label))
            .or_else(|| find_script(STATIC_TRIG_SCRIPTS, label))
            .filter(|script| script.runnable)
            .and_then(|script| script.stmts.get(label))
        {
            return Some(body);
        }
        STATIC_SCRIPT_EXPORTS
            .binary_search_by_key(&label, |&(k, _)| k)
            .ok()
            .map(|i| {
                let (s, e) = STATIC_SCRIPT_EXPORTS[i].1;
                &STATIC_ALL_STMTS[s as usize..e as usize]
            })
    }

    pub fn is_runnable(label: &str) -> bool {
        get(label).is_some_and(|s| s.runnable)
    }

    pub fn is_runnable_without_link(label: &str) -> bool {
        is_runnable(label)
            || STATIC_DISCONNECTED_COUNTERS
                .binary_search_by_key(&label, |&k| k)
                .is_ok()
    }

    pub fn map_script_label(map: &str, tag: &str) -> Option<&'static str> {
        let idx = STATIC_MAP_SCRIPT_HOOKS
            .binary_search_by_key(&map, |&(k, _)| k)
            .ok()?;
        let hooks = STATIC_MAP_SCRIPT_HOOKS[idx].1;
        hooks
            .binary_search_by_key(&tag, |&(k, _)| k)
            .ok()
            .map(|i| hooks[i].1)
    }

    pub fn is_authored_map_hook(map: &str, tag: &str) -> bool {
        STATIC_MAP_AUTHORED_HOOKS
            .binary_search_by_key(&map, |&(k, _)| k)
            .ok()
            .is_some_and(|i| STATIC_MAP_AUTHORED_HOOKS[i].1.iter().any(|&t| t == tag))
    }

    pub fn is_map_script_runnable(map: &str, tag: &str) -> bool {
        map_script_label(map, tag).is_some_and(is_map_label_runnable)
    }

    pub fn map_script_stats() -> (usize, usize, usize) {
        STATIC_MAP_STATS
    }

    pub fn is_authored_condition(label: &str) -> bool {
        STATIC_MAP_CONDITIONS
            .binary_search_by_key(&label, |&(k, _)| k)
            .is_ok()
    }

    pub fn map_script_table(label: &str) -> Vec<(&'static str, &'static str, &'static str)> {
        if let Ok(idx) = STATIC_MAP_CONDITIONS.binary_search_by_key(&label, |&(k, _)| k) {
            return STATIC_MAP_CONDITIONS[idx].1.to_vec();
        }
        let Some(script) = find_script(STATIC_MAP_SCRIPTS, label) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        for stmts in script.stmts.values() {
            for st in stmts {
                if st.cmd == "map_script_2" && st.args.len() >= 3 {
                    rows.push((st.args[0], st.args[1], st.args[2]));
                }
            }
        }
        rows
    }

    pub fn get_trigger(label: &str) -> Option<&'static Script> {
        find_script(STATIC_MAP_SCRIPTS, label).or_else(|| find_script(STATIC_TRIG_SCRIPTS, label))
    }

    pub fn is_trigger_runnable(label: &str) -> bool {
        get_trigger(label).is_some_and(|s| s.runnable)
    }

    pub fn is_map_label_runnable(label: &str) -> bool {
        if let Ok(idx) = STATIC_MAP_CONDITIONS.binary_search_by_key(&label, |&(k, _)| k) {
            return STATIC_MAP_CONDITIONS[idx]
                .1
                .iter()
                .all(|&(_, _, sc)| get(sc).or_else(|| get_trigger(sc)).is_some_and(|s| s.runnable));
        }
        find_script(STATIC_MAP_SCRIPTS, label)
            .map(|s| s.runnable)
            .unwrap_or_else(|| {
                STATIC_MAP_AUTHORED_HOOKS.iter().any(|&(map, tags)| {
                    tags.iter()
                        .any(|&tag| map_script_label(map, tag) == Some(label))
                }) && get(label).is_some_and(|s| s.runnable)
            })
    }

    pub fn trigger_stats() -> (usize, usize, usize) {
        STATIC_TRIG_STATS
    }

    pub fn stats() -> (usize, usize, usize) {
        STATIC_OBJ_STATS
    }

    pub fn supported() -> &'static [&'static str] {
        STATIC_SUPPORTED_CMDS
    }

    pub fn runnable_labels() -> Vec<&'static str> {
        STATIC_OBJ_SCRIPTS
            .iter()
            .filter(|(_, s)| s.runnable)
            .map(|(k, _)| *k)
            .collect()
    }

    pub fn runnable_scripts() -> impl Iterator<Item = (&'static str, &'static Script)> {
        STATIC_OBJ_SCRIPTS
            .iter()
            .chain(STATIC_TRIG_SCRIPTS.iter())
            .chain(STATIC_MAP_SCRIPTS.iter())
            .filter(|(_, s)| s.runnable)
            .map(|(k, s)| (*k, s))
    }
}

#[cfg(target_os = "none")]
pub use gba_impl::*;

#[cfg(not(target_os = "none"))]
mod host_impl {
    use super::*;

pub(super) struct Tables {
    pub(super) disconnected_counters: std::collections::HashSet<String>,
    pub(super) scripts: HashMap<&'static str, Script>,
    pub(super) supported: Vec<&'static str>,
    pub(super) objects: usize,
    pub(super) compiled: usize,
    pub(super) runnable: usize,
}

/// Newly authored scripts do not carry the extractor's implicit giveitem
/// closure. Reuse the corpus' standard implementation, including its full-bag
/// branch, messages and fanfare, rather than reimplementing item rewards.
pub(super) fn attach_item_standard_scripts(scripts: &mut HashMap<&'static str, Script>) {
    let Some(donor) = scripts.iter()
        .filter(|(_, s)| s.stmts.contains_key("Std_ObtainItem"))
        .min_by_key(|(name, _)| **name).map(|(_, s)| s) else { return; };
    let mut standard = HashMap::new();
    let mut pending = vec!["Std_ObtainItem"];
    while let Some(label) = pending.pop() {
        if standard.contains_key(label) { continue; }
        let Some(commands) = donor.stmts.get(label) else { continue; };
        for stmt in commands {
            if stmt.cmd.starts_with("call") || stmt.cmd.starts_with("goto") {
                if let Some(target) = stmt.args.last() {
                    if donor.stmts.contains_key(target) { pending.push(*target); }
                }
            }
        }
        standard.insert(label, commands.clone());
    }
    for script in scripts.values_mut() {
        if !script.stmts.contains_key("Std_ObtainItem") && script.stmts.values()
            .any(|commands| commands.iter().any(|s| s.cmd == "giveitem"))
        {
            for (label, commands) in &standard {
                script.stmts.entry(label).or_insert_with(|| commands.clone());
            }
        }
    }
}

/// Studio records are independently authored lexical scopes, unlike the
/// extractor's pre-expanded closures. Link reachable external entries once at
/// load time so the existing interpreter and debugger share the same source.
pub(super) fn link_external_scripts(scripts: &mut HashMap<&'static str, Script>) {
    fn target_index(stmt: &Stmt) -> Option<usize> {
        match stmt.cmd {
            "call" | "goto" => Some(0),
            "trainerbattle_single" => Some(3),
            "trainerbattle_double" => Some(4),
            cmd if cmd.starts_with("call_if_") || cmd.starts_with("goto_if_") => stmt.args.len().checked_sub(1),
            _ => None,
        }
    }
    let mut updates = Vec::new();
    for (&entry, script) in scripts.iter() {
        // Most native closures are already complete; avoid copying them.
        let external = script.stmts.values().flatten().any(|stmt| {
            target_index(stmt).and_then(|i| stmt.args.get(i)).is_some_and(|target|
                !script.stmts.contains_key(target) && scripts.get(target)
                    .is_some_and(|s| s.runnable && s.stmts.contains_key(target)))
        });
        if !external { continue; }
        let mut linked = HashMap::new();
        let mut names = HashMap::<(&str, &str), &'static str>::new();
        let mut pending: Vec<_> = script.stmts.keys().map(|&label| (entry, label)).collect();
        let mut visited = std::collections::HashSet::new();
        while let Some((scope, label)) = pending.pop() {
            if !visited.insert((scope, label)) { continue; }
            let source = &scripts[scope];
            let mut commands = source.stmts[label].clone();
            let key = *names.entry((scope, label)).or_insert_with(|| {
                if scope == entry { label } else { Box::leak(format!("{scope}::{label}").into_boxed_str()) }
            });
            for stmt in &mut commands {
                let Some(index) = target_index(stmt) else { continue; };
                let Some(&target) = stmt.args.get(index) else { continue; };
                let target_scope = if source.stmts.contains_key(target) { scope }
                    else if scripts.get(target).is_some_and(|s| s.runnable && s.stmts.contains_key(target)) { target }
                    else { continue; };
                stmt.args[index] = *names.entry((target_scope, target)).or_insert_with(|| {
                    if target_scope == entry { target }
                    else { Box::leak(format!("{target_scope}::{target}").into_boxed_str()) }
                });
                pending.push((target_scope, target));
            }
            // The implicit call in giveitem also belongs to the callee scope.
            if commands.iter().any(|s| s.cmd == "giveitem") && source.stmts.contains_key("Std_ObtainItem") {
                pending.push((scope, "Std_ObtainItem"));
            }
            linked.insert(key, commands);
        }
        updates.push((entry, linked));
    }
    for (entry, linked) in updates { scripts.get_mut(entry).unwrap().stmts = linked; }
}

struct StrInterner {
    seen: std::collections::HashSet<&'static str>,
}

impl StrInterner {
    fn new() -> Self {
        Self {
            seen: std::collections::HashSet::with_capacity(4096),
        }
    }

    fn resolve(&mut self, cow: std::borrow::Cow<'static, str>) -> &'static str {
        match cow {
            std::borrow::Cow::Borrowed(s) => s,
            std::borrow::Cow::Owned(s) => {
                if let Some(&existing) = self.seen.get(s.as_str()) {
                    return existing;
                }
                let leaked: &'static str = Box::leak(s.into_boxed_str());
                self.seen.insert(leaked);
                leaked
            }
        }
    }
}

#[derive(serde::Deserialize)]
struct RawStmt<'a>(
    #[serde(borrow)] &'a str,
    #[serde(default, borrow)] Vec<std::borrow::Cow<'a, str>>,
);

#[derive(serde::Deserialize)]
struct RawScript<'a> {
    runnable: bool,
    #[serde(borrow)]
    stmts: HashMap<&'a str, Vec<RawStmt<'a>>>,
}

fn convert_raw_script(rs: RawScript<'static>, interner: &mut StrInterner) -> Script {
    let stmts = rs
        .stmts
        .into_iter()
        .map(|(k, list)| {
            let stmts = list
                .into_iter()
                .map(|RawStmt(cmd, args)| {
                    let args = args
                        .into_iter()
                        .map(|a| interner.resolve(a))
                        .collect();
                    Stmt { cmd, args }
                })
                .collect();
            (k, stmts)
        })
        .collect();
    Script {
        runnable: rs.runnable,
        stmts,
    }
}

pub(super) fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct RawEngine<'a> {
            #[serde(default, borrow)]
            scripts: HashMap<&'a str, RawScript<'a>>,
        }
        #[derive(serde::Deserialize)]
        struct Raw<'a> {
            #[serde(default)]
            disconnected_counters: std::collections::HashSet<String>,
            #[serde(borrow)]
            supported: Vec<std::borrow::Cow<'a, str>>,
            objects: usize,
            compiled: usize,
            runnable: usize,
            #[serde(borrow)]
            scripts: HashMap<&'a str, RawScript<'a>>,
            #[serde(default, borrow)]
            engine: Option<RawEngine<'a>>,
        }
        let raw: Raw<'static> = serde_json::from_str(SCRIPTS_JSON).expect("object scripts parse");
        let mut interner = StrInterner::new();
        let engine_scripts = raw
            .engine
            .map(|e| e.scripts)
            .unwrap_or_default()
            .into_iter()
            .map(|(label, rs)| (label, convert_raw_script(rs, &mut interner)))
            .collect::<HashMap<_, _>>();
        let mut scripts = raw
            .scripts
            .into_iter()
            .map(|(label, rs)| (label, convert_raw_script(rs, &mut interner)))
            .chain(engine_scripts)
            .collect();
        attach_item_standard_scripts(&mut scripts);
        link_external_scripts(&mut scripts);
        Tables {
            disconnected_counters: raw.disconnected_counters,
            scripts,
            supported: raw
                .supported
                .into_iter()
                .map(|s| interner.resolve(s))
                .chain(["showinterface"])
                .collect(),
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

/// Resolve a frame in its original closure first, then an exported runnable
/// script. Studio programs reference other records without copying their bodies.
/// Shared native helpers (including Std_ObtainItem) are exported from compiled
/// closures in stable root order; unsupported closures never become callable.
pub fn statements(root: &str, label: &str) -> Option<&'static [Stmt]> {
    if let Some(body) = map_script_tables()
        .scripts
        .get(root)
        .or_else(|| get(root))
        .or_else(|| trigger_tables().scripts.get(root))
        .and_then(|script| script.stmts.get(label))
    {
        return Some(body.as_slice());
    }
    if let Some(body) = map_script_tables()
        .scripts
        .get(label)
        .or_else(|| get(label))
        .or_else(|| trigger_tables().scripts.get(label))
        .filter(|script| script.runnable)
        .and_then(|script| script.stmts.get(label))
    {
        return Some(body.as_slice());
    }
    static EXPORTS: OnceLock<HashMap<&'static str, &'static [Stmt]>> = OnceLock::new();
    EXPORTS.get_or_init(|| {
        let mut exports = HashMap::new();
        for scripts in [&tables().scripts, &map_script_tables().scripts, &trigger_tables().scripts] {
            let mut roots: Vec<_> = scripts.iter().filter(|(_, script)| script.runnable).collect();
            roots.sort_unstable_by_key(|(root, _)| **root);
            for (_, script) in roots {
                for (&label, body) in &script.stmts {
                    exports.entry(label).or_insert(body.as_slice());
                }
            }
        }
        exports
    }).get(label).copied()
}

/// Whether the executor may take this object's script over.
pub fn is_runnable(label: &str) -> bool {
    get(label).map(|s| s.runnable).unwrap_or(false)
}

/// Includes counters whose no-partner branches the extractor verified.
pub fn is_runnable_without_link(label: &str) -> bool {
    is_runnable(label) || tables().disconnected_counters.contains(label)
}

/// The map-script table (M586): every map's `<Map>_MapScripts::` block
/// (`assets/scripts/map_scripts.json`). The labels are compiled with the same
/// rules as the object/trigger scripts and live in the *same* runtime table
/// (`trigger_tables`), so `start_script` resolves them too — what differs is
/// only *when* they run (`MapHeaderRunScriptType` at a map load,
/// `TryRunOnFrameMapScript` per frame, src/script.c:400-450).
pub(super) fn map_script_tables() -> &'static MapScripts {
    static TABLES: OnceLock<MapScripts> = OnceLock::new();
    TABLES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Raw<'a> {
            #[serde(borrow)]
            maps: HashMap<&'a str, HashMap<&'a str, &'a str>>,
            #[serde(default)]
            studio_bindings: HashMap<String, Vec<String>>,
            #[serde(default)]
            studio_conditions: HashMap<String, Vec<StudioMapCondition>>,
            compiled: usize,
            runnable: usize,
            #[serde(borrow)]
            scripts: HashMap<&'a str, RawScript<'a>>,
        }
        let raw: Raw<'static> =
            serde_json::from_str(MAP_SCRIPTS_JSON).expect("map scripts parse");
        let mut interner = StrInterner::new();
        let scripts = raw
            .scripts
            .into_iter()
            .map(|(label, rs)| (label, convert_raw_script(rs, &mut interner)))
            .collect();
        MapScripts {
            maps: raw.maps,
            scripts,
            authored: raw.studio_bindings,
            conditions: raw.studio_conditions,
            compiled: raw.compiled,
            runnable: raw.runnable,
        }
    })
}

/// One map's script table: tag -> label, plus the compiled scripts.
#[derive(serde::Deserialize)]
pub(super) struct StudioMapCondition { var: String, value: String, script: String }

pub(super) struct MapScripts {
    pub(super) conditions: HashMap<String, Vec<StudioMapCondition>>,
    pub(super) authored: HashMap<String, Vec<String>>,
    pub(super) maps: HashMap<&'static str, HashMap<&'static str, &'static str>>,
    pub(super) scripts: HashMap<&'static str, Script>,
    pub(super) compiled: usize,
    pub(super) runnable: usize,
}

/// The label a map's script table carries for `tag` (`on_load`,
/// `on_transition`, `on_resume`, `on_frame`, `on_warp_into_map`,
/// `on_return_to_field`, `on_dive_warp`) — `MapHeaderGetScriptTable`
/// (src/script.c:381-398).
pub fn map_script_label(map: &str, tag: &str) -> Option<&'static str> {
    map_script_tables().maps.get(map)?.get(tag).copied()
}

/// Whether that label's whole closure is supported (`runnable`) — the port
/// only takes a map script over when nothing in it would half-run.
pub fn is_authored_map_hook(map: &str, tag: &str) -> bool {
    map_script_tables().authored.get(map).is_some_and(|tags| tags.iter().any(|t| t == tag))
}

pub fn is_map_script_runnable(map: &str, tag: &str) -> bool {
    map_script_label(map, tag).is_some_and(is_map_label_runnable)
}

/// `(maps with a script table, compiled labels, runnable labels)`.
pub fn map_script_stats() -> (usize, usize, usize) {
    let t = map_script_tables();
    (t.maps.len(), t.compiled, t.runnable)
}

/// The table rows a `*_OnFrame` / `*_OnWarpIntoMap` label carries:
/// `(var, value, dest)` triples, in file order (`MapHeaderCheckScriptTable`,
/// src/script.c:407-432 — the comparison is `value(var1) == value(var2)`,
/// where an id that is not a var reads as itself).
pub fn is_authored_condition(label: &str) -> bool { map_script_tables().conditions.contains_key(label) }

pub fn map_script_table(label: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    if let Some(rows) = map_script_tables().conditions.get(label) {
        return rows.iter().map(|r| (r.var.as_str(),r.value.as_str(),r.script.as_str())).collect();
    }
    let Some(script) = map_script_tables().scripts.get(label) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for stmts in script.stmts.values() {
        for st in stmts {
            if st.cmd == "map_script_2" && st.args.len() >= 3 {
                rows.push((st.args[0], st.args[1], st.args[2]));
            }
        }
    }
    rows
}

/// The second table (M579): the coord-event / bg-event scripts
/// (`assets/scripts/triggers.json`). A coord event runs by the label its own
/// map data carries (`GetCoordEventScriptAtPosition`,
/// src/field_control_avatar.c:1044-1062), so the port needs these compiled to
/// run the Trainer Tower's lobby entry trigger and its floor battle rows.
pub(super) fn trigger_tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Raw<'a> {
            triggers: usize,
            compiled: usize,
            runnable: usize,
            #[serde(borrow)]
            scripts: HashMap<&'a str, RawScript<'a>>,
        }
        let raw: Raw<'static> =
            serde_json::from_str(TRIGGERS_JSON).expect("trigger scripts parse");
        let mut interner = StrInterner::new();
        let scripts = raw
            .scripts
            .into_iter()
            .map(|(label, rs)| (label, convert_raw_script(rs, &mut interner)))
            .collect();
        Tables {
            disconnected_counters: Default::default(),
            scripts,
            supported: Vec::new(),
            objects: raw.triggers,
            compiled: raw.compiled,
            runnable: raw.runnable,
        }
    })
}

/// The compiled script behind a coord event's (or a sign's) label — or a
/// map-script label (M586): the map scripts are compiled the same way and are
/// run by the same executor, only their *moment* differs.
pub fn get_trigger(label: &str) -> Option<&'static Script> {
    map_script_tables()
        .scripts
        .get(label)
        .or_else(|| trigger_tables().scripts.get(label))
}

/// Whether the executor may take this trigger's script over.
pub fn is_trigger_runnable(label: &str) -> bool {
    get_trigger(label).map(|s| s.runnable).unwrap_or(false)
}

/// Whether a map's script table label runs whole — `is_trigger_runnable` for a
/// label the map-script table carries (the port declines it otherwise and the
/// hand-written path stays, M586).
pub fn is_map_label_runnable(label: &str) -> bool {
    let tables = map_script_tables();
    if let Some(rows) = tables.conditions.get(label) {
        return rows.iter().all(|r| get(&r.script).or_else(|| get_trigger(&r.script)).is_some_and(|s| s.runnable));
    }
    tables.scripts.get(label).map(|s| s.runnable).unwrap_or_else(|| {
        tables.authored.iter().any(|(map,tags)| tags.iter().any(|tag| map_script_label(map,tag)==Some(label)))
            && get(label).is_some_and(|s| s.runnable)
    })
}

/// `(trigger scripts seen, compiled, runnable)`.
pub fn trigger_stats() -> (usize, usize, usize) {
    let t = trigger_tables();
    (t.objects, t.compiled, t.runnable)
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

/// All admitted object, coordinate, background and map programs, with their original roots.
pub fn runnable_scripts() -> impl Iterator<Item = (&'static str, &'static Script)> {
    tables().scripts.iter()
        .chain(&trigger_tables().scripts)
        .chain(&map_script_tables().scripts)
        .filter(|(_, script)| script.runnable)
        .map(|(&label, script)| (label, script))
}
}

#[cfg(not(target_os = "none"))]
pub use host_impl::*;

#[cfg(test)]
mod tests {
    #[cfg(target_os = "none")]
    use super::host_impl::*;
    use super::*;

    #[test]
    fn external_links_preserve_scopes_recursion_and_local_precedence() {
        let stmt = |cmd, args| Stmt { cmd, args };
        let mut scripts = HashMap::from([
            ("A", Script { runnable: true, stmts: HashMap::from([
                ("A", vec![stmt("call", vec!["B"]), stmt("goto", vec!["Done"])]),
                ("Done", vec![stmt("end", vec![])]),
            ]) }),
            ("B", Script { runnable: true, stmts: HashMap::from([
                ("B", vec![stmt("call_if_eq", vec!["VAR_RESULT", "1", "Done"]), stmt("call", vec!["A"])]),
                ("Done", vec![stmt("return", vec![])]),
            ]) }),
            ("Local", Script { runnable: true, stmts: HashMap::from([
                ("Local", vec![stmt("call", vec!["B"])]),
                ("B", vec![stmt("return", vec![])]),
            ]) }),
        ]);
        link_external_scripts(&mut scripts);
        let a = &scripts["A"].stmts;
        assert_eq!(a["A"][0].args, vec!["B::B"]);
        assert_eq!(a["A"][1].args, vec!["Done"]);
        assert_eq!(a["B::B"][0].args, vec!["VAR_RESULT", "1", "B::Done"]);
        assert_eq!(a["B::B"][1].args, vec!["A"]);
        assert_eq!(a["B::Done"][0].cmd, "return");
        assert_eq!(a["Done"][0].cmd, "end");
        assert_eq!(a.len(),4,"recursive links terminate without duplicating scopes");
        assert_eq!(scripts["Local"].stmts.len(),2);
        assert_eq!(scripts["Local"].stmts["Local"][0].args,vec!["B"]);
    }

    #[test]
    fn authored_giveitem_inherits_only_the_standard_closure() {
        let donor = get("CeladonCity_Condominiums_1F_EventScript_TeaWoman").unwrap();
        let mut scripts = HashMap::from([
            ("Donor", Script { runnable: true, stmts: donor.stmts.clone() }),
            ("Authored", Script { runnable: true, stmts: HashMap::from([
                ("Authored", vec![Stmt { cmd: "giveitem", args: vec!["ITEM_POTION", "1"] }]),
            ]) }),
            ("Unrelated", Script { runnable: true, stmts: HashMap::new() }),
        ]);
        attach_item_standard_scripts(&mut scripts);
        let authored = &scripts["Authored"];
        assert_eq!(authored.stmts["Std_ObtainItem"], donor.stmts["Std_ObtainItem"]);
        assert_eq!(authored.stmts["EventScript_NoRoomForItem"], donor.stmts["EventScript_NoRoomForItem"]);
        for commands in authored.stmts.values() {
            for stmt in commands {
                if stmt.cmd.starts_with("call") || stmt.cmd.starts_with("goto") {
                    assert!(authored.stmts.contains_key(stmt.args.last().unwrap()));
                }
            }
        }
        assert!(!authored.stmts.contains_key("CeladonCity_Condominiums_1F_EventScript_TeaWoman"));
        assert!(scripts["Unrelated"].stmts.is_empty());
        assert_eq!(scripts["Donor"].stmts, donor.stmts);
        let once = scripts["Authored"].stmts.clone();
        attach_item_standard_scripts(&mut scripts);
        assert_eq!(scripts["Authored"].stmts, once);
    }

    /// The table carries the objects the audit counted, and the runnable
    /// share is the one the coverage script prints.
    #[test]
    fn the_table_holds_the_objects_and_their_runnable_share() {
        let (objects, compiled, runnable) = stats();
        assert!(objects > 1200, "object scripts with labels: {objects}");
        assert!(compiled > 1200, "compiled: {compiled}");
        assert!(runnable > 700, "runnable: {runnable}");
        assert_eq!(runnable, compiled, "every compiled object script is runnable");
        assert!(supported().contains(&"msgbox"));
        assert!(supported().contains(&"goto_if_questlog"));
        assert!(supported().contains(&"trainerbattle_single"));
    }

    /// A plain talker compiles to its statements, `runnable`; the Fat Man's
    /// `famechecker FAMECHECKER_BROCK, 2` is the macro's own three statements
    /// since M566, so his script is in too.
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
        assert!(fat.runnable, "famechecker is compiled since M566");
        let stmts = fat
            .stmts
            .get("PewterCity_EventScript_FatMan")
            .expect("own label");
        assert_eq!(stmts[0].cmd, "lock");
        assert_eq!(stmts[1].cmd, "faceplayer");
        // The macro's two `setvar`s (the constants resolved) and its special.
        assert_eq!(stmts[2].cmd, "setvar");
        assert_eq!(stmts[2].args, ["VAR_0x8004", "2"], "FAMECHECKER_BROCK");
        assert_eq!(stmts[3].args, ["VAR_0x8005", "2"]);
        assert_eq!(stmts[4].cmd, "special");
        assert_eq!(stmts[4].args[0], "SetFlavorTextFlagFromSpecialVars");
    }

    /// M566：`call`/`goto` 指向**表外**标签时运行时整体停下（不许静默跳过 =
    /// 半执行），所以抽取阶段就把它判成不可跑——反过来，凡是进了 `runnable` 集的
    /// 脚本，它每一个控制流目标都必须在表里，这条断言就是那个承诺。
    #[test]
    fn no_runnable_script_jumps_outside_the_table() {
        let mut targets = 0;
        for label in runnable_labels() {
            let s = get(label).unwrap();
            for stmts in s.stmts.values() {
                for st in stmts {
                    let target = match st.cmd {
                        "call" | "goto" => st.args.first().copied(),
                        c if c.starts_with("goto_if_") || c.starts_with("call_if_") => {
                            st.args.last().copied()
                        }
                        _ => None,
                    };
                    if let Some(t) = target {
                        targets += 1;
                        // The runtime resolves a jump inside the run's own
                        // frame map (`script.stmts`), so that is where every
                        // target has to be.
                        assert!(
                            s.stmts.contains_key(t),
                            "{label} jumps to {t}, which the script does not carry"
                        );
                    }
                }
            }
        }
        assert!(targets > 0, "runnable scripts do jump around");
    }

    /// 落穿：标签并不结束一段脚本——汇编把下一个字节紧接在上一段后面，所以一段
    /// 跑完末尾就继续执行下一个标签。`TrainerTower_Lobby/scripts.inc:111-115` 的
    /// `…ThanksForCompeting` 用 `msgbox` 结尾，后面紧跟 `…ReceptionistEnd` 的
    /// `release; end`：抽取阶段把尾巴抄了进来，端口不会停在两段之间（否则
    /// `release` 永远跑不到）。`switch`/`case`（:1765-1772）则展开成
    /// `copyvar` + `goto_if_eq` 的跳表。
    #[test]
    fn a_block_that_falls_through_carries_the_next_blocks_tail() {
        let s = get("TrainerTower_Lobby_EventScript_Receptionist").expect("the receptionist");
        let tail = s
            .stmts
            .get("TrainerTower_Lobby_EventScript_ThanksForCompeting")
            .expect("the branch");
        assert_eq!(tail[0].cmd, "msgbox");
        let cmds: Vec<&str> = tail.iter().map(|s| s.cmd).collect();
        assert_eq!(
            &cmds[cmds.len() - 2..],
            ["release", "end"],
            "the next label's statements ride along"
        );

        let triangle = get("BirthIsland_Exterior_EventScript_Triangle").expect("the triangle");
        let stmts = triangle
            .stmts
            .get("BirthIsland_Exterior_EventScript_Triangle")
            .expect("own label");
        assert!(
            stmts.iter().any(|s| s.cmd == "copyvar" && s.args[0] == "VAR_0x8000"),
            "`switch VAR_RESULT` -> copyvar VAR_0x8000, VAR_RESULT"
        );
        assert!(
            stmts
                .iter()
                .any(|s| s.cmd == "goto_if_eq"
                    && s.args[0] == "VAR_0x8000"
                    && s.args[2] == "BirthIsland_Exterior_EventScript_Deoxys"),
            "`case 2, …` -> goto_if_eq VAR_0x8000, 2, …"
        );
        assert!(
            !stmts.iter().any(|s| s.cmd.starts_with("case") || s.cmd.ends_with(':')),
            "no macro call and no bare label survives as a command"
        );
    }

    /// The distribution man's dynamic entry is now supported. Its saved RAM
    /// closure is admitted by the field owner, while the static caller remains
    /// the original Cable Club script. Island scripts retain expanded native
    /// commands rather than authored seteventmon shorthands.
    #[test]
    fn distribution_and_event_island_script_closures_are_runnable() {
        let label="CableClub_EventScript_MysteryGiftMan";
        let script=get(label).expect("original distribution script");
        assert!(is_runnable(label));
        assert!(script.stmts.values().flatten().any(|row|row.cmd=="trywondercardscript"));
        assert!(supported().contains(&"trywondercardscript"));
        assert!(is_runnable("BirthIsland_Exterior_EventScript_Triangle"));
        assert!(is_runnable("NavelRock_Base_EventScript_Lugia"));
        // Authored scripts retain main's direct seteventmon compatibility,
        // while imported original closures must contain the expanded native calls.
        for label in ["BirthIsland_Exterior_EventScript_Triangle", "NavelRock_Base_EventScript_Lugia"] {
            assert!(tables().scripts[label].stmts.values().all(|commands|
                commands.iter().all(|command| command.cmd != "seteventmon")),
                "original seteventmon macro must be expanded: {label}");
        }
        assert!(supported().contains(&"hideobjectat"), "the link club's own come in");
        assert!(!supported().contains(&"ttower_getspeech"), "expanded, not a command");
        // M579: the tower's own scripts *are* runnable now — every trainer,
        // the receptionist, the owner and the lobby entry trigger.
        for label in [
            "TrainerTower_EventScript_SinglesTrainer",
            "TrainerTower_EventScript_DoublesTrainer1",
            "TrainerTower_EventScript_KnockoutTrainer",
            "TrainerTower_EventScript_Owner",
            "TrainerTower_Lobby_EventScript_Receptionist",
        ] {
            assert!(is_runnable(label), "{label} runs since M579");
        }
        assert!(is_runnable("TrainerTower_Lobby_EventScript_Receptionist"), "the receptionist runs");
        // The lobby's own trigger scripts came in with the second table.
        assert!(is_trigger_runnable("TrainerTower_Lobby_EventScript_EntryTrigger"));
        assert!(is_trigger_runnable("TrainerTower_EventScript_SingleBattleTrigger"));
        let (triggers, compiled, runnable) = trigger_stats();
        assert!(triggers > 400, "trigger scripts: {triggers}");
        assert_eq!(compiled, triggers, "every trigger script compiles");
        assert_eq!(runnable, compiled, "every compiled trigger script is runnable");
        // The families M577 added *are* supported.
        for cmd in [
            "givemon",
            "getpartysize",
            "additem",
            "removeitem",
            "setmetatile",
            "checkcoins",
            "addcoins",
            "removecoins",
            "showmonpic",
            "hidemonpic",
            "setmonmove",
            "getplayerxy",
            "fadedefaultbgm",
            "goto_if_lt",
            "goto_if_gt",
        ] {
            assert!(supported().contains(&cmd), "{cmd} is supported since M577");
        }
        // The rematch family *is* supported since M566.
        assert!(supported().contains(&"trainerbattle_rematch"));
        assert!(supported().contains(&"trainerbattle_rematch_double"));
    }

    /// The `gSpecialVar_Result` writer table (M772) holds exactly the shape
    /// the scripts depend on: the three the port's own counters read after a
    /// *plain* `special`, and none of the string/other-var fillers.
    #[test]
    fn the_special_result_table_matches_the_scripts_conventions() {
        for name in ["IsMonOTIDNotPlayers", "IsSelectedMonEgg", "GetNumMovesSelectedMonHas"] {
            assert!(special_writes_result(name), "{name} writes gSpecialVar_Result");
        }
        for name in [
            "BufferMonNickname",
            "GetDaycareCost",
            "GetDaycareMonNicknames",
            "MoveDeleterForgetMove",
            "BufferMoveDeleterNicknameAndMove",
            "GiveEggFromDaycare",
            "ForcePlayerOntoBike",
        ] {
            assert!(!special_writes_result(name), "{name} does not touch VAR_RESULT");
        }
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
    #[test]
    fn frame_resolution_preserves_closures_and_exports_runnable_helpers() {
        for scripts in [&tables().scripts, &map_script_tables().scripts, &trigger_tables().scripts] {
            for (&root, script) in scripts {
                for (&label, body) in &script.stmts {
                    assert_eq!(statements(root, label), Some(body.as_slice()), "{root}: {label}");
                }
                if script.runnable {
                    if let Some(body) = script.stmts.get(root) {
                        assert_eq!(statements("Studio_Uncompiled_Caller", root), Some(body.as_slice()));
                    }
                }
            }
        }
        for label in ["Std_ObtainItem", "Std_FindItem"] {
            let body = statements("Studio_Uncompiled_Caller", label).expect("shared standard helper");
            assert!(!body.is_empty());
        }
        assert!(statements("Studio_Uncompiled_Caller", "Studio_Missing_Target").is_none());
    }

}
