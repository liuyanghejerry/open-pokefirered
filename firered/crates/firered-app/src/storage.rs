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

/// Bare-metal GBA Flash `.sav` persistence hooks (`target_os = "none"`).
/// Avoids heap-heavy JSON string round-trips when reading/writing `SaveState`
/// directly to the 128 KiB cartridge Flash while still supporting callers of
/// `read_save()` / `write_save()`.
#[derive(Clone, Copy)]
pub struct BareMetalSaveBackend {
    pub has_save: fn() -> bool,
    pub read_state: fn() -> Option<Result<Box<firered_data::SaveState>, String>>,
    pub read_hall_of_fame_state: fn() -> Result<Box<firered_data::SaveState>, String>,
    pub write_state: fn(
        state: &firered_data::SaveState,
        include_hof: bool,
        overwrite_different_file: bool,
    ) -> Result<(), String>,
    pub clear_save: fn() -> Result<(), String>,
}

#[cfg(target_os = "none")]
static BARE_METAL_BACKEND: std::sync::Mutex<Option<BareMetalSaveBackend>> =
    std::sync::Mutex::new(None);

#[cfg(target_os = "none")]
pub fn register_bare_metal_save_backend(backend: BareMetalSaveBackend) {
    *BARE_METAL_BACKEND.lock().expect("bare-metal backend lock") = Some(backend);
}

#[cfg(target_os = "none")]
fn bare_metal_backend() -> Option<BareMetalSaveBackend> {
    *BARE_METAL_BACKEND.lock().expect("bare-metal backend lock")
}

/// Platform-injected string key-value save backend (e.g. `firered-web` `localStorage`),
/// keeping browser DOM / `web-sys` bindings strictly inside the platform shell crate.
#[derive(Clone, Copy)]
pub struct HostStringSaveBackend {
    pub check_available: fn() -> Result<(), String>,
    pub read_raw_checked: fn() -> Result<Option<String>, String>,
    pub write_raw: fn(payload: &str) -> Result<(), String>,
    pub clear_raw: fn() -> Result<(), String>,
}

static HOST_STRING_BACKEND: std::sync::Mutex<Option<HostStringSaveBackend>> =
    std::sync::Mutex::new(None);

pub fn register_host_string_save_backend(backend: HostStringSaveBackend) {
    *HOST_STRING_BACKEND.lock().expect("host save backend lock") = Some(backend);
}

#[cfg(any(target_arch = "wasm32", test))]
fn host_string_backend() -> Option<HostStringSaveBackend> {
    *HOST_STRING_BACKEND.lock().expect("host save backend lock")
}

/// A game normally uses the platform's fixed slot. Each Studio scene owns
/// a fresh in-memory slot for the lifetime of that preview.
#[derive(Default)]
pub(crate) enum SaveSlot {
    #[default]
    Platform,
    Memory(Option<String>),
}

impl SaveSlot {
    pub(crate) fn read(&self) -> Option<Result<String, String>> {
        match self {
            Self::Platform => read_save(),
            Self::Memory(saved) => saved.clone().map(Ok),
        }
    }

    pub(crate) fn read_state(&self) -> Option<Result<firered_data::SaveState, String>> {
        match self {
            Self::Platform => read_save_state(),
            Self::Memory(saved) => saved
                .as_deref()
                .map(firered_data::SaveState::from_json),
        }
    }

    #[inline(never)]
    pub(crate) fn read_state_boxed(&self) -> Option<Result<Box<firered_data::SaveState>, String>> {
        match self {
            Self::Platform => read_save_state_boxed(),
            Self::Memory(saved) => saved
                .as_deref()
                .map(|j| firered_data::SaveState::from_json(j).map(Box::new)),
        }
    }

    pub(crate) fn exists(&self) -> bool {
        match self {
            Self::Platform => has_save(),
            Self::Memory(saved) => saved.is_some(),
        }
    }

    pub(crate) fn read_hall_of_fame(&self) -> Result<String, String> {
        match self {
            Self::Platform => read_hall_of_fame_save(),
            Self::Memory(saved) => saved.clone().ok_or_else(|| "Hall of Fame save is absent".into()),
        }
    }

    pub(crate) fn read_hall_of_fame_state(&self) -> Result<firered_data::SaveState, String> {
        match self {
            Self::Platform => read_hall_of_fame_state(),
            Self::Memory(saved) => {
                let raw = saved.as_deref().ok_or_else(|| String::from("Hall of Fame save is absent"))?;
                firered_data::SaveState::from_json(raw)
            }
        }
    }

    pub(crate) fn write(&mut self, json: &str) -> Result<(), String> {
        match self {
            Self::Platform => write_save(json),
            Self::Memory(saved) => {
                *saved = Some(json.to_owned());
                Ok(())
            }
        }
    }

    pub(crate) fn write_state(&mut self, state: &firered_data::SaveState) -> Result<(), String> {
        match self {
            Self::Platform => write_save_state(state),
            Self::Memory(saved) => {
                *saved = Some(state.to_json());
                Ok(())
            }
        }
    }

    pub(crate) fn write_regular(&mut self, json: &str, overwrite_different_file: bool) -> Result<(), String> {
        match self {
            Self::Platform => write_regular_save(json, overwrite_different_file),
            Self::Memory(saved) => {
                let payload = regular_save_payload(json, saved.clone().map(Ok), overwrite_different_file)?;
                *saved = Some(payload);
                Ok(())
            }
        }
    }

    pub(crate) fn write_regular_state(
        &mut self,
        state: &firered_data::SaveState,
        overwrite_different_file: bool,
    ) -> Result<(), String> {
        match self {
            Self::Platform => write_regular_save_state(state, overwrite_different_file),
            Self::Memory(_) => self.write_regular(&state.to_json(), overwrite_different_file),
        }
    }

    /// `ClearSaveData()` (`src/save.c`): wipes both the regular save sectors and
    /// the Hall of Fame sectors on the active save slot.
    pub(crate) fn clear(&mut self) -> Result<(), String> {
        match self {
            Self::Platform => clear_save(),
            Self::Memory(saved) => {
                *saved = None;
                Ok(())
            }
        }
    }
}

/// Native save file name (working-directory relative, repo root for the CLI).
#[cfg(all(feature = "std", not(target_arch = "wasm32")))]
const SAVE_FILE: &str = "save.json";

// Each native engine worker owns its save location; never change process cwd.
#[cfg(all(feature = "std", not(target_arch = "wasm32")))]
thread_local! {
    static SAVE_PATH: std::cell::RefCell<std::path::PathBuf> =
        std::cell::RefCell::new(std::path::PathBuf::from(SAVE_FILE));
}

#[cfg(all(feature = "std", not(target_arch = "wasm32")))]
pub fn set_save_directory(directory: &std::path::Path) -> Result<(), String> {
    if !directory.is_absolute() { return Err("save directory must be absolute".into()); }
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    SAVE_PATH.with(|path| *path.borrow_mut() = directory.join(SAVE_FILE));
    Ok(())
}

/// Direct `SaveState` read without intermediate JSON string when supported by backend.
pub fn read_save_state() -> Option<Result<firered_data::SaveState, String>> {
    #[cfg(target_os = "none")]
    {
        return bare_metal_backend()
            .and_then(|b| (b.read_state)())
            .map(|r| r.map(|b| *b));
    }
    #[cfg(not(target_os = "none"))]
    {
        read_save().map(|r| r.and_then(|json| firered_data::SaveState::from_json(&json)))
    }
}

#[inline(never)]
pub fn read_save_state_boxed() -> Option<Result<Box<firered_data::SaveState>, String>> {
    #[cfg(target_os = "none")]
    {
        return bare_metal_backend().and_then(|b| (b.read_state)());
    }
    #[cfg(not(target_os = "none"))]
    {
        read_save().map(|r| {
            r.and_then(|json| firered_data::SaveState::from_json(&json).map(Box::new))
        })
    }
}

pub(crate) fn read_hall_of_fame_state() -> Result<firered_data::SaveState, String> {
    #[cfg(target_os = "none")]
    {
        let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
        return (b.read_hall_of_fame_state)().map(|b| *b);
    }
    #[cfg(not(target_os = "none"))]
    {
        let raw = read_hall_of_fame_save()?;
        firered_data::SaveState::from_json(&raw)
    }
}

pub fn write_save_state(state: &firered_data::SaveState) -> Result<(), String> {
    #[cfg(target_os = "none")]
    {
        let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
        return (b.write_state)(state, true, false);
    }
    #[cfg(not(target_os = "none"))]
    {
        write_save(&state.to_json())
    }
}

pub fn write_regular_save_state(
    state: &firered_data::SaveState,
    overwrite_different_file: bool,
) -> Result<(), String> {
    #[cfg(target_os = "none")]
    {
        let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
        return (b.write_state)(state, false, overwrite_different_file);
    }
    #[cfg(not(target_os = "none"))]
    {
        write_regular_save(&state.to_json(), overwrite_different_file)
    }
}

/// `Some(Ok(json))` — a save is present; `None` — no save stored;
/// `Some(Err(e))` — present but unreadable.
pub fn read_save() -> Option<Result<String, String>> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        SAVE_PATH.with(|path| read_save_at(&path.borrow()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let b = host_string_backend()?;
        (b.read_raw_checked)().ok().flatten().map(Ok)
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            return bare_metal_backend()
                .and_then(|b| (b.read_state)())
                .map(|r| r.map(|s| s.to_json()));
        }
        #[cfg(not(target_os = "none"))]
        {
            None
        }
    }
}

/// The PC performs a new SAVE_HALL_OF_FAME read on every visit. In particular,
/// a denied browser read must take the error page rather than use RAM history.
pub(crate) fn read_hall_of_fame_save() -> Result<String, String> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    { read_save().ok_or_else(|| "Hall of Fame save is absent".to_string())? }
    #[cfg(target_arch = "wasm32")]
    {
        let b = host_string_backend().ok_or_else(|| "localStorage unavailable".to_string())?;
        (b.read_raw_checked)()?.ok_or_else(|| "Hall of Fame save is absent".to_string())
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
            return (b.read_hall_of_fame_state)().map(|s| s.to_json());
        }
        #[cfg(not(target_os = "none"))]
        {
            Err("Hall of Fame save is absent".into())
        }
    }
}

pub fn has_save() -> bool {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        SAVE_PATH.with(|path| has_save_at(&path.borrow()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        host_string_backend()
            .and_then(|b| (b.read_raw_checked)().ok().flatten())
            .is_some()
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            return bare_metal_backend().is_some_and(|b| (b.has_save)());
        }
        #[cfg(not(target_os = "none"))]
        {
            false
        }
    }
}

pub fn write_save(json: &str) -> Result<(), String> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        SAVE_PATH.with(|path| write_save_at(&path.borrow(), json))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let b = host_string_backend().ok_or_else(|| "localStorage unavailable".to_string())?;
        (b.write_raw)(json)
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
            let state = firered_data::SaveState::from_json(json)?;
            return (b.write_state)(&state, true, false);
        }
        #[cfg(not(target_os = "none"))]
        {
            let _ = json;
            Err("save backend unavailable".into())
        }
    }
}

/// SAVE_NORMAL does not write the separate Hall of Fame sectors. The host
/// stores both owners in one atomic JSON slot, so retain only the persisted
/// bank fields. SAVE_OVERWRITE_DIFFERENT_FILE explicitly erases that bank.
pub fn write_regular_save(json: &str, overwrite_different_file: bool) -> Result<(), String> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        SAVE_PATH.with(|path| write_regular_save_at(&path.borrow(), json, overwrite_different_file))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let b = host_string_backend().ok_or_else(|| "localStorage unavailable".to_string())?;
        (b.check_available)()?;
        let previous = if overwrite_different_file {
            None
        } else {
            (b.read_raw_checked)()?.map(Ok)
        };
        let payload = regular_save_payload(json, previous, overwrite_different_file)?;
        (b.write_raw)(&payload)
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
            let state = firered_data::SaveState::from_json(json)?;
            return (b.write_state)(&state, false, overwrite_different_file);
        }
        #[cfg(not(target_os = "none"))]
        {
            let _ = (json, overwrite_different_file);
            Err("save backend unavailable".into())
        }
    }
}

/// Path-taking core for private-slot verification; never changes process CWD.
#[cfg(feature = "std")]
pub fn write_regular_save_at(path: &std::path::Path, json: &str, overwrite_different_file: bool) -> Result<(), String> {
    let previous = if overwrite_different_file { None } else { read_save_at(path) };
    let payload = regular_save_payload(json, previous, overwrite_different_file)?;
    write_save_at(path, &payload)
}

fn regular_save_payload(json: &str, previous: Option<Result<String, String>>, erase_bank: bool) -> Result<String, String> {
    let mut incoming: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let object = incoming.as_object_mut().ok_or("save payload is not an object")?;
    let previous = if erase_bank { None } else {
        previous.transpose()?.map(|raw| serde_json::from_str::<serde_json::Value>(&raw)
            .map_err(|e| e.to_string())).transpose()?
    };
    if previous.as_ref().is_some_and(|value| !value.is_object()) {
        return Err("persisted save payload is not an object".into());
    }
    for key in ["hall_of_fame", "hall_of_fame_records"] {
        object.remove(key);
        if let Some(value) = previous.as_ref().and_then(|value| value.get(key)) {
            object.insert(key.into(), value.clone());
        }
    }
    serde_json::to_string(&incoming).map_err(|e| e.to_string())
}

#[cfg(feature = "std")]
pub fn is_binary_gba_sav_path(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("sav") || e.eq_ignore_ascii_case("srm"))
}

/// The same read at an explicit path (M879) — the default slot is
/// `save.json` under the working directory, but the tests use their own
/// throwaway path rather than changing the process cwd.
#[cfg(feature = "std")]
pub fn read_save_at(path: &std::path::Path) -> Option<Result<String, String>> {
    match std::fs::read(path) {
        Ok(bytes) => {
            if is_binary_gba_sav_path(path)
                || (bytes.len() == firered_data::gba_sav::GBA_SAV_SIZE && !bytes.starts_with(b"{"))
            {
                Some(firered_data::SaveState::from_gba_sav_bytes(&bytes).map(|s| s.to_json()))
            } else {
                Some(String::from_utf8(bytes).map_err(|e| e.to_string()))
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => Some(Err(e.to_string())),
    }
}

#[cfg(feature = "std")]
pub fn has_save_at(path: &std::path::Path) -> bool {
    path.is_file()
}

pub fn clear_save() -> Result<(), String> {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    {
        SAVE_PATH.with(|path| clear_save_at(&path.borrow()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let b = host_string_backend().ok_or_else(|| "localStorage unavailable".to_string())?;
        (b.clear_raw)()
    }
    #[cfg(all(not(feature = "std"), not(target_arch = "wasm32")))]
    {
        #[cfg(target_os = "none")]
        {
            let b = bare_metal_backend().ok_or_else(|| String::from("save backend unavailable"))?;
            return (b.clear_save)();
        }
        #[cfg(not(target_os = "none"))]
        {
            Ok(())
        }
    }
}

#[cfg(feature = "std")]
pub fn clear_save_at(path: &std::path::Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// The write at an explicit path (M879), and **atomically**: the bytes land
/// in a sibling `.tmp` file that is then renamed over the slot, so a reader
/// (the title screen's own `LoadGameSave`, which runs on the same filesystem
/// in another test thread) sees either the old save or the new one and never
/// a half-written file.
#[cfg(feature = "std")]
pub fn write_save_at(path: &std::path::Path, json: &str) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    if is_binary_gba_sav_path(path) {
        let state = firered_data::SaveState::from_json(json)?;
        let existing = std::fs::read(path).ok();
        let bytes = state.write_gba_sav_slot(existing.as_deref());
        std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    } else {
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_string_save_backend_registration_supports_read_write_and_clear() {
        static MOCK_SLOT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
        fn check_ok() -> Result<(), String> {
            Ok(())
        }
        fn read_mock() -> Result<Option<String>, String> {
            Ok(MOCK_SLOT.lock().unwrap().clone())
        }
        fn write_mock(payload: &str) -> Result<(), String> {
            *MOCK_SLOT.lock().unwrap() = Some(payload.to_owned());
            Ok(())
        }
        fn clear_mock() -> Result<(), String> {
            *MOCK_SLOT.lock().unwrap() = None;
            Ok(())
        }
        register_host_string_save_backend(HostStringSaveBackend {
            check_available: check_ok,
            read_raw_checked: read_mock,
            write_raw: write_mock,
            clear_raw: clear_mock,
        });
        let b = host_string_backend().expect("registered host backend");
        (b.clear_raw)().unwrap();
        assert_eq!((b.read_raw_checked)().unwrap(), None);
        (b.write_raw)(r#"{"money":500}"#).unwrap();
        assert_eq!(
            (b.read_raw_checked)().unwrap().as_deref(),
            Some(r#"{"money":500}"#)
        );
        (b.clear_raw)().unwrap();
        assert_eq!((b.read_raw_checked)().unwrap(), None);
    }

    #[test]
    fn regular_preview_saves_preserve_the_local_hall_of_fame_until_overwrite() {
        let mut slot = SaveSlot::Memory(None);
        assert!(slot.read_hall_of_fame().is_err());
        let bank = r#"{"money":1,"hall_of_fame":[1],"hall_of_fame_records":[2]}"#;
        slot.write(bank).unwrap();
        slot.write_regular(r#"{"money":2,"hall_of_fame":[9]}"#, false).unwrap();
        let saved = slot.read().unwrap().unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&saved).unwrap(),
            serde_json::json!({"money":2, "hall_of_fame":[1], "hall_of_fame_records":[2]}));
        assert!(slot.write_regular("invalid", false).is_err());
        assert_eq!(slot.read_hall_of_fame().unwrap(), saved);
        slot.write_regular(bank, true).unwrap();
        assert_eq!(slot.read().unwrap().unwrap(), r#"{"money":1}"#);
    }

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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn regular_save_respects_configured_slot_and_preserves_its_hof() {
        if let Some(directory) = std::env::var_os("FIRERED_PRIVATE_REGULAR_SLOT") {
            let directory = std::path::PathBuf::from(directory);
            set_save_directory(&directory).unwrap();
            write_save(r#"{"party":["PICHU"],"hall_of_fame":[6,7,8]}"#).unwrap();
            write_regular_save(r#"{"party":["RAICHU"],"hall_of_fame":[0]}"#, false).unwrap();
            let saved: serde_json::Value = serde_json::from_str(&read_save().unwrap().unwrap()).unwrap();
            assert_eq!(saved["party"], serde_json::json!(["RAICHU"]));
            assert_eq!(saved["hall_of_fame"], serde_json::json!([6,7,8]));
            return;
        }
        // Isolate BOTH the selected slot and the default CWD slot: a broken
        // implementation must never write a user's save while proving red.
        let directory = std::env::temp_dir().join(format!("firered-regular-slot-{}", std::process::id()));
        let cwd = directory.join("default");
        std::fs::create_dir_all(&cwd).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "storage::tests::regular_save_respects_configured_slot_and_preserves_its_hof", "--nocapture"])
            .env("FIRERED_PRIVATE_REGULAR_SLOT", directory.join("selected"))
            .current_dir(cwd).status().unwrap();
        std::fs::remove_dir_all(directory).unwrap();
        assert!(status.success());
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

#[cfg(test)]
#[path = "hall_of_fame_pc_storage_tests.rs"]
mod hall_of_fame_pc_storage_tests;
