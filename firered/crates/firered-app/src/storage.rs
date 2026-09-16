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

/// Native save file name (working-directory relative, repo root for the CLI).
#[cfg(not(target_arch = "wasm32"))]
const SAVE_FILE: &str = "save.json";

/// localStorage key for the web build.
#[cfg(target_arch = "wasm32")]
const WEB_SAVE_KEY: &str = "firered.save";

/// `Some(Ok(json))` — a save is present; `None` — no save stored;
/// `Some(Err(e))` — present but unreadable.
pub fn read_save() -> Option<Result<String, String>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        match std::fs::read_to_string(SAVE_FILE) {
            Ok(raw) => Some(Ok(raw)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => Some(Err(e.to_string())),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_storage()?.get_item(WEB_SAVE_KEY).ok().flatten().map(Ok)
    }
}

pub fn has_save() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::path::Path::new(SAVE_FILE).is_file()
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
        std::fs::write(SAVE_FILE, json).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let storage = web_storage().ok_or_else(|| "localStorage unavailable".to_string())?;
        storage
            .set_item(WEB_SAVE_KEY, json)
            .map_err(|e| format!("localStorage set_item failed: {e:?}"))
    }
}

#[cfg(target_arch = "wasm32")]
fn web_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round-trip through the fixed slot. Runs inside a throwaway temp cwd:
    /// the fixed slot resolves relative to the process cwd, and blindly
    /// clearing `save.json` in the crate dir would clobber the real save the
    /// repo tracks. chdir is process-wide, so hold a lock and restore the
    /// original cwd even on assertion failure.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn write_read_roundtrip() {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = LOCK.lock().unwrap();
        let orig = std::env::current_dir().unwrap();
        let tmp = std::env::temp_dir().join(format!("firered-storage-test-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::env::set_current_dir(&tmp).unwrap();
        let result = std::panic::catch_unwind(|| {
            let payload = r#"{"probe":"firered-storage"}"#;
            assert!(!has_save());
            write_save(payload).expect("write");
            assert!(has_save());
            match read_save() {
                Some(Ok(raw)) => assert_eq!(raw, payload),
                other => panic!("unexpected read: {other:?}"),
            }
        });
        std::env::set_current_dir(orig).unwrap();
        std::fs::remove_dir_all(&tmp).ok();
        assert!(result.is_ok());
    }
}
