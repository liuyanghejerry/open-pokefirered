//! The optional audio output backend (M512) — compiled only with the `audio`
//! feature, so the default build links no audio crate at all.
//!
//! The port's sound events are already logged by [`crate::sfx::SfxBus`]; this
//! module is the other end of that funnel: the SEs M511/M512 rendered offline
//! into `assets/sfx/*.wav` (16-bit mono at the GBA's own 13379 Hz) get mixed
//! and handed to [`cpal`]'s default output device.
//!
//! **Threading**: the game thread only pushes voices ([`AudioOut::play`] takes
//! a short mutex, copies nothing — the PCM is a `&'static [u8]` from
//! `include_bytes!`), and the sound card's own callback thread pulls frames
//! from the same [`Mixer`] under the same mutex. A callback never allocates
//! per frame and never blocks on anything but that mutex; a game frame's
//! `play` is O(1) and cannot stall the audio thread (the reverse — a callback
//! holding the lock while `play` waits — is one memcpy-sized window).
//!
//! **No device, no problem**: [`AudioOut::open`] records why it could not
//! start (headless machine, no default device, an unsupported sample format)
//! and stays silent instead of panicking — the same code runs in CI and on a
//! workstation, and the reason is visible in [`AudioOut::status`].

use std::sync::{Arc, Mutex};

use firered_data::sfx;

/// How loud the mix can get (`volume` 0..127, the song's own `VOL` scale).
const MASTER: f32 = 0.55;

/// One sounding SE: the decoded PCM, a read cursor and its gains.
#[derive(Debug, Clone, Copy)]
struct Voice {
    /// The WAV's 16-bit mono samples.
    samples: &'static [i16],
    /// Playback position in source samples (fractional: the device rate is
    /// rarely 13379 Hz).
    pos: f32,
    /// Source samples per output frame.
    step: f32,
    gain_l: f32,
    gain_r: f32,
    /// The `gMPlayTable` player this voice runs on: `MPlayStart` restarts a
    /// player, so starting a new SE on the same slot cuts the previous one
    /// (a dropped request never gets here at all — the bus gated it).
    player: u8,
}

impl Voice {
    /// Linear-interpolated stereo frame `(left, right)`.
    fn frame(&self) -> (f32, f32) {
        let i = self.pos as usize;
        let s = if i + 1 < self.samples.len() {
            let t = self.pos - i as f32;
            self.samples[i] as f32 * (1.0 - t) + self.samples[i + 1] as f32 * t
        } else {
            self.samples.get(i).copied().unwrap_or(0) as f32
        };
        (s * self.gain_l, s * self.gain_r)
    }
}

/// The voice list the audio callback mixes. Locked for the length of one
/// play/push or one callback, never across a blocking call.
#[derive(Debug, Default)]
pub struct Mixer {
    voices: Vec<Voice>,
    /// Frames mixed since the device opened (the debug server's counter).
    frames: u64,
}

impl Mixer {
    /// Start one SE. `volume` is the song's own 0..127 `VOL` scale, `pan` the
    /// `PlaySE*WithPanning` value (−64 attacker … 63 target, 0 centred), and
    /// `player` the `gMPlayTable` slot whose previous voice this replaces.
    pub fn play(
        &mut self,
        pcm: &'static [u8],
        volume: u8,
        pan: i8,
        player: u8,
        device_rate: u32,
    ) {
        let Some(samples) = decode(pcm) else { return };
        let (gain_l, gain_r) = gains(volume, pan);
        self.voices.retain(|v| v.player != player);
        self.voices.push(Voice {
            samples,
            pos: 0.0,
            step: sfx::WAV_RATE as f32 / device_rate.max(1) as f32,
            gain_l,
            gain_r,
            player,
        });
    }

    /// One output frame, mixed and clipped to ±1.
    pub fn next_frame(&mut self) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        self.voices.retain_mut(|v| {
            let (a, b) = v.frame();
            l += a;
            r += b;
            v.pos += v.step;
            v.pos < v.samples.len() as f32
        });
        self.frames += 1;
        (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
    }

    /// Voices still sounding (the tests' observable).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active(&self) -> usize {
        self.voices.len()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn frames(&self) -> u64 {
        self.frames
    }
}

/// `volume`/`pan` → per-channel gains: linear panning, the song's `VOL`
/// scale times the module's master.
fn gains(volume: u8, pan: i8) -> (f32, f32) {
    let v = MASTER * (volume.min(127) as f32 / 127.0);
    let p = (pan.clamp(-64, 63) as f32) / 64.0;
    (v * (1.0 - p.max(0.0)), v * (1.0 + p.min(0.0)))
}

/// Decode a rendered SE: 16-bit mono PCM out of a `parse_wav`-checked file.
/// Returns a borrowed `&'static [i16]` view of the WAV's payload (the assets
/// are `include_bytes!`ed, so the little-endian layout is already what a
/// `&[i16]` would be on this target — the slice is built once and cached per
/// asset by the caller through [`decode`]'s leak-free path below).
pub fn decode(pcm: &'static [u8]) -> Option<&'static [i16]> {
    // `assets/sfx/*.wav` are little-endian 16-bit mono; on a little-endian
    // target the payload is bit-identical to `&[i16]`, so align it into a
    // leaked box once (the asset table is small and process-lifetime).
    static CACHE: Mutex<Vec<(usize, &'static [i16])>> = Mutex::new(Vec::new());
    let key = pcm.as_ptr() as usize;
    if let Ok(cache) = CACHE.lock() {
        if let Some((_, samples)) = cache.iter().find(|(p, _)| *p == key) {
            return Some(*samples);
        }
    }
    if pcm.len() % 2 != 0 {
        return None;
    }
    let mut buf = Vec::with_capacity(pcm.len() / 2);
    for c in pcm.chunks_exact(2) {
        buf.push(i16::from_le_bytes([c[0], c[1]]));
    }
    let leaked: &'static [i16] = Box::leak(buf.into_boxed_slice());
    if let Ok(mut cache) = CACHE.lock() {
        cache.push((key, leaked));
    }
    Some(leaked)
}

/// The open device and its mixer, or the reason there is none.
pub struct AudioOut {
    mixer: Arc<Mutex<Mixer>>,
    device_rate: u32,
    status: String,
    /// Held so the stream keeps running; dropped when the game exits.
    _stream: Option<cpal::Stream>,
}

impl std::fmt::Debug for AudioOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AudioOut({})", self.status)
    }
}

impl AudioOut {
    /// Open the default output device. Never fails hard: on a headless box
    /// (or an unsupported format) the returned backend is silent and
    /// [`Self::status`] says why.
    pub fn open() -> Self {
        match Self::try_open() {
            Ok((stream, mixer, rate)) => AudioOut {
                mixer,
                device_rate: rate,
                status: format!("cpal default device @ {rate} Hz"),
                _stream: Some(stream),
            },
            Err(e) => AudioOut {
                mixer: Arc::new(Mutex::new(Mixer::default())),
                device_rate: sfx::WAV_RATE,
                status: format!("silent: {e}"),
                _stream: None,
            },
        }
    }

    fn try_open() -> Result<(cpal::Stream, Arc<Mutex<Mixer>>, u32), String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "no default output device".to_string())?;
        let config = device
            .default_output_config()
            .map_err(|e| format!("no default output config: {e}"))?;
        let rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let mixer = Arc::new(Mutex::new(Mixer::default()));
        let sink = mixer.clone();
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                &config.into(),
                move |out: &mut [f32], _| {
                    let mut m = sink.lock().unwrap_or_else(|e| e.into_inner());
                    for frame in out.chunks_mut(channels) {
                        let (l, r) = m.next_frame();
                        for (i, s) in frame.iter_mut().enumerate() {
                            *s = match (channels, i) {
                                (1, _) => (l + r) * 0.5,
                                (_, 0) => l,
                                (_, 1) => r,
                                // A surround device gets silence in the
                                // channels the game does not use.
                                _ => 0.0,
                            };
                        }
                    }
                },
                |e| eprintln!("audio: stream error: {e}"),
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                &config.into(),
                move |out: &mut [i16], _| {
                    let mut m = sink.lock().unwrap_or_else(|e| e.into_inner());
                    for frame in out.chunks_mut(channels) {
                        let (l, r) = m.next_frame();
                        for (i, s) in frame.iter_mut().enumerate() {
                            let v = match (channels, i) {
                                (1, _) => (l + r) * 0.5,
                                (_, 0) => l,
                                (_, 1) => r,
                                _ => 0.0,
                            };
                            *s = (v * i16::MAX as f32) as i16;
                        }
                    }
                },
                |e| eprintln!("audio: stream error: {e}"),
                None,
            ),
            other => return Err(format!("unsupported sample format {other:?}")),
        }
        .map_err(|e| format!("cannot build the output stream: {e}"))?;
        stream.play().map_err(|e| format!("cannot start the stream: {e}"))?;
        Ok((stream, mixer, rate))
    }

    /// Whether a device is actually running.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_live(&self) -> bool {
        self._stream.is_some()
    }

    /// What the backend is doing (`"cpal default device @ 44100 Hz"` or
    /// `"silent: no default output device"`).
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Play one SE id if it has a rendered WAV; returns whether it started.
    ///
    /// Non-blocking: the mixer push is O(1) and the sample data is the
    /// embedded asset (no allocation, no I/O).
    pub fn play_id(&self, id: u16, volume: u8, pan: i8) -> bool {
        let Some(name) = sfx::lookup(id) else { return false };
        let Some(pcm) = sfx::wav(name.label) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.play(pcm, volume, pan, name.player, self.device_rate);
        true
    }

    /// Voices still sounding (tests/debug).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_voices(&self) -> usize {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pan/volume math the bus fields feed: centred is equal, a target
    /// pan (63) leans right, an attacker pan (−64) leans left, and the song's
    /// `VOL` scale rides on both channels.
    #[test]
    fn gains_follow_volume_and_pan() {
        let (l, r) = gains(127, 0);
        assert!((l - r).abs() < 1e-6, "centred: {l} vs {r}");
        assert!(l > 0.0);
        let (l, r) = gains(127, 63);
        assert!(r > l, "target pan leans right: {l} vs {r}");
        let (l, r) = gains(127, -64);
        assert!(l > r, "attacker pan leans left: {l} vs {r}");
        let (quiet_l, _) = gains(64, 0);
        assert!(quiet_l < l, "a quieter VOL scale is quieter");
        let (muted_l, _) = gains(0, 0);
        assert_eq!(muted_l, 0.0);
    }

    /// Every rendered asset decodes to samples, and a voice plays them out
    /// and then frees itself — all without a device (the mixer is pure).
    #[test]
    fn the_mixer_plays_a_voice_out_and_stops() {
        let pcm = sfx::wav("se_select").expect("se_select is rendered");
        let samples = decode(pcm).expect("16-bit mono");
        assert!(samples.len() > 100);
        assert!(samples.iter().any(|s| *s != 0), "the render is not silent");

        let mut m = Mixer::default();
        m.play(pcm, 127, 0, 2, sfx::WAV_RATE);
        assert_eq!(m.active(), 1);
        let mut loudest = 0.0f32;
        for _ in 0..samples.len() {
            let (l, _) = m.next_frame();
            loudest = loudest.max(l.abs());
        }
        assert!(loudest > 0.01, "it sounded: peak {loudest}");
        assert_eq!(m.active(), 0, "the voice ends with its samples");
        assert_eq!(m.frames(), samples.len() as u64);
    }

    /// Upsampling to a 48 kHz device stretches the same voice over more
    /// frames (the device rate is what the step is built from).
    #[test]
    fn a_higher_device_rate_plays_the_same_voice_longer() {
        let pcm = sfx::wav("se_bag_cursor").expect("se_bag_cursor is rendered");
        let samples = decode(pcm).unwrap();
        let mut m = Mixer::default();
        m.play(pcm, 127, 0, 1, 48000);
        while m.active() > 0 {
            m.next_frame();
            assert!(m.frames() < 10 * samples.len() as u64, "must terminate");
        }
        assert!(m.frames() > samples.len() as u64, "48 kHz stretches it");
    }

    /// The device path itself: opening the default output device must never
    /// panic and must always leave a status line — on a machine with no
    /// device that status is `silent: …` (which is what a headless CI box
    /// gets), and a request against it is still recorded and dropped
    /// harmlessly. This is the only test that talks to the OS audio layer.
    #[test]
    fn opening_the_default_device_never_panics() {
        let out = AudioOut::open();
        eprintln!("audio backend: {}", out.status());
        assert!(!out.status().is_empty(), "there is always a status");
        if out.is_live() {
            assert!(out.status().starts_with("cpal default device @"), "{}", out.status());
        } else {
            assert!(out.status().starts_with("silent: "), "{}", out.status());
        }
        // Whatever happened, playing an SE is harmless.
        let played = out.play_id(firered_data::sfx::SE_SELECT, 127, 0);
        assert!(played, "se_select has a render");
    }

    /// Only the rendered ids sound: a silent backend still reports `false`
    /// for an id without a WAV (`SE_SHOP` is logged by the bus but has no
    /// render), and the struct survives having no device at all.
    #[test]
    fn only_the_rendered_ids_reach_the_mixer() {
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: sfx::WAV_RATE,
            status: "silent: test".into(),
            _stream: None,
        };
        assert!(
            !out.play_id(firered_data::sfx::SE_SHOP, 127, 0),
            "SE_SHOP is not one of the rendered SEs"
        );
        assert_eq!(out.active_voices(), 0);
        // se_select runs on SE2, se_door and se_ball_throw on SE1.
        assert!(out.play_id(firered_data::sfx::SE_SELECT, 80, 0), "se_select is rendered");
        assert!(out.play_id(firered_data::sfx::SE_DOOR, 100, 0), "se_door is rendered");
        assert_eq!(out.active_voices(), 2, "two players, two voices");
        assert!(out.play_id(firered_data::sfx::SE_BALL_THROW, 120, 0));
        assert_eq!(
            out.active_voices(),
            2,
            "`MPlayStart` restarts SE1, so the older SE1 voice was cut"
        );
        assert!(!out.is_live());
        assert_eq!(out.status(), "silent: test");
    }
}
