//! The fixed save slot's persistence backend.
//!
//! Native (desktop/CLI) keeps the save as `save.json` in the working
//! directory — the same file the `--save/--load` flags and the debug
//! server's `save` command use. Web (wasm32) has no file system, so the
//! save lives in `window.localStorage` under `firered.save` (the same
//! scheme pokered-web uses for its save). Both backends expose the same
//! three operations: does a save exist, read its JSON, write its JSON.
//!
//! The path-taking `FireRedGame::save_to_file`/`load_from_file` stay on
//! `std::fs`: they serve the native CLI/debug harness only (the web build
//! never compiles the debug server, and `std::fs` still *compiles* on
//! wasm32 — the calls just fail at runtime, which nothing on the web path
//! reaches).
//!
//! M879 split the same three operations into a path-taking core
//! ([`read_save_at`] / [`has_save_at`] / [`write_save_at`]) with the default
//! `save.json` slot as thin wrappers. The tests drive their own throwaway
//! path through that core; they used to change the *process* working
//! directory instead, which is a global every other test's relative read
//! inherits — `title`'s own `save.json` reads went blank whenever
//! `cargo test`'s threads happened to overlap, which is what made the
//! routine battery red at random.

/// Native save file name (working-directory relative, repo root for the CLI).
#[cfg(not(target_arch = "wasm32"))]
const SAVE_FILE: &str = "save.json";

// Each native engine worker owns its save location; never change process cwd.
#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static SAVE_PATH: std::cell::RefCell<std::path::PathBuf> =
        std::cell::RefCell::new(std::path::PathBuf::from(SAVE_FILE));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_save_directory(directory: &std::path::Path) -> Result<(), String> {
    if !directory.is_absolute() { return Err("save directory must be absolute".into()); }
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    SAVE_PATH.with(|path| *path.borrow_mut() = directory.join(SAVE_FILE));
    Ok(())
}

/// localStorage key for the web build.
#[cfg(target_arch = "wasm32")]
const WEB_SAVE_KEY: &str = "firered.save";

/// `Some(Ok(json))` — a save is present; `None` — no save stored;
/// `Some(Err(e))` — present but unreadable.
pub fn read_save() -> Option<Result<String, String>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SAVE_PATH.with(|path| read_save_at(&path.borrow()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_storage()?.get_item(WEB_SAVE_KEY).ok().flatten().map(Ok)
    }
}

pub fn has_save() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SAVE_PATH.with(|path| has_save_at(&path.borrow()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_storage()
            .and_then(|s| s.get_item(WEB_SAVE_KEY).ok().flatten())
            .is_some()
    }
}

pub fn write_save(json: &str) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SAVE_PATH.with(|path| write_save_at(&path.borrow(), json))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let storage = web_storage().ok_or_else(|| "localStorage unavailable".to_string())?;
        storage
            .set_item(WEB_SAVE_KEY, json)
            .map_err(|e| format!("localStorage set_item failed: {e:?}"))
    }
}

/// The same read at an explicit path (M879) — the default slot is
/// `save.json` under the working directory, but the tests use their own
/// throwaway path rather than changing the process cwd.
pub fn read_save_at(path: &std::path::Path) -> Option<Result<String, String>> {
    match std::fs::read_to_string(path) {
        Ok(raw) => Some(Ok(raw)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => Some(Err(e.to_string())),
    }
}

pub fn has_save_at(path: &std::path::Path) -> bool {
    path.is_file()
}

/// The write at an explicit path (M879), and **atomically**: the bytes land
/// in a sibling `.tmp` file that is then renamed over the slot, so a reader
/// (the title screen's own `LoadGameSave`, which runs on the same filesystem
/// in another test thread) sees either the old save or the new one and never
/// a half-written file.
pub fn write_save_at(path: &std::path::Path, json: &str) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(target_arch = "wasm32")]
fn web_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn configured_save_directory_is_thread_local() {
        let root = std::env::temp_dir().join(format!("firered-mobile-save-{}", std::process::id()));
        let workers: Vec<_> = (0..2).map(|i| {
            let dir = root.join(i.to_string());
            std::thread::spawn(move || {
                assert!(set_save_directory(std::path::Path::new("relative")).is_err());
                set_save_directory(&dir).unwrap();
                let data = format!("{{\"worker\":{i}}}");
                write_save(&data).unwrap();
                assert_eq!(read_save().unwrap().unwrap(), data);
                assert!(has_save());
            })
        }).collect();
        for worker in workers { worker.join().unwrap(); }
        assert_ne!(std::fs::read(root.join("0/save.json")).unwrap(), std::fs::read(root.join("1/save.json")).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Round-trip through the fixed slot's path-taking core (M879) at a
    /// throwaway path. The old version changed the *process* working
    /// directory to keep `save.json` out of the crate dir — but the cwd is
    /// global: while it was switched, every other test's relative read
    /// resolved somewhere else, and `title::tests::b_from_the_menu_restarts_
    /// the_title_startup` (which reads the cwd's own `save.json` through the
    /// title screen's `LoadGameSave`) failed whenever the threads overlapped.
    /// Nothing here touches the cwd or the repo's save any more, and the
    /// write goes through `write_save_at`'s temp-file + rename the same way
    /// the production slot does.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn write_read_roundtrip() {
        let dir = std::env::temp_dir().join(format!("firered-storage-test-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.json");
        let payload = r#"{"probe":"firered-storage"}"#;
        assert!(!has_save_at(&path), "a fresh path has no save");
        write_save_at(&path, payload).expect("write");
        assert!(has_save_at(&path), "the write lands in the slot");
        match read_save_at(&path) {
            Some(Ok(raw)) => assert_eq!(raw, payload),
            other => panic!("unexpected read: {other:?}"),
        }
        // The atomic write leaves no `.tmp` behind.
        assert!(!dir.join("save.json.tmp").exists(), "the temp file is renamed away");
        std::fs::remove_dir_all(&dir).ok();
    }
}
