//! End-to-end C ABI integration suite for `firered-mobile` (`fr_create`, `fr_frame`,
//! `fr_pointer`, `fr_destroy`): validates FFI safety guards, `240×160` RGBA8888 frame
//! rendering, Kanto `SAVE -> CONTINUE` disk persistence across independent engine
//! lifecycles, Title `Up+Select+B` Clear Save soft-reset to Copyright boot screen,
//! and `click-navigation` feature gating.

use dotzuki_renderer::input::GbButton;
use firered_mobile::{fr_create, fr_destroy, fr_frame, fr_pointer, Engine, FRAME_BYTES};
use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn temp_save_dir(tag: &str) -> PathBuf {
    let n = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("firered-mobile-cabi-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create isolated mobile save directory");
    dir
}

fn c_dir(path: &Path) -> CString {
    CString::new(path.to_str().expect("utf-8 path")).expect("no interior NUL")
}

fn seed_pallet_save(dir: &Path) {
    let save = serde_json::json!({
        "map":"PalletTown", "x":6, "y":8, "facing":0,
        "player_name":"RED", "rival_name":"BLUE", "trainer_id":424242,
        "flags":["FLAG_SYS_POKEMON_GET", "FLAG_SYS_POKEDEX_GET", "FLAG_OPENED_START_MENU", "FLAG_SYS_SAW_HELP_SYSTEM_INTRO"],
        "bag":{"slots":[["POTION",5]]},
        "party":[{
            "species":"PIDGEY", "level":6, "hp":20, "max_hp":20,
            "attack":11, "defense":11, "speed":12, "sp_atk":8, "sp_def":9,
            "type_ids":[0,2], "moves":[["TACKLE",35],["SAND_ATTACK",15]], "exp":179
        }]
    });
    std::fs::write(dir.join("save.json"), save.to_string()).unwrap();
}

unsafe fn enter_saved_overworld(engine: *mut Engine, buf: &mut [u8]) {
    step_frames(engine, 0, 320, buf);
    tap_button(engine, GbButton::Start, 4, 170, buf);
    tap_button(engine, GbButton::A, 4, 180, buf);
}

unsafe fn step_frames(engine: *mut Engine, mask: u8, count: usize, buf: &mut [u8]) {
    for _ in 0..count {
        assert_eq!(fr_frame(engine, mask, buf.as_mut_ptr(), buf.len()), 0);
    }
}

unsafe fn tap_button(engine: *mut Engine, btn: GbButton, hold: usize, gap: usize, buf: &mut [u8]) {
    let mask = btn.bit_mask() as u8;
    step_frames(engine, mask, hold.max(1), buf);
    step_frames(engine, 0, gap.max(1), buf);
}

fn is_non_uniform_rgba(buf: &[u8]) -> bool {
    buf.len() == FRAME_BYTES
        && buf.chunks_exact(4).all(|px| px[3] == 255)
        && buf.chunks_exact(4).any(|px| px != &buf[..4])
}

#[test]
fn ffi_null_and_invalid_argument_guards_never_panic() {
    let dir = temp_save_dir("guards");
    let cpath = c_dir(&dir);
    let rel = CString::new("relative/save/dir").unwrap();
    let mut buf = vec![0u8; FRAME_BYTES];

    unsafe {
        assert!(fr_create(std::ptr::null(), 0).is_null());
        assert!(fr_create(rel.as_ptr(), 0).is_null());
        assert!(fr_create(cpath.as_ptr(), 1).is_null());
        assert_eq!(fr_frame(std::ptr::null_mut(), 0, buf.as_mut_ptr(), FRAME_BYTES), -1);
        assert_eq!(fr_pointer(std::ptr::null_mut(), 0, 1, 10.0, 10.0), -1);
        fr_destroy(std::ptr::null_mut());

        let engine = fr_create(cpath.as_ptr(), 0);
        assert!(!engine.is_null());
        assert_eq!(fr_frame(engine, 0, std::ptr::null_mut(), FRAME_BYTES), -1);
        assert_eq!(fr_frame(engine, 0, buf.as_mut_ptr(), FRAME_BYTES - 1), -1);
        assert_eq!(fr_pointer(engine, 4, 1, 10.0, 10.0), -1);
        assert_eq!(fr_pointer(engine, 0, 1, f32::NAN, 10.0), -1);
        assert_eq!(fr_pointer(engine, 0, 1, 10.0, f32::INFINITY), -1);
        assert_eq!(fr_pointer(engine, 3, 1, f32::NAN, f32::NAN), 0);
        fr_destroy(engine);
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn kanto_c_abi_soft_reset_and_overworld_save_continue_persistence() {
    const COPYRIGHT: &[u8] = include_bytes!("../../../assets/boot/copyright.bin");
    let dir = temp_save_dir("kanto-save-continue");
    let slot = dir.join("save.json");

    // Seed a valid PalletTown save with Pokémon + Pokédex so Start Menu order is deterministic:
    // POKéDEX(0), POKéMON(1), BAG(2), RED(3), SAVE(4), OPTION(5), EXIT(6)
    let seed = serde_json::json!({
        "map": "PalletTown",
        "x": 6,
        "y": 8,
        "facing": 0,
        "player_name": "RED",
        "rival_name": "BLUE",
        "trainer_id": 424242,
        "money": 54321,
        "text_speed": 2,
        "start_menu_opened": true,
        "flags": ["FLAG_SYS_POKEMON_GET", "FLAG_SYS_POKEDEX_GET", "FLAG_OPENED_START_MENU", "FLAG_SYS_SAW_HELP_SYSTEM_INTRO"],
        "bag": { "slots": [["POTION", 5]] },
        "party": [{
            "species": "CHARIZARD",
            "level": 50,
            "hp": 153,
            "max_hp": 153,
            "attack": 104,
            "defense": 98,
            "speed": 120,
            "sp_atk": 129,
            "sp_def": 105,
            "type_ids": [10, 2],
            "moves": [["FLAMETHROWER", 15], ["SLASH", 20]],
            "exp": 125000
        }]
    });
    std::fs::write(&slot, seed.to_string()).unwrap();

    let cpath = c_dir(&dir);
    let mut buf = vec![0u8; FRAME_BYTES];

    unsafe {
        let engine = fr_create(cpath.as_ptr(), 0);
        assert!(!engine.is_null(), "fr_create Kanto engine must succeed");

        // 1. Advance to non-blank Title Screen (`TITLESCREENSCENE_RUN`):
        step_frames(engine, 0, 320, &mut buf);
        assert!(is_non_uniform_rgba(&buf), "Title screen must render non-uniform RGBA8888 pixels");
        let title_snapshot = buf.clone();

        // 2. Enter Main Menu (`START`, wait for CryScene + MainMenu fade-in) -> `CONTINUE` (`A`, wait for overworld fade-in):
        tap_button(engine, GbButton::Start, 4, 170, &mut buf);
        let main_menu_snapshot = buf.clone();
        assert_ne!(main_menu_snapshot, title_snapshot, "START on Title Screen must reach Main Menu");
        tap_button(engine, GbButton::A, 4, 180, &mut buf);
        let overworld_before_walk = buf.clone();
        assert_ne!(overworld_before_walk, main_menu_snapshot, "A on CONTINUE must enter Overworld");

        // 3. Walk DOWN in PalletTown `(6, 8) -> (6, 9+)`!
        tap_button(engine, GbButton::Down, 24, 40, &mut buf);
        assert_ne!(buf, overworld_before_walk, "Walking down must scroll the overworld camera");

        // 4. Open Start Menu (`START`), move 4 rows down to `SAVE`, confirm `YES` + overwrite `YES`:
        tap_button(engine, GbButton::Start, 4, 30, &mut buf);
        for _ in 0..4 {
            tap_button(engine, GbButton::Down, 3, 15, &mut buf);
        }
        if cfg!(feature = "click-navigation") {
            // Touch-UI save_card initializes focus=0 (Cancel) on both Ask & Overwrite cards;
            // Right toggles focus=1 (Save / Overwrite).
            tap_button(engine, GbButton::A, 4, 30, &mut buf);
            tap_button(engine, GbButton::Right, 3, 15, &mut buf);
            tap_button(engine, GbButton::A, 4, 30, &mut buf);
            tap_button(engine, GbButton::Right, 3, 15, &mut buf);
            tap_button(engine, GbButton::A, 4, 90, &mut buf);
        } else {
            for _ in 0..12 {
                tap_button(engine, GbButton::A, 4, 90, &mut buf);
                if let Ok(raw) = std::fs::read_to_string(&slot) {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                        if v["y"].as_i64().unwrap_or(0) > 8 {
                            break;
                        }
                    }
                }
            }
        }
        step_frames(engine, 0, 60, &mut buf);
        fr_destroy(engine);
    }

    // Verify `save.json` persisted the new walked coordinate `(6, 9)` (or `y > 8`)!
    let persisted: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&slot).unwrap()).unwrap();
    assert_eq!(persisted["map"], "PalletTown");
    assert_eq!(persisted["x"], 6);
    assert!(
        persisted["y"].as_i64().unwrap_or(0) > 8,
        "Expected saved y > 8 after walking down and saving: {persisted}"
    );

    // 5. Cold-boot a second `fr_create` engine on the same directory, verify CONTINUE loads,
    //    then cold-boot a third engine and exercise Title `Up+Select+B` Clear Save -> Soft Reset!
    unsafe {
        let engine2 = fr_create(cpath.as_ptr(), 0);
        assert!(!engine2.is_null());
        step_frames(engine2, 0, 320, &mut buf);
        let title_snapshot = buf.clone();
        tap_button(engine2, GbButton::Start, 4, 170, &mut buf);
        tap_button(engine2, GbButton::A, 4, 180, &mut buf);
        assert!(is_non_uniform_rgba(&buf));
        assert_ne!(buf, title_snapshot);
        fr_destroy(engine2);

        let engine3 = fr_create(cpath.as_ptr(), 0);
        assert!(!engine3.is_null());
        step_frames(engine3, 0, 320, &mut buf);
        let title_after_boot = buf.clone();

        // Hold `Up | Select | B` on Title Screen to enter Clear Save Data screen:
        let clear_save_chord = (GbButton::Up.bit_mask()
            | GbButton::Select.bit_mask()
            | GbButton::B.bit_mask()) as u8;
        step_frames(engine3, clear_save_chord, 2, &mut buf);
        step_frames(engine3, 0, 24, &mut buf);
        assert_ne!(buf, title_after_boot, "Up+Select+B must open ClearSaveScreen");

        // Move cursor from default NO (`1`) -> YES (`0`) and press A -> wipes save & triggers DoSoftReset()!
        tap_button(engine3, GbButton::Up, 2, 6, &mut buf);
        assert_eq!(fr_frame(engine3, GbButton::A.bit_mask() as u8, buf.as_mut_ptr(), FRAME_BYTES), 0);
        let mut saw_copyright = buf == COPYRIGHT;
        for _ in 0..60 {
            assert_eq!(fr_frame(engine3, 0, buf.as_mut_ptr(), FRAME_BYTES), 0);
            if buf == COPYRIGHT {
                saw_copyright = true;
                break;
            }
        }
        assert!(saw_copyright, "ClearSaveScreen YES must trigger DoSoftReset back to Copyright screen");
        assert!(!slot.exists(), "ClearSaveScreen YES must erase persisted save.json");
        fr_destroy(engine3);
    }

    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(not(feature = "click-navigation"))]
#[test]
fn pointer_is_strict_noop_when_click_navigation_is_disabled_by_default() {
    let dir_a = temp_save_dir("click-off-baseline");
    let dir_b = temp_save_dir("click-off-tapped");
    let cpath_a = c_dir(&dir_a);
    let cpath_b = c_dir(&dir_b);
    let mut expected = vec![0u8; FRAME_BYTES];
    let mut actual = vec![0u8; FRAME_BYTES];

    seed_pallet_save(&dir_a);
    seed_pallet_save(&dir_b);
    unsafe {
        // Baseline run: the same saved FireRed session and 52 idle overworld frames.
        let base = fr_create(cpath_a.as_ptr(), 0);
        assert!(!base.is_null());
        enter_saved_overworld(base, &mut expected);
        step_frames(base, 0, 52, &mut expected);
        fr_destroy(base);

        // Tapped run: 20 idle frames, pointer tap 2 tiles below player `(120, 112)`, 32 idle frames.
        let tapped = fr_create(cpath_b.as_ptr(), 0);
        assert!(!tapped.is_null());
        enter_saved_overworld(tapped, &mut actual);
        step_frames(tapped, 0, 20, &mut actual);
        assert_eq!(fr_pointer(tapped, 0, 1, 120.0, 112.0), 0);
        step_frames(tapped, 0, 2, &mut actual);
        assert_eq!(fr_pointer(tapped, 2, 1, 120.0, 112.0), 0);
        step_frames(tapped, 0, 30, &mut actual);
        fr_destroy(tapped);

        assert_eq!(actual, expected, "Default build without click-navigation must ignore pointer tap-to-walk");
    }
    let _ = std::fs::remove_dir_all(dir_a);
    let _ = std::fs::remove_dir_all(dir_b);
}

#[cfg(feature = "click-navigation")]
#[test]
fn pointer_tap_walks_overworld_when_click_navigation_feature_is_enabled() {
    let dir_a = temp_save_dir("click-on-baseline");
    let dir_b = temp_save_dir("click-on-tapped");
    let cpath_a = c_dir(&dir_a);
    let cpath_b = c_dir(&dir_b);
    let mut idle_67 = vec![0u8; FRAME_BYTES];
    let mut tapped_67 = vec![0u8; FRAME_BYTES];

    seed_pallet_save(&dir_a);
    seed_pallet_save(&dir_b);
    unsafe {
        let base = fr_create(cpath_a.as_ptr(), 0);
        assert!(!base.is_null());
        enter_saved_overworld(base, &mut idle_67);
        step_frames(base, 0, 67, &mut idle_67);
        fr_destroy(base);

        let engine = fr_create(cpath_b.as_ptr(), 0);
        assert!(!engine.is_null());
        enter_saved_overworld(engine, &mut tapped_67);
        step_frames(engine, 0, 20, &mut tapped_67);

        // Tap 2 tiles below player center `(120, 112)` -> click-navigation walks down!
        assert_eq!(fr_pointer(engine, 0, 1, 120.0, 112.0), 0);
        step_frames(engine, 0, 2, &mut tapped_67);
        assert_eq!(fr_pointer(engine, 2, 1, 120.0, 112.0), 0);
        step_frames(engine, 0, 45, &mut tapped_67);
        fr_destroy(engine);

        assert_ne!(tapped_67, idle_67, "Enabling click-navigation must walk toward tapped framebuffer tile");
    }
    let _ = std::fs::remove_dir_all(dir_a);
    let _ = std::fs::remove_dir_all(dir_b);
}
