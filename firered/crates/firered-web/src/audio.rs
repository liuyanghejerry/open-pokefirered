//! Browser output for the same portable mixer used by native cpal.
use std::{cell::RefCell, rc::Rc};
use firered_app::{audio::Mixer, sfx::SfxBus};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{AudioContext, AudioContextState, AudioProcessingEvent, ScriptProcessorNode};

// Read the existing Studio/game sound button so the two output backends share
// one mute preference and background policy, including blocked localStorage.
#[wasm_bindgen(inline_js = "export function fireRedMixerOutputMode() { if (document.hidden) return 0; const button = document.getElementById('game-audio-toggle'); if (button) return button.getAttribute('aria-pressed') === 'false' ? 1 : 2; try { return localStorage.getItem('firered.audio.muted') === 'true' ? 1 : 2; } catch { return 2; } }")]
extern "C" {
    #[wasm_bindgen(js_name = fireRedMixerOutputMode)]
    fn output_mode() -> u8;
}

pub(crate) struct WebAudio {
    context: AudioContext,
    mixer: Rc<RefCell<Mixer>>,
    _processor: ScriptProcessorNode,
    _callback: Closure<dyn FnMut(AudioProcessingEvent)>,
    silent_fraction: f64,
    _activity: Closure<dyn FnMut(web_sys::Event)>,
}
impl WebAudio {
    pub(crate) fn new() -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let processor = context.create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(1024, 0, 2)?;
        let mixer = Rc::new(RefCell::new(Mixer::default()));
        let callback_mixer = mixer.clone();
        let mut left = vec![0.0f32;1024]; let mut right = vec![0.0f32;1024];
        let callback = Closure::wrap(Box::new(move |event: AudioProcessingEvent| {
            let Ok(buffer) = event.output_buffer() else {return;};
            let mode = output_mode();
            let mut mixer = callback_mixer.borrow_mut();
            for (l,r) in left.iter_mut().zip(right.iter_mut()) {
                let frame = if mode == 0 { (0.0, 0.0) } else { mixer.next_frame() };
                (*l, *r) = if mode == 2 { frame } else { (0.0, 0.0) };
            }
            let _ = buffer.copy_to_channel(&left,0); let _ = buffer.copy_to_channel(&right,1);
        }) as Box<dyn FnMut(AudioProcessingEvent)>);
        processor.set_onaudioprocess(Some(callback.as_ref().unchecked_ref()));
        processor.connect_with_audio_node(&context.destination())?;
        let activity_context = context.clone();
        let activity = Closure::wrap(Box::new(move |_: web_sys::Event| {
            if output_mode() == 0 { let _ = activity_context.suspend(); }
            else { let _ = activity_context.resume(); }
        }) as Box<dyn FnMut(web_sys::Event)>);
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            for event in ["pointerdown", "keydown", "visibilitychange"] {
                document.add_event_listener_with_callback(event, activity.as_ref().unchecked_ref())?;
            }
        }
        Ok(Self {context,mixer,_processor:processor,_callback:callback,silent_fraction:0.0,_activity:activity})
    }
    pub(crate) fn resume(&self) {
        // Called directly from dotzuki's key-down user gesture, so browser
        // autoplay policy permits it. Keep the context across title/boot resets.
        if output_mode() != 0 && self.context.state() == AudioContextState::Suspended {
            let _ = self.context.resume();
        }
    }
    pub(crate) fn update(&mut self, bus: &mut SfxBus) {
        let rate = self.context.sample_rate() as u32;
        let mut mixer = self.mixer.borrow_mut();
        mixer.stereo = bus.sound_stereo();
        for command in bus.take_audio_commands() { mixer.command(command,rate); }
        // Before the first permitted gesture, advance muted playback too:
        // unlocking audio resumes the current tune's position, not its start.
        if output_mode() != 0 && self.context.state() != AudioContextState::Running {
            self.silent_fraction += f64::from(rate) / 60.0;
            let samples = self.silent_fraction.floor() as u32; self.silent_fraction -= f64::from(samples);
            for _ in 0..samples {mixer.next_frame();}
        }
    }
}
