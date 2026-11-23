//! C ABI shared by JNI, HarmonyOS N-API and UIKit shells. All game work stays on
//! one worker with a generous stack; platform callbacks never open Winit.
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use dotzuki_renderer::input::InputState;
use firered_app::{boot::Root, johto::JohtoDemo};
use std::{
    ffi::{c_char, CStr},
    path::PathBuf,
    sync::mpsc,
    thread,
};

pub const FRAME_BYTES: usize = 240 * 160 * 4;
enum Game {
    Kanto(Root),
    Johto(Box<JohtoDemo>),
}
impl Game {
    fn enable_ui(&mut self) {
        if !cfg!(feature="click-navigation") { return; }
        match self {
            Self::Kanto(Root::Title(t)) => t.enable_touch_ui(true),
            Self::Johto(t) => t.game.enable_touch_ui(true),
            Self::Kanto(Root::Boot(_)) => {}
        }
    }
    fn pointer(&mut self, phase: u32, id: u64, x: f32, y: f32) {
        if !cfg!(feature="click-navigation") { return; }
        match self {
            Self::Kanto(root) => root.pointer(phase, id, x, y),
            Self::Johto(t) => match phase {
                0 => t.game.pointer_down(id, x, y),
                1 => t.game.pointer_move(id, x, y),
                2 => {
                    t.game.pointer_up(id, x, y);
                }
                _ => t.game.pointer_cancel(),
            },
        }
    }
    fn update(&mut self, input: &InputState) {
        match self {
            Self::Kanto(root) => root.tick(input),
            Self::Johto(j) => j.update(input),
        }
    }
    fn draw(&mut self, fb: &mut FrameBuffer) {
        match self {
            Self::Kanto(root) => root.draw_frame(fb),
            Self::Johto(j) => j.draw(fb),
        }
    }
}
enum Request {
    Frame {
        mask: u8,
        reply: mpsc::SyncSender<Vec<u8>>,
    },
    Pointer {
        phase: u32,
        id: u64,
        x: f32,
        y: f32,
        reply: mpsc::SyncSender<i32>,
    },
}
pub struct Engine {
    sender: Option<mpsc::SyncSender<Request>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
fn create(path: PathBuf, mode: u32) -> Option<Engine> {
    if mode > 1 || !path.is_absolute() {
        return None;
    }
    let (sender, receiver) = mpsc::sync_channel::<Request>(1);
    let (ready_tx, ready_rx) = mpsc::sync_channel(1);
    let worker = thread::Builder::new()
        .name("firered-engine".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || {
            let run =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
                    firered_app::storage::set_save_directory(&path)?;
                    let mut game = if mode == 1 {
                        Game::Johto(Box::new(JohtoDemo::new()?))
                    } else {
                        Game::Kanto(Root::for_map("PalletTown", true)?)
                    };
                    game.enable_ui();
                    let mut fb =
                        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 255));
                    let mut input = InputState::new();
                    ready_tx.send(()).map_err(|e| e.to_string())?;
                    while let Ok(req) = receiver.recv() {
                        match req {
                            Request::Frame { mask, reply } => {
                                input.set_from_bitmask(u16::from(mask));
                                game.update(&input);
                                input.begin_frame();
                                game.draw(&mut fb);
                                if reply.send(fb.data.clone()).is_err() {
                                    break;
                                }
                            }
                            Request::Pointer {
                                phase,
                                id,
                                x,
                                y,
                                reply,
                            } => {
                                game.pointer(phase, id, x, y);
                                if reply.send(0).is_err() {
                                    break;
                                }
                            }
                        }
                    }
                    Ok(())
                }));
            match run {
                Ok(Err(error)) => eprintln!("FireRed mobile engine: {error}"),
                Err(_) => eprintln!("FireRed mobile engine stopped after a panic"),
                Ok(Ok(())) => {}
            }
        })
        .ok()?;
    if ready_rx.recv().is_err() {
        let _ = worker.join();
        return None;
    }
    Some(Engine {
        sender: Some(sender),
        worker: Some(worker),
    })
}

/// # Safety
/// `directory` must be a valid NUL-terminated UTF-8 string, valid for this call.
#[no_mangle]
pub unsafe extern "C" fn fr_create(directory: *const c_char, mode: u32) -> *mut Engine {
    std::panic::catch_unwind(|| {
        if directory.is_null() {
            return std::ptr::null_mut();
        }
        let Ok(path) = CStr::from_ptr(directory).to_str() else {
            return std::ptr::null_mut();
        };
        create(PathBuf::from(path), mode)
            .map(|e| Box::into_raw(Box::new(e)))
            .unwrap_or(std::ptr::null_mut())
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Returns 0 on success; -1 for invalid arguments; -2 if the worker failed.
/// # Safety
/// `engine` must be a live handle; `pixels` must be writable for `length` bytes.
/// Serialize calls per handle, and never use a handle after `fr_destroy`.
#[no_mangle]
pub unsafe extern "C" fn fr_frame(
    engine: *mut Engine,
    mask: u8,
    pixels: *mut u8,
    length: usize,
) -> i32 {
    if engine.is_null() || pixels.is_null() || length != FRAME_BYTES {
        return -1;
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (reply, rx) = mpsc::sync_channel(1);
        if (*engine)
            .sender
            .as_ref()
            .unwrap()
            .send(Request::Frame { mask, reply })
            .is_err()
        {
            return -2;
        }
        let Ok(frame) = rx.recv() else { return -2 };
        std::ptr::copy_nonoverlapping(frame.as_ptr(), pixels, FRAME_BYTES);
        0
    }))
    .unwrap_or(-2)
}

/// # Safety
/// Pass a live handle exactly once, with no concurrent calls; NULL is allowed.
#[no_mangle]
pub unsafe extern "C" fn fr_destroy(engine: *mut Engine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kanto_continue_through_hall_of_fame_and_credits_returns_to_title() {
        use firered_app::storage;
        const COPYRIGHT: &[u8] = include_bytes!("../../../assets/boot/copyright.bin");

        let dir = std::env::temp_dir().join(format!("firered-mobile-ending-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let slot = dir.join("save.json");
        let save = serde_json::json!({
            "map":"PokemonLeague_HallOfFame", "x":5, "y":12, "facing":1, "bag":{"slots":[]},
            "party":[{"species":"PIDGEY", "level":6, "hp":20, "max_hp":20, "attack":11,
                "defense":11, "speed":12, "sp_atk":8, "sp_def":9, "type_ids":[0,2],
                "moves":[["TACKLE",35],["SAND_ATTACK",15]], "exp":179}]
        });
        storage::write_save_at(&slot, &save.to_string()).unwrap();

        let mut engine = create(dir.clone(), 0).unwrap();
        let mut pixels = vec![0; FRAME_BYTES];
        let mut frame = |mask: u8, pixels: &mut [u8]| {
            assert_eq!(unsafe { fr_frame(&mut engine, mask, pixels.as_mut_ptr(), pixels.len()) }, 0);
        };
        for _ in 0..300 { frame(0, &mut pixels); }
        let title = pixels.clone();
        assert!(title.chunks_exact(4).any(|p| p != &title[..4]));

        // A selects CONTINUE, advances Oak's dialogue and dismisses THE END.
        for tick in 0..30_000 {
            frame(u8::from(tick % 18 == 0), &mut pixels);
            if pixels == COPYRIGHT { break; }
        }
        assert!(pixels == COPYRIGHT, "credits must return to the copyright screen");
        let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&slot).unwrap()).unwrap();
        assert_eq!(saved["party"][0]["champion_ribbon"], true);
        assert!(saved["hall_of_fame_records"][0].is_object());
        for _ in 0..2000 {
            frame(0, &mut pixels);
            if pixels == title { break; }
        }
        assert!(pixels == title, "the boot chain must show the title screen again");
        drop(engine);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ffi_frames_input_and_shutdown() {
        let path = std::env::temp_dir().join(format!("firered-mobile-{}", std::process::id()));
        let dir = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
        unsafe {
            assert!(fr_create(dir.as_ptr(), 2).is_null());
            let engine = fr_create(dir.as_ptr(), 1);
            assert!(!engine.is_null());
            assert_eq!(fr_pointer(std::ptr::null_mut(), 0, 1, 120.0, 80.0), -1);
            assert_eq!(fr_pointer(engine, 4, 1, 120.0, 80.0), -1);
            assert_eq!(fr_pointer(engine, 0, 1, f32::NAN, 80.0), -1);
            assert_eq!(fr_pointer(engine, 0, 1, 120.0, 80.0), 0);
            assert_eq!(fr_pointer(engine, 1, 1, 120.0, 80.0), 0);
            assert_eq!(fr_pointer(engine, 3, 1, 0.0, 0.0), 0);
            assert_eq!(fr_pointer(engine, 2, 1, 120.0, 80.0), 0);
            let mut pixels = vec![0; FRAME_BYTES];
            assert_eq!(fr_frame(engine, 0, pixels.as_mut_ptr(), 1), -1);
            assert_eq!(fr_frame(engine, 0, pixels.as_mut_ptr(), FRAME_BYTES), 0);
            assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
            let first = pixels.clone();
            // Start opens the trial menu, exercising the native input path.
            assert_eq!(fr_frame(engine, 8, pixels.as_mut_ptr(), FRAME_BYTES), 0);
            for _ in 0..30 {
                assert_eq!(fr_frame(engine, 0, pixels.as_mut_ptr(), FRAME_BYTES), 0);
            }
            assert_ne!(first, pixels);
            fr_destroy(engine);
        }
        assert!(!path.join("save.json").exists());
        std::fs::remove_dir_all(path).unwrap();
    }
}

/// Deliver a pointer in the fixed 240×160 framebuffer: 0 down, 1 move, 2 up,
/// 3 cancel/focus loss. Down/up do not advance the game clock. IDs distinguish
/// fingers; multi-touch and stale dialog gestures are rejected by the game.
/// # Safety
/// `engine` must be live. Serialize calls with `fr_frame` and `fr_destroy`.
#[no_mangle]
pub unsafe extern "C" fn fr_pointer(
    engine: *mut Engine,
    phase: u32,
    id: u64,
    x: f32,
    y: f32,
) -> i32 {
    if engine.is_null() || phase > 3 || (phase != 3 && (!x.is_finite() || !y.is_finite())) {
        return -1;
    }
    if !cfg!(feature="click-navigation") { return 0; }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (reply, rx) = mpsc::sync_channel(1);
        if (*engine)
            .sender
            .as_ref()
            .unwrap()
            .send(Request::Pointer {
                phase,
                id,
                x,
                y,
                reply,
            })
            .is_err()
        {
            return -2;
        }
        rx.recv().unwrap_or(-2)
    }))
    .unwrap_or(-2)
}
