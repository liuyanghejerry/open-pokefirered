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

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = "export function fireRedObservationEnabled() { return new URLSearchParams(location.search).get('debug') === '1'; } export function fireRedPublishObservation(json) { const snapshot = JSON.parse(json); Object.defineProperty(window, '__fireredState', {value: snapshot, writable: false, configurable: true}); window.dispatchEvent(new CustomEvent('firered-observation', {detail: snapshot})); }")]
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
    Johto(Box<JohtoTrial>),
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
const session = new URLSearchParams(location.search).get('studioDebug');
const queue = [];
let active = null;
if (session && session.length <= 128 && parent !== window) {
    addEventListener('message', e => {
        const d = e.data;
        if (e.origin !== location.origin || e.source !== parent ||
            !d || d.type !== 'firered-script-debug' || d.session !== session ||
            typeof d.id !== 'string' || d.id.length > 128) return;
        const encoded = JSON.stringify(d.request);
        if (!encoded || encoded.length > 65536 || queue.length >= 32) {
            parent.postMessage({type:'firered-script-debug-result', session, id:d.id,
                error:'Debugger request limit exceeded'}, location.origin);
            return;
        }
        queue.push({id:d.id, request:d.request});
    });
}
export function studioDebugTake() {
    active = queue.shift() || null;
    return active ? JSON.stringify(active.request) : '';
}
export function studioDebugReply(encoded) {
    if (!active) return;
    parent.postMessage({type:'firered-script-debug-result', session, id:active.id,
        ...JSON.parse(encoded)}, location.origin);
    active = null;
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = studioDebugTake)]
    fn studio_debug_take() -> String;
    #[wasm_bindgen(js_name = studioDebugReply)]
    fn studio_debug_reply(encoded: &str);
}

#[cfg(target_arch = "wasm32")]
impl WebGame {
    fn service_studio_debug(&mut self) {
        for _ in 0..8 {
            let raw = studio_debug_take();
            if raw.is_empty() { break; }
            let result = serde_json::from_str::<serde_json::Value>(&raw)
                .map_err(|e| e.to_string()).and_then(|request| match &mut self.scene {
                    WebScene::Johto(trial) => trial.demo.game.studio_script_debug(&request),
                    WebScene::Title(title) => title.studio_script_debug(&request),
                    WebScene::Boot(_) => Err("Game is booting; retry shortly".into()),
                });
            let response = match result {
                Ok(data) => serde_json::json!({"data":data}),
                Err(error) => serde_json::json!({"error":error}),
            };
            studio_debug_reply(&response.to_string());
        }
    }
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

#[cfg(target_arch = "wasm32")]
thread_local! {
    static POINTER_EVENTS: RefCell<Vec<(u32,u32,f32,f32)>> = const { RefCell::new(Vec::new()) };
    static TOUCH_UI_MODEL: RefCell<String> = RefCell::new("null".into());
    static TOUCH_UI_ACTION: RefCell<Option<(u32, String)>> = const { RefCell::new(None) };
    static POINTER_REQUEST: RefCell<Option<Option<(f32, f32)>>> = const { RefCell::new(None) };
}

/// Queue a framebuffer-space click for the next game tick.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn click_to_move(x: f32, y: f32) {
    if !cfg!(feature="click-navigation") { return; }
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
    if !cfg!(feature="click-navigation") { return; }
    TOUCH_UI_ACTION.with(|s| *s.borrow_mut() = Some((revision, action)));
}

/// Pointer events in the fixed 240×160 game frame. No host UI layout is used.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn pointer_event(phase: u32, id: u32, x: f32, y: f32) {
    if !cfg!(feature="click-navigation") { return; }
    if phase <= 3 {
        POINTER_EVENTS.with(|q| q.borrow_mut().push((phase, id, x, y)));
    }
}

impl GameLoop for WebGame {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        #[cfg(target_arch = "wasm32")]
        self.service_studio_debug();
        #[cfg(all(target_arch="wasm32",feature="click-navigation"))]
        {
        for (phase, id, x, y) in POINTER_EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            match &mut self.scene {
                WebScene::Title(t) => match phase {
                    0 => t.pointer_down(id as u64, x, y),
                    1 => t.pointer_move(id as u64, x, y),
                    2 => {
                        t.pointer_up(id as u64, x, y);
                    }
                    _ => t.pointer_cancel(),
                },
                WebScene::Johto(t) => match phase {
                    0 => t.demo.game.pointer_down(id as u64, x, y),
                    1 => t.demo.game.pointer_move(id as u64, x, y),
                    2 => {
                        t.demo.game.pointer_up(id as u64, x, y);
                    }
                    _ => t.demo.game.pointer_cancel(),
                },
                WebScene::Boot(_) => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some((revision, action)) = TOUCH_UI_ACTION.with(|s| s.borrow_mut().take()) {
            match &mut self.scene {
                WebScene::Title(t) => {
                    t.touch_ui_action(revision, &action);
                }
                WebScene::Johto(t) => {
                    t.demo.game.touch_ui_action(revision, &action);
                }
                WebScene::Boot(_) => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(request) = POINTER_REQUEST.with(|p| p.borrow_mut().take()) {
            match &mut self.scene {
                WebScene::Johto(trial) => match request {
                    Some((x, y)) => {
                        trial.demo.click_to_move(x, y);
                    }
                    None => trial.demo.cancel_navigation(),
                },
                WebScene::Title(t) => match request {
                    Some((x, y)) => {
                        t.click_to_move(x, y);
                    }
                    None => t.cancel_navigation(),
                },
                WebScene::Boot(_) => {}
            }
        }
        }
        match &mut self.scene {
            WebScene::Johto(trial) => trial.update(input),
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
            let bus = match &mut self.scene {
                WebScene::Title(t) => t.sound_bus_mut(),
                WebScene::Boot(b) => b.sound_bus_mut(),
                WebScene::Johto(trial) => &mut trial.demo.game.sfx,
            };
            if let Some(audio) = &mut self.audio { audio.update(bus); }
            else { bus.take_audio_commands(); }
            #[cfg(feature="click-navigation")]
            {
            let model = match &mut self.scene {
                WebScene::Title(t) => t.touch_ui_snapshot(),
                WebScene::Johto(t) => t.demo.game.touch_ui_snapshot(),
                WebScene::Boot(_) => serde_json::Value::Null,
            };
            TOUCH_UI_MODEL.with(|s| *s.borrow_mut() = model.to_string());
            }
        }
        // Redraw requests can coalesce between updates. Publish the actual
        // callback boundary here so read-only observers do not lose actions.
        #[cfg(target_arch = "wasm32")]
        if self.observation_enabled {
            match &self.scene {
                WebScene::Johto(_) => publish_observation("{\"scene\":\"johto\"}"),
                WebScene::Title(title) => publish_observation(&title.runtime_debug_snapshot_json()),
                WebScene::Boot(_) => publish_observation("{\"scene\":\"boot\"}"),
            }
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match &mut self.scene {
            WebScene::Johto(trial) => trial.demo.draw(fb),
            WebScene::Title(t) => t.draw(fb),
            WebScene::Boot(b) => b.draw(fb),
        }
    }

    fn on_user_gesture(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            firered_app::web_audio::unlock();
            if let Some(audio) = &self.audio { audio.resume(); }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub async fn start() {
    // The Studio iframe loads the renderer only, with no game or save storage.
    if web_sys::window().and_then(|w|w.location().search().ok())
        .is_some_and(|q|q.trim_start_matches('?').split('&').any(|v|v=="studio_animation_preview=1"||v=="studio_scene_preview=1")) {return;}
    firered_app::web_audio::install();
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
        #[cfg(target_arch = "wasm32")]
        demo.game.sfx.enable_external_audio();
        WebScene::Johto(Box::new(JohtoTrial {
            demo,
            #[cfg(target_arch = "wasm32")]
            last_checkpoint: None,
        }))
    } else {
        let game = FireRedGame::new("PalletTown")?;
        #[cfg(target_arch = "wasm32")]
        let mut game = game;
        #[cfg(target_arch = "wasm32")]
        game.sfx.enable_external_audio();
        WebScene::Title(TitleScreen::new(game))
    };
    #[cfg(target_arch = "wasm32")]
    let audio = match audio::WebAudio::new() {
        Ok(audio) => Some(audio),
        Err(error) => { web_sys::console::warn_1(&error); None }
    };
    let game = Rc::new(RefCell::new(WebGame {
        scene: mode,
        #[cfg(target_arch = "wasm32")]
        audio,
        #[cfg(target_arch = "wasm32")]
        observation_enabled: observation_enabled(),
    }));

    run_game(config, game).await?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_animation_frame(commands:&str,frame:u32,player:bool)->Result<Vec<u8>,JsValue>{
    firered_app::studio_animation_preview::frame(commands,frame,player).map_err(|e|JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_animation_frame_with_assets(commands:&str,frame:u32,player:bool,assets:&str)->Result<Vec<u8>,JsValue>{
    firered_app::studio_animation_preview::frame_with_assets(commands,frame,player,assets).map_err(|e|JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_animation_scene_frame(commands:&str,frame:u32,player:bool,assets:&str,doubles:bool,attacker:u8,target:u8)->Result<Vec<u8>,JsValue>{
    firered_app::studio_animation_preview::frame_in_scene(commands,frame,player,assets,
        doubles.then_some([attacker as usize,target as usize])).map_err(|e|JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_scene_frame(config:&str,frame:u32)->Result<Vec<u8>,JsValue>{studio_scene_frame_with_audio(config,frame,false)}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_scene_audio_unlock(){firered_app::web_audio::unlock();}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_scene_audio_stop(){firered_app::web_audio::set_audible(false);}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn studio_scene_frame_with_audio(config:&str,frame:u32,audible:bool)->Result<Vec<u8>,JsValue>{
    use firered_app::game::studio_scene_preview::ScenePreview;
    thread_local! { static SCENE:std::cell::RefCell<Option<(String,ScenePreview)>>=const {std::cell::RefCell::new(None)}; }
    SCENE.with(|cache|{let mut slot=cache.borrow_mut();
        let rebuild=slot.as_ref().is_none_or(|(key,scene)|key!=config||frame<scene.frame());
        let sequential=!rebuild&&slot.as_ref().is_some_and(|(_,scene)|frame==scene.frame().saturating_add(1));
        if !audible||!sequential{firered_app::web_audio::set_audible(false);}
        let result=(||{
            if rebuild {let scene=ScenePreview::new(config)?;*slot=Some((config.to_string(),scene));}
            let scene=&mut slot.as_mut().unwrap().1;
            // Rebuilt historical frames stay silent. Only the newly requested
            // input/playback frame may emit audio, never a seek's history.
            if audible&&frame>0{
                if scene.frame()<frame-1{scene.render(frame-1)?;}
                firered_app::web_audio::set_audible(true);
            }
            scene.render(frame)
        })();
        result.map_err(|e:String|{firered_app::web_audio::set_audible(false);JsValue::from_str(&e)})
    })
}

#[cfg(target_arch="wasm32")]
#[wasm_bindgen]
pub fn click_navigation_enabled() -> bool { cfg!(feature="click-navigation") }
