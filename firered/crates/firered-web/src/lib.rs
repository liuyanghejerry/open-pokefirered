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

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = "export function fireRedObservationEnabled() { return new URLSearchParams(location.search).get('debug') === '1'; } export function fireRedPublishObservation(json) { Object.defineProperty(window, '__fireredState', {value: JSON.parse(json), writable: false, configurable: true}); }")]
extern "C" {
    #[wasm_bindgen(js_name = fireRedObservationEnabled)]
    fn observation_enabled()->bool;
    #[wasm_bindgen(js_name = fireRedPublishObservation)]
    fn publish_observation(json:&str);
}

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
enum WebScene {
    Title(TitleScreen),
    Boot(firered_app::boot::BootScreens),
}

#[cfg(target_arch = "wasm32")]
mod audio;

struct WebGame {
    scene: WebScene,
    #[cfg(target_arch = "wasm32")]
    audio: Option<audio::WebAudio>,
    #[cfg(target_arch = "wasm32")]
    observation_enabled:bool,
}

impl GameLoop for WebGame {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        match &mut self.scene {
            WebScene::Title(t) => {
                t.update(input);
                if let Some(game) = t.take_soft_reset() {
                    self.scene = WebScene::Boot(firered_app::boot::BootScreens::new(game));
                } else if let Some(game) = t.take_boot_restart() {
                    self.scene = WebScene::Boot(firered_app::boot::BootScreens::after_title(game));
                }
            }
            WebScene::Boot(b) => {
                if let Some(game) = b.update(input) {
                    self.scene = WebScene::Title(TitleScreen::new(game));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let bus = match &mut self.scene { WebScene::Title(t) => t.sound_bus_mut(), WebScene::Boot(b) => b.sound_bus_mut() };
            if let Some(audio) = &mut self.audio { audio.update(bus); }
            else { bus.take_audio_commands(); }
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match &mut self.scene {
            WebScene::Title(t) => t.draw(fb),
            WebScene::Boot(b) => b.draw(fb),
        }
        #[cfg(target_arch = "wasm32")]
        if self.observation_enabled {
            match &self.scene {
                WebScene::Title(title)=>publish_observation(&title.runtime_debug_snapshot_json()),
                WebScene::Boot(_)=>publish_observation("{\"scene\":\"boot\"}"),
            }
        }
    }

    fn on_user_gesture(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(audio) = &self.audio { audio.resume(); }
    }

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

    // The native windowed CLI boots into PalletTown as well; the web build
    // has no CLI flags, so the default map it is.
    let mut game = FireRedGame::new("PalletTown")?;
    #[cfg(target_arch = "wasm32")]
    game.sfx.enable_external_audio();
    #[cfg(target_arch = "wasm32")]
    let audio = match audio::WebAudio::new() {
        Ok(audio) => Some(audio),
        Err(error) => { web_sys::console::warn_1(&error); None }
    };
    let game = Rc::new(RefCell::new(WebGame {
        scene: WebScene::Title(TitleScreen::new(game)),
        #[cfg(target_arch = "wasm32")]
        audio,
        #[cfg(target_arch = "wasm32")]
        observation_enabled:observation_enabled(),
    }));

    run_game(config, game).await?;
    Ok(())
}
