//! Pokémon FireRed — web (wasm32) build.
//!
//! Thin shell over `dotzuki_web::game_shell` (the generic pixels+winit loop:
//! browser-canvas replacement, GB-frame pacing, key mapping, native fallback
//! window), mirroring open-pokered's `pokered-web`. The game itself is the
//! shared `firered_app` flow — [`TitleScreen`] (NEW GAME / CONTINUE, with
//! saves in localStorage via `firered_app::storage`) handing off to
//! [`FireRedGame`] — so web and native play identically.
//!
//! Build with `build-web.sh` (cargo → wasm-bindgen → static page in `web/`).

use std::cell::RefCell;
use std::rc::Rc;

use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use dotzuki_web::{run_game, GameLoop, GameShellConfig};
use firered_app::game::FireRedGame;
use firered_app::title::TitleScreen;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};

struct JohtoTrial {
    demo: firered_app::johto::JohtoDemo,
    #[cfg(target_arch = "wasm32")]
    last_checkpoint: Option<String>,
}

#[cfg(target_arch = "wasm32")]
const JOHTO_REVIEW_KEY: &str = "firered.johto.review.v1";

impl JohtoTrial {
    fn update(&mut self, input: &InputState) {
        self.demo.update(input);
        #[cfg(target_arch = "wasm32")]
        if let Some(checkpoint) = self.demo.review_checkpoint() {
            if self.last_checkpoint.as_ref() != Some(&checkpoint) {
                if let Some(storage) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    if storage.set_item(JOHTO_REVIEW_KEY, &checkpoint).is_ok() {
                        self.last_checkpoint = Some(checkpoint);
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Window scale for the initial canvas size (GBA resolution × 3, like the
/// native default).
const SCALE: u32 = 3;

/// Newtype so this crate (not the orphan rule) implements dotzuki-web's
/// [`GameLoop`] for the shared title+overworld flow.
///
/// The web build has no boot chain of its own (it starts on the title screen),
/// but the ROM's `TITLESCREENSCENE_RESTART` — the screen's 2700-frame timer —
/// hands the callback back to `CB2_InitCopyrightScreenAfterTitleScreen`
/// (`SetUpCopyrightScreen`), so from there on the boot chain runs here too.
enum WebGame {
    Title(TitleScreen),
    Boot(firered_app::boot::BootScreens),
    Johto(Box<JohtoTrial>),
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static POINTER_EVENTS: RefCell<Vec<(u32,u32,f32,f32)>> = const { RefCell::new(Vec::new()) };
    static TOUCH_UI_MODEL: RefCell<String> = RefCell::new("null".into());
    static TOUCH_UI_ACTION: RefCell<Option<(u32, String)>> = const { RefCell::new(None) };
    static POINTER_REQUEST: RefCell<Option<Option<(f32, f32)>>> = const { RefCell::new(None) };
}

/// Pull a bounded PCM block; the browser owns its audio clock and gesture policy.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn audio_samples(frames: u32) -> Vec<f32> {
    firered_app::audio::browser_samples(frames as usize)
}

/// Queue a framebuffer-space click for the next game tick.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn click_to_move(x: f32, y: f32) {
    POINTER_REQUEST.with(|p| *p.borrow_mut() = Some(Some((x, y))));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn cancel_navigation() {
    POINTER_REQUEST.with(|p| *p.borrow_mut() = Some(None));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn touch_ui_state() -> String {
    TOUCH_UI_MODEL.with(|s| s.borrow().clone())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn touch_ui_action(revision: u32, action: String) {
    TOUCH_UI_ACTION.with(|s| *s.borrow_mut() = Some((revision, action)));
}

/// Pointer events in the fixed 240×160 game frame. No host UI layout is used.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn pointer_event(phase: u32, id: u32, x: f32, y: f32) {
    if phase <= 3 {
        POINTER_EVENTS.with(|q| q.borrow_mut().push((phase, id, x, y)));
    }
}

impl GameLoop for WebGame {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        #[cfg(target_arch = "wasm32")]
        for (phase, id, x, y) in POINTER_EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            match self {
                WebGame::Title(t) => match phase {
                    0 => t.pointer_down(id as u64, x, y),
                    1 => t.pointer_move(id as u64, x, y),
                    2 => {
                        t.pointer_up(id as u64, x, y);
                    }
                    _ => t.pointer_cancel(),
                },
                WebGame::Johto(t) => match phase {
                    0 => t.demo.game.pointer_down(id as u64, x, y),
                    1 => t.demo.game.pointer_move(id as u64, x, y),
                    2 => {
                        t.demo.game.pointer_up(id as u64, x, y);
                    }
                    _ => t.demo.game.pointer_cancel(),
                },
                WebGame::Boot(_) => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some((revision, action)) = TOUCH_UI_ACTION.with(|s| s.borrow_mut().take()) {
            match self {
                WebGame::Title(t) => {
                    t.touch_ui_action(revision, &action);
                }
                WebGame::Johto(t) => {
                    t.demo.game.touch_ui_action(revision, &action);
                }
                WebGame::Boot(_) => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(request) = POINTER_REQUEST.with(|p| p.borrow_mut().take()) {
            match self {
                WebGame::Johto(trial) => match request {
                    Some((x, y)) => {
                        trial.demo.click_to_move(x, y);
                    }
                    None => trial.demo.cancel_navigation(),
                },
                WebGame::Title(t) => match request {
                    Some((x, y)) => {
                        t.click_to_move(x, y);
                    }
                    None => t.cancel_navigation(),
                },
                WebGame::Boot(_) => {}
            }
        }
        match self {
            WebGame::Johto(demo) => demo.update(input),
            WebGame::Title(t) => {
                t.update(input);
                if let Some(game) = t.take_boot_restart() {
                    *self = WebGame::Boot(firered_app::boot::BootScreens::after_title(game));
                }
            }
            WebGame::Boot(b) => {
                if let Some(game) = b.update(input) {
                    *self = WebGame::Title(TitleScreen::new(game));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let model = match self {
                WebGame::Title(t) => t.touch_ui_snapshot(),
                WebGame::Johto(t) => t.demo.game.touch_ui_snapshot(),
                WebGame::Boot(_) => serde_json::Value::Null,
            };
            TOUCH_UI_MODEL.with(|s| *s.borrow_mut() = model.to_string());
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match self {
            WebGame::Johto(trial) => trial.demo.draw(fb),
            WebGame::Title(t) => t.draw(fb),
            WebGame::Boot(b) => b.draw(fb),
        }
    }

    // The host pulls the shared mixer after the first user gesture.
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub async fn start() {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    if let Err(e) = console_log::init_with_level(log::Level::Info) {
        web_sys::console::error_1(&format!("Failed to initialize logger: {}", e).into());
    }

    if let Err(e) = run().await {
        web_sys::console::error_1(&format!("Game initialization failed: {}", e).into());

        // Surface the failure in the host page's error box (#error / #loading
        // are the same DOM contract the pokered web build uses).
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            if let Some(el) = document.get_element_by_id("error") {
                let _ = el.set_attribute("class", "");
            }
            if let Some(el) = document.get_element_by_id("loading") {
                let _ = el.set_attribute("class", "hidden");
            }
        }
    }
}

/// Native fallback (dotzuki-web's shell opens a desktop window here), so the
/// shell can be smoke-tested without a browser: `cargo run -p firered-web`.
#[cfg(not(target_arch = "wasm32"))]
pub fn main() {
    env_logger::init();
    if let Err(e) = pollster::block_on(run()) {
        eprintln!("Game initialization failed: {}", e);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = GameShellConfig::new(
        "Pokémon FireRed — Rust (Web)",
        GBA_SCREEN_WIDTH,
        GBA_SCREEN_HEIGHT,
        SCALE,
    );

    // The map trial keeps an independent review location alongside FireRed.
    #[cfg(target_arch = "wasm32")]
    let johto = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|s| {
            s.trim_start_matches('?')
                .split('&')
                .any(|p| p == "mode=johto")
        });
    #[cfg(not(target_arch = "wasm32"))]
    let johto = std::env::args().any(|s| s == "--johto");
    let mode = if johto {
        let demo = firered_app::johto::JohtoDemo::new()?;
        #[cfg(target_arch = "wasm32")]
        let mut demo = demo;
        #[cfg(target_arch = "wasm32")]
        if let Some(saved) = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(JOHTO_REVIEW_KEY).ok().flatten())
        {
            demo.restore_review_checkpoint(&saved);
        }
        WebGame::Johto(Box::new(JohtoTrial {
            demo,
            #[cfg(target_arch = "wasm32")]
            last_checkpoint: None,
        }))
    } else {
        WebGame::Title(TitleScreen::new(FireRedGame::new("PalletTown")?))
    };
    let game = Rc::new(RefCell::new(mode));

    run_game(config, game).await?;
    Ok(())
}
