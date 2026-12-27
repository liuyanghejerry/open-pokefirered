//! Browser output for the same gated sound requests used by the native mixer.
//! The JS module owns AudioBuffers; wasm sample views never survive a call.
use firered_app::sfx::{ExternalPreviewAudioBackend, SfxSource};
use firered_data::{cries::CryMode, sfx};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/web_audio.js")]
extern "C" {
    pub fn install();
    pub fn unlock();
    pub fn set_audible(value: bool);
    pub fn set_stereo(stereo: bool);
    pub fn set_se_pan(pan: i8);
    pub fn set_preview_frame(frame: u32);
    pub fn stop(id: u16);
    pub fn pause(paused: bool);
    pub fn fade(speed: u8, up: bool);
    fn has_buffer(key: &str) -> bool;
    fn retain_buffer(key: &str);
    pub fn release_buffer(key: &str);
    fn register(key: &str, samples: &[i16], channels: u16, rate: u32);
    fn request(key: &str, options: &str);
    fn silence_music();
}

pub fn backend() -> ExternalPreviewAudioBackend {
    ExternalPreviewAudioBackend {
        set_preview_frame,
        set_stereo,
        set_se_pan,
        stop,
        pause,
        fade,
        release_buffer,
        play,
        preview_music,
        preview_sound,
        cry_view_with_params,
    }
}

fn prepare(key: &str, bytes: &[u8]) -> bool {
    if has_buffer(key) {
        return true;
    }
    let Some(wav) = sfx::parse_wav(bytes) else {
        return false;
    };
    let samples = if wav.bits == 6 {
        sfx::decode_bfp(wav.pcm, wav.channels as usize, wav.samples as usize)
    } else {
        wav.i16_samples()
    };
    register(key, &samples, wav.channels, wav.sample_rate);
    true
}

pub fn play(id: u16, source: SfxSource, volume: u8, pan: i8) {
    let music = source == SfxSource::PlayBgm;
    let fanfare = source == SfxSource::PlayFanfare;
    if music {
        silence_music();
    }
    let Some(song) = sfx::lookup(id) else { return };
    let key = format!("song:{id}");
    // Fanfare assets are music renders too, but play exactly once.
    let rendered = if music || fanfare {
        sfx::music_for(id)
    } else {
        None
    };
    let (bytes, loop_start, gain) = if let Some(track) = rendered {
        let Some(bytes) = sfx::music_wav(&track.label) else {
            return;
        };
        (
            bytes,
            track.loop_start_frame as f64 / track.rate as f64,
            track.volume,
        )
    } else {
        let Some(bytes) = sfx::wav(song.label) else {
            return;
        };
        (bytes, 0.0, volume)
    };
    if !prepare(&key, bytes) {
        return;
    }
    request(
        &key,
        &serde_json::json!({
            "id": id,
            "group": if music { "music" } else if fanfare { "fanfare" } else { "se" },
            "player": song.player,
            "volume": gain,
            "pan": pan,
            "loop": music || source == SfxSource::LoopSe,
            "loopStart": loop_start
        })
        .to_string(),
    );
}

pub fn preview_music(music: &firered_data::studio_audio::PreviewMusic, retain: bool) {
    silence_music();
    if !prepare(&music.cache_key, &music.wav) {
        return;
    }
    if retain {
        retain_buffer(&music.cache_key);
    }
    request(
        &music.cache_key,
        &serde_json::json!({
            "id": music.id,
            "group": "music",
            "player": 0,
            "volume": music.volume,
            "pan": 0,
            "loop": true,
            "loopStart": music.loop_start as f64 / music.rate as f64
        })
        .to_string(),
    );
}

pub fn preview_sound(
    sound: &firered_data::studio_audio::PreviewSound,
    volume: u8,
    pan: i8,
    retain: bool,
) {
    if !prepare(&sound.cache_key, &sound.wav) {
        return;
    }
    if retain {
        retain_buffer(&sound.cache_key);
    }
    request(
        &sound.cache_key,
        &serde_json::json!({
            "id": sound.id,
            "group": "se",
            "player": 1,
            "volume": volume,
            "pan": pan,
            "loop": false,
            "loopStart": 0
        })
        .to_string(),
    );
}

#[allow(dead_code)]
pub fn cry(id: u16, mode: CryMode, pan: i8) {
    let Some(cry) = firered_data::cries::cry_of_id(id) else {
        return;
    };
    cry_view(cry.view(), mode, pan, false);
}

pub fn cry_view(cry: firered_data::cries::CryView<'_>, mode: CryMode, pan: i8, retain: bool) {
    cry_view_with_params(cry, mode.params(), pan, mode != CryMode::Doubles, retain);
}

pub fn cry_view_with_params(
    cry: firered_data::cries::CryView<'_>,
    p: firered_data::cries::CryParams,
    pan: i8,
    duck: bool,
    retain: bool,
) {
    let id = cry.cry_id;
    let key = cry
        .cache_key
        .map(str::to_string)
        .unwrap_or_else(|| format!("cry:{id}"));
    if !prepare(&key, cry.wav) {
        return;
    }
    if retain && cry.cache_key.is_some() {
        retain_buffer(&key);
    }
    let rate = cry.rate.max(1);
    let hz = p.native_frequency(rate);
    let pitch = hz as f64 / rate as f64;
    let chorus = if p.chorus > 0 && hz > 0 {
        p.native_chorus_frequency(rate) as f64 / hz as f64
    } else {
        0.0
    };
    let mut release_ticks = 0u32;
    if p.release > 0 {
        let mut vol = 255u16;
        while vol > 0 {
            vol = (vol * u16::from(p.release)) >> 8;
            release_ticks += 1;
        }
    }
    request(
        &key,
        &serde_json::json!({
            "id": id,
            "group": "cry",
            "volume": p.volume,
            "pan": pan,
            "duck": duck,
            "duckFrames": p.primary_link_view_frames(cry),
            "pitch": pitch,
            "reverse": p.reverse,
            "chorus": chorus,
            "hold": p.length as f64 / 60.0,
            "releaseByte": p.release,
            "release": release_ticks as f64 / 60.0
        })
        .to_string(),
    );
}
