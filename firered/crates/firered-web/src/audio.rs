//! Browser output for the same portable mixer used by native cpal.
use firered_app::{audio::Mixer, sfx::SfxBus};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::*;
use web_sys::AudioBuffer;

// Keep one PCM clock across the first user gesture. The browser converts
// from this rate to the physical device rate if necessary.
const MIX_RATE: u32 = 48_000;
const BLOCK_FRAMES: usize = (MIX_RATE / 50) as usize;
type FillBuffer = Closure<dyn FnMut(AudioBuffer) -> Result<(), JsValue>>;

// build-web.sh ships this module next to firered_web.js, including on Pages.
#[wasm_bindgen(raw_module = "./game-audio.js")]
extern "C" {
    type GameOutput;

    #[wasm_bindgen(catch, js_name = installGameAudio)]
    fn install_game_audio(
        fill: &FillBuffer,
        rate: u32,
        frames: usize,
    ) -> Result<GameOutput, JsValue>;

    #[wasm_bindgen(method, js_name = advanceSilently)]
    fn advance_silently(this: &GameOutput) -> bool;

    #[wasm_bindgen(method)]
    fn dispose(this: &GameOutput);
}

pub(crate) struct WebAudio {
    output: GameOutput,
    mixer: Rc<RefCell<Mixer>>,
    _fill: FillBuffer,
}

impl WebAudio {
    pub(crate) fn new() -> Result<Self, JsValue> {
        let mixer = Rc::new(RefCell::new(Mixer::default()));
        let callback_mixer = mixer.clone();
        let mut left = vec![0.0; BLOCK_FRAMES];
        let mut right = vec![0.0; BLOCK_FRAMES];
        let fill = FillBuffer::new(move |buffer: AudioBuffer| {
            let mut mixer = callback_mixer.borrow_mut();
            for (l, r) in left.iter_mut().zip(&mut right) {
                (*l, *r) = mixer.next_frame();
            }
            buffer.copy_to_channel(&left, 0)?;
            buffer.copy_to_channel(&right, 1)
        });
        let output = install_game_audio(&fill, MIX_RATE, BLOCK_FRAMES)?;
        Ok(Self {
            output,
            mixer,
            _fill: fill,
        })
    }

    pub(crate) fn update(&self, bus: &mut SfxBus) {
        let mut mixer = self.mixer.borrow_mut();
        mixer.stereo = bus.sound_stereo();
        bus.drain_audio_commands(|command| {
            mixer.command(command, MIX_RATE);
        });
        // Until playback starts, expire one-shots and keep the tune in sync.
        // Once started, only the Web Audio queue advances the mixer, even on mute.
        if self.output.advance_silently() {
            for _ in 0..MIX_RATE / 60 {
                mixer.next_frame();
            }
        }
    }
}

impl Drop for WebAudio {
    fn drop(&mut self) {
        self.output.dispose();
    }
}
