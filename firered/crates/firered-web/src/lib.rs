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
use firered_app::boot::Root;
use firered_app::game::FireRedGame;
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
/// The web build starts on the title screen via [`Root::from_title`] and shares
/// [`Root`]'s exact soft-reset and `TITLESCREENSCENE_RESTART` boot handoffs.
enum WebScene {
    Kanto(Root),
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
                    WebScene::Kanto(root) => root.studio_script_debug(&request),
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
    static RESET_TO_TITLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LAST_GBA_SAV_IMAGE: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn gba_sav_query_allowed(search: &str) -> bool {
    let query = search.trim_start_matches('?');
    if query.is_empty() {
        return true;
    }
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, val) = match pair.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (pair, None),
        };
        match (key, val) {
            ("mode", Some("johto")) => return false,
            ("studio", Some("1")) => return false,
            ("embedded", _) => return false,
            ("studioDebug", _) => return false,
            ("studio_animation_preview", Some("1")) => return false,
            ("studio_scene_preview", Some("1")) => return false,
            _ => {}
        }
    }
    true
}

#[cfg(target_arch = "wasm32")]
fn gba_sav_mode_allowed() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|s| gba_sav_query_allowed(&s))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn export_gba_sav() -> Result<js_sys::Uint8Array, JsValue> {
    if !gba_sav_mode_allowed() {
        return Err(JsValue::from_str(
            "GBA .sav export is only available in FireRed Kanto mode",
        ));
    }
    let raw_json = match firered_app::storage::read_save() {
        Some(Ok(json)) => json,
        Some(Err(e)) => return Err(JsValue::from_str(&e)),
        None => return Err(JsValue::from_str("No saved game found to export")),
    };
    let state =
        firered_data::SaveState::from_json(&raw_json).map_err(|e| JsValue::from_str(&e))?;
    let out = LAST_GBA_SAV_IMAGE.with(|cache| {
        let prev_ok = cache.borrow().as_ref().and_then(|img| {
            let prev = firered_data::SaveState::from_gba_sav_bytes(img).ok()?;
            (prev.trainer_id == state.trainer_id && prev.player_name == state.player_name)
                .then(|| img.clone())
        });
        let bytes = state.write_gba_sav_slot(prev_ok.as_deref());
        let vec = bytes.to_vec();
        let arr = js_sys::Uint8Array::from(vec.as_slice());
        *cache.borrow_mut() = Some(vec);
        arr
    });
    Ok(out)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn import_gba_sav(bytes: &[u8]) -> Result<JsValue, JsValue> {
    if !gba_sav_mode_allowed() {
        return Err(JsValue::from_str(
            "GBA .sav import is only available in FireRed Kanto mode",
        ));
    }
    if bytes.len() > firered_data::gba_sav::GBA_SAV_SIZE + 128 {
        return Err(JsValue::from_str(&format!(
            "GBA .sav must be at most {} bytes (got {})",
            firered_data::gba_sav::GBA_SAV_SIZE,
            bytes.len()
        )));
    }
    let state =
        firered_data::SaveState::from_gba_sav_bytes(bytes).map_err(|e| JsValue::from_str(&e))?;
    firered_app::storage::write_save(&state.to_json()).map_err(|e| JsValue::from_str(&e))?;
    let mut normalized = vec![0xFFu8; firered_data::gba_sav::GBA_SAV_SIZE];
    let copy_len = bytes.len().min(firered_data::gba_sav::GBA_SAV_SIZE);
    normalized[..copy_len].copy_from_slice(&bytes[..copy_len]);
    LAST_GBA_SAV_IMAGE.with(|cache| *cache.borrow_mut() = Some(normalized));
    RESET_TO_TITLE.with(|r| r.set(true));
    let summary = serde_json::json!({
        "player_name": state.player_name,
        "map": state.map,
        "x": state.x,
        "y": state.y,
        "party_len": state.party.len(),
        "money": state.money,
    });
    js_sys::JSON::parse(&summary.to_string())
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
        if RESET_TO_TITLE.with(|r| r.replace(false)) {
            if let WebScene::Kanto(root) = &mut self.scene {
                root.reset_to_title();
            }
            POINTER_EVENTS.with(|q| q.borrow_mut().clear());
            TOUCH_UI_ACTION.with(|s| *s.borrow_mut() = None);
            POINTER_REQUEST.with(|p| *p.borrow_mut() = None);
        }
        #[cfg(target_arch = "wasm32")]
        self.service_studio_debug();
        #[cfg(all(target_arch="wasm32",feature="click-navigation"))]
        {
        for (phase, id, x, y) in POINTER_EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            match &mut self.scene {
                WebScene::Kanto(root) => root.pointer(phase, id as u64, x, y),
                WebScene::Johto(t) => match phase {
                    0 => t.demo.game.pointer_down(id as u64, x, y),
                    1 => t.demo.game.pointer_move(id as u64, x, y),
                    2 => {
                        t.demo.game.pointer_up(id as u64, x, y);
                    }
                    _ => t.demo.game.pointer_cancel(),
                },
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some((revision, action)) = TOUCH_UI_ACTION.with(|s| s.borrow_mut().take()) {
            match &mut self.scene {
                WebScene::Kanto(root) => {
                    root.touch_ui_action(revision, &action);
                }
                WebScene::Johto(t) => {
                    t.demo.game.touch_ui_action(revision, &action);
                }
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
                WebScene::Kanto(root) => match request {
                    Some((x, y)) => {
                        root.click_to_move(x, y);
                    }
                    None => root.cancel_navigation(),
                },
            }
        }
        }
        match &mut self.scene {
            WebScene::Johto(trial) => trial.update(input),
            WebScene::Kanto(root) => root.tick(input),
        }
        #[cfg(target_arch = "wasm32")]
        {
            let bus = match &mut self.scene {
                WebScene::Kanto(root) => root.sound_bus_mut(),
                WebScene::Johto(trial) => &mut trial.demo.game.sfx,
            };
            if let Some(audio) = &mut self.audio { audio.update(bus); }
            else { bus.take_audio_commands(); }
            #[cfg(feature="click-navigation")]
            {
            let model = match &mut self.scene {
                WebScene::Kanto(root) => root.touch_ui_snapshot(),
                WebScene::Johto(t) => t.demo.game.touch_ui_snapshot(),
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
                WebScene::Kanto(root) => publish_observation(&root.runtime_debug_snapshot_json()),
            }
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match &mut self.scene {
            WebScene::Johto(trial) => trial.demo.draw(fb),
            WebScene::Kanto(root) => root.draw_frame(fb),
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
        WebScene::Kanto(Root::from_title(game))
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

#[cfg(test)]
mod tests {
    use super::gba_sav_query_allowed;

    #[test]
    fn gba_sav_query_guard_allows_kanto_and_rejects_non_kanto_modes() {
        assert!(gba_sav_query_allowed(""));
        assert!(gba_sav_query_allowed("?"));
        assert!(gba_sav_query_allowed("?debug=1"));
        assert!(!gba_sav_query_allowed("?mode=johto"));
        assert!(!gba_sav_query_allowed("?mode=johto&debug=1"));
        assert!(!gba_sav_query_allowed("?studio=1"));
        assert!(!gba_sav_query_allowed("?studio=1&debug=1"));
        assert!(!gba_sav_query_allowed("?embedded"));
        assert!(!gba_sav_query_allowed("?embedded=1"));
        assert!(!gba_sav_query_allowed("?studioDebug=s1"));
        assert!(!gba_sav_query_allowed("?studio_animation_preview=1"));
        assert!(!gba_sav_query_allowed("?studio_scene_preview=1"));
    }
}
