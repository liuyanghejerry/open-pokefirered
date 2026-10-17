//! C ABI shared by JNI, HarmonyOS N-API and UIKit shells. All game work stays on
//! one worker with a generous stack; platform callbacks never open Winit.
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use dotzuki_renderer::input::InputState;
use firered_app::{boot::BootScreens, game::FireRedGame, johto::JohtoDemo, title::TitleScreen};
use std::{
    ffi::{c_char, CStr},
    path::PathBuf,
    sync::mpsc,
    thread,
};

pub const FRAME_BYTES: usize = 240 * 160 * 4;
enum Game {
    Title(Box<TitleScreen>),
    Boot(Box<BootScreens>),
    Johto(Box<JohtoDemo>),
}
impl Game {
    fn update(&mut self, input: &InputState) {
        match self {
            Self::Title(t) => {
                t.update(input);
                if let Some(g) = t.take_boot_restart() {
                    *self = Self::Boot(Box::new(BootScreens::after_title(g)));
                }
            }
            Self::Boot(b) => {
                if let Some(g) = b.update(input) {
                    *self = Self::Title(Box::new(TitleScreen::new(g)));
                }
            }
            Self::Johto(j) => j.update(input),
        }
    }
    fn draw(&mut self, fb: &mut FrameBuffer) {
        match self {
            Self::Title(t) => t.draw(fb),
            Self::Boot(b) => b.draw(fb),
            Self::Johto(j) => j.draw(fb),
        }
    }
}
struct Request {
    mask: u8,
    reply: mpsc::SyncSender<Vec<u8>>,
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
                        Game::Title(Box::new(TitleScreen::new(FireRedGame::new("PalletTown")?)))
                    };
                    let mut fb =
                        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 255));
                    let mut input = InputState::new();
                    ready_tx.send(()).map_err(|e| e.to_string())?;
                    while let Ok(req) = receiver.recv() {
                        input.set_from_bitmask(u16::from(req.mask));
                        game.update(&input);
                        input.begin_frame();
                        game.draw(&mut fb);
                        if req.reply.send(fb.data.clone()).is_err() {
                            break;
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
            .send(Request { mask, reply })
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
    fn ffi_frames_input_and_shutdown() {
        let path = std::env::temp_dir().join(format!("firered-mobile-{}", std::process::id()));
        let dir = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
        unsafe {
            assert!(fr_create(dir.as_ptr(), 2).is_null());
            let engine = fr_create(dir.as_ptr(), 1);
            assert!(!engine.is_null());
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
