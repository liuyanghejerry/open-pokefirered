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
    /// Stereo sources interleave two samples a frame (the BGM renders do).
    channels: u16,
    /// A music loop rewinds instead of ending.
    looping: bool,
    /// The song id this voice was started for (0 when the caller had none):
    /// `m4aSongNumStop(id)` frees exactly these voices (M556).
    song: u16,
    /// A reversed sample (`PlayCryInternal`'s `reverse`, CRY_MODE_ECHO_START
    /// / CRY_MODE_GROWL_1): the read cursor walks backwards from the end.
    reverse: bool,
    /// A cry's `length`/`release` (frames of output): the voice is held for
    /// `hold` frames, then fades at `release`/256 a frame — the ROM's held
    /// `TIE` note then its `xRELE` (src/m4a_tables.c:259-287).
    hold: u32,
    release: u32,
    age: u32,
    /// A running fade, in output frames: the ROM's `FadeOutBody`
    /// (src/m4a.c:692-762) moves the volume 4 every `speed` game frames, so
    /// the 64-unit scale walks 64 → 60 → … → 0 in **16** steps and a speed-4
    /// fade-out runs `64` frames.
    fade: Option<Fade>,
}

#[derive(Debug, Clone, Copy)]
struct Fade {
    /// Output frames between steps (`speed` scaled to the device rate).
    step: u32,
    /// Output frames left until the next step.
    left: u32,
    /// The ROM's `fadeOV >> FADE_VOL_SHIFT`, 0..64.
    vol: u8,
    up: bool,
}


impl Voice {
    /// Linear-interpolated stereo frame `(left, right)`.
    fn frame(&self) -> (f32, f32) {
        let ch = self.channels.max(1) as usize;
        let base = self.pos as usize * ch;
        let read = |i: usize| -> f32 {
            if i + 1 < self.samples.len() {
                let t = self.pos - self.pos.floor();
                self.samples[i] as f32 * (1.0 - t) + self.samples[i + 1] as f32 * t
            } else {
                self.samples.get(i).copied().unwrap_or(0) as f32
            }
        };
        let l = read(base);
        let r = if ch > 1 { read(base + 1) } else { l };
        (l * self.gain_l, r * self.gain_r)
    }

    /// The voice's own volume multiplier: 1, or the fade's 0..64 scale.
    fn fade_gain(&self) -> f32 {
        self.fade.map(|f| f.vol as f32 / 64.0).unwrap_or(1.0)
    }

    /// One fade tick (called once per output frame). The ROM's `FadeOutBody`
    /// steps the volume *on* the `fadeOI`-th frame of each interval
    /// (`if (--fadeOC != 0) return;`, src/m4a.c:697-700), so sixteen steps
    /// take exactly `16 * step` frames.
    fn tick_fade(&mut self) {
        let Some(f) = &mut self.fade else { return };
        f.left = f.left.saturating_sub(1);
        if f.left > 0 {
            return;
        }
        f.left = f.step;
        // The ROM's own step (`4 << FADE_VOL_SHIFT` of the 64-unit scale,
        // src/m4a.c:707/715): sixteen steps cover the whole range.
        if f.up {
            f.vol = (f.vol + 4).min(64);
            if f.vol == 64 {
                self.fade = None;
            }
        } else {
            f.vol = f.vol.saturating_sub(4);
        }
    }

    /// Whether a finished fade-out should drop this voice (the ROM stops the
    /// tracks and pauses the player: src/m4a.c:715-745).
    fn faded_out(&self) -> bool {
        matches!(self.fade, Some(f) if !f.up && f.vol == 0)
    }
}

/// The voice list the audio callback mixes. Locked for the length of one
/// play/push or one callback, never across a blocking call.
#[derive(Debug)]
pub struct Mixer {
    voices: Vec<Voice>,
    /// Frames mixed since the device opened (the debug server's counter).
    frames: u64,
    /// The BGM's own volume multiplier while a cry plays: `PlayCry_Normal` /
    /// `PlayCry_ByMode` hand `m4aMPlayVolumeControl(&gMPlayInfo_BGM,
    /// TRACKS_ALL, 85)` (85 of 256 ≈ a third) and restore it to 256 when the
    /// cry ends (`Task_DuckBGMForPokemonCry`, src/sound.c:311-345, 547-562).
    bgm_duck: f32,
    /// The ROM's `gPokemonCryBGMDuckingCounter`: two frames pass before the
    /// restore is allowed to check the cry again.
    duck_hold: u32,
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer { voices: Vec::new(), frames: 0, bgm_duck: 1.0, duck_hold: 0 }
    }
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
        source_rate: u32,
        channels: u16,
    ) {
        self.play_voice(pcm, volume, pan, player, device_rate, source_rate, channels, 1.0, false, 0, 0);
    }

    /// The full voice push: `pitch_rate` is an extra playback-rate factor
    /// (cries use it for `SetPokemonCryPitch`), `reverse` plays the sample
    /// backwards, and `hold`/`release` (frames) are the cry's own envelope.
    #[allow(clippy::too_many_arguments)]
    fn play_voice(
        &mut self,
        pcm: &'static [u8],
        volume: u8,
        pan: i8,
        player: u8,
        device_rate: u32,
        source_rate: u32,
        channels: u16,
        pitch_rate: f32,
        reverse: bool,
        hold: u32,
        release: u32,
    ) {
        let Some(samples) = decode(pcm) else { return };
        let (gain_l, gain_r) = gains(volume, pan);
        self.voices.retain(|v| v.player != player);
        let channels = channels.max(1);
        let frames = samples.len() / channels as usize;
        self.voices.push(Voice {
            samples,
            pos: if reverse { frames.saturating_sub(1) as f32 } else { 0.0 },
            step: source_rate as f32 / device_rate.max(1) as f32 * pitch_rate,
            gain_l,
            gain_r,
            player,
            channels,
            looping: false,
            song: 0,
            reverse,
            hold,
            release,
            age: 0,
            fade: None,
        });
    }

    /// Start a BGM loop on player 0 (`PlayBGM` → `m4aSongNumStart` →
    /// `MPlayStart(gMPlayInfo_BGM)`, src/sound.c:568-575, src/m4a.c:107-115):
    /// the player is restarted, so whatever it was playing is cut — the
    /// overworld's map-music change waits for that stop before starting the
    /// next song (`MapMusicMain` case 6, src/sound.c:88-97).
    pub fn play_music(
        &mut self,
        pcm: &'static [u8],
        volume: u8,
        device_rate: u32,
        source_rate: u32,
        channels: u16,
    ) {
        self.play(pcm, volume, 0, BGM_PLAYER, device_rate, source_rate, channels);
        if let Some(v) = self.voices.last_mut() {
            v.looping = true;
        }
    }

    /// A *looping* SE (M556): `PlaySE(SE_LOW_HEALTH)` keeps beeping until the
    /// game stops it — the voice rewinds instead of ending, and remembers the
    /// song id so [`Self::stop_song`] can free it.
    pub fn play_loop(
        &mut self,
        pcm: &'static [u8],
        volume: u8,
        pan: i8,
        player: u8,
        device_rate: u32,
        source_rate: u32,
        channels: u16,
        song: u16,
    ) {
        self.play(pcm, volume, pan, player, device_rate, source_rate, channels);
        if let Some(v) = self.voices.last_mut() {
            v.looping = true;
            v.song = song;
        }
    }

    /// `m4aSongNumStop(id)`: the song's own voices leave the mix. Returns how
    /// many were sounding (0 when the song was not playing — the ROM's call
    /// is a no-op then too).
    pub fn stop_song(&mut self, song: u16) -> usize {
        let before = self.voices.len();
        self.voices.retain(|v| v.song != song || v.song == 0);
        before - self.voices.len()
    }

    /// A cry (M529): the species' sample with `PlayCryInternal`'s
    /// parameters — the mode's pitch (`semis`), volume, held length and
    /// release, plus its chorus as a second, detuned copy
    /// (`SetPokemonCryChorus`, src/m4a.c:1745-1756).
    #[allow(clippy::too_many_arguments)]
    pub fn play_cry(
        &mut self,
        pcm: &'static [u8],
        params: firered_data::cries::CryParams,
        pan: i8,
        semis: f32,
        device_rate: u32,
        source_rate: u32,
    ) {
        // The cry players are a two-voice pool: the oldest is the one
        // `SetPokemonCryTone` steals.
        let cries = self.voices.iter().filter(|v| v.player == CRY_PLAYER).count();
        if cries >= MAX_CRY_VOICES {
            if let Some(pos) = self.voices.iter().position(|v| v.player == CRY_PLAYER) {
                self.voices.remove(pos);
            }
        }
        // The cry ducks the BGM (`PlayCry_Normal`'s volume control call).
        self.bgm_duck = BGM_DUCK;
        self.duck_hold = 2;
        let frames_per_game_frame = device_rate as f32 / 60.0;
        let hold = (params.length as f32 * frames_per_game_frame).round() as u32;
        // `xRELE` is a *rate*: the note's volume falls by `release/256` a
        // frame once the held length runs out, so a big value (225 on the
        // doubles/faint modes) is an almost instant cut and 0 holds until the
        // sample ends (the `CRY_MODE_NORMAL` case: its 140-frame hold is
        // longer than the sample, so the sample itself decides).
        let release = if params.release > 0 {
            (256.0 / params.release as f32).round().max(1.0) as u32
        } else {
            0
        };
        let pitch = 2.0f32.powf(semis / 12.0);
        for chorus in 0..if params.chorus > 0 { 2 } else { 1 } {
            let extra = if chorus == 1 { 2.0f32.powf(params.chorus_semitones() / 12.0) } else { 1.0 };
            self.play_voice(
                pcm,
                params.volume,
                pan,
                CRY_PLAYER,
                device_rate,
                source_rate,
                channels_of(pcm),
                pitch * extra,
                params.reverse,
                hold,
                release,
            );
        }
    }

    /// `m4aMPlayFadeOut` / `m4aMPlayFadeIn` (src/m4a.c:202-230 + the tick in
    /// `FadeOutBody`, :692-762): the BGM's volume moves 4 of its 64 units
    /// every `speed` game frames (`speed` is the ROM's `fadeOI`, so the fade
    /// lasts `16 * speed` frames). It arrives in game frames and is scaled to
    /// the device's frames here; a fade-out drops the voice once it reaches
    /// zero (the ROM stops the tracks and pauses the player).
    pub fn fade_music(&mut self, speed: u8, up: bool, device_rate: u32) {
        let step = ((speed.max(1) as f32) * device_rate as f32 / 60.0).round().max(1.0) as u32;
        for v in self.voices.iter_mut().filter(|v| v.player == BGM_PLAYER) {
            v.fade = Some(Fade { step, left: step, vol: if up { 0 } else { 64 }, up });
        }
    }

    /// One output frame, mixed and clipped to ±1.
    pub fn next_frame(&mut self) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        let duck = self.bgm_duck;
        let mut cries = 0usize;
        self.voices.retain_mut(|v| {
            v.tick_fade();
            if v.player == CRY_PLAYER {
                cries += 1;
            }
            // The cry's own length/release (frames of output): after `hold`
            // the voice fades over `release` and then ends (the ROM's tie +
            // xRELE, src/m4a_tables.c:259-287).
            let mut g = v.fade_gain();
            if v.player == BGM_PLAYER {
                g *= duck;
            }
            if v.hold > 0 || v.release > 0 {
                v.age += 1;
                if v.age > v.hold {
                    let over = v.age - v.hold;
                    if over > v.release {
                        return false;
                    }
                    if v.release > 0 {
                        g *= 1.0 - over as f32 / v.release as f32;
                    }
                }
            }
            let (a, b) = v.frame();
            l += a * g;
            r += b * g;
            let end = v.samples.len() as f32 / v.channels.max(1) as f32;
            if v.reverse {
                v.pos -= v.step;
                if v.pos < 0.0 {
                    return false;
                }
            } else {
                v.pos += v.step;
                if v.pos >= end {
                    if v.looping {
                        v.pos -= end;
                    } else {
                        return false;
                    }
                }
            }
            // A finished fade-out drops the voice (the player is paused).
            !v.faded_out()
        });
        self.frames += 1;
        // `Task_DuckBGMForPokemonCry`: two frames, then restore once the cry
        // is no longer playing.
        if self.bgm_duck < 1.0 {
            if self.duck_hold > 0 {
                self.duck_hold -= 1;
            } else if cries == 0 {
                self.bgm_duck = 1.0;
            }
        }
        (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
    }

    /// The BGM's current duck multiplier (1.0 = untouched); the tests and the
    /// debug surface read it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn bgm_duck(&self) -> f32 {
        self.bgm_duck
    }

    /// Voices still sounding (the tests' observable).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active(&self) -> usize {
        self.voices.len()
    }

    /// Whether a BGM is playing on the BGM player (player 0).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn music_playing(&self) -> bool {
        self.voices.iter().any(|v| v.player == BGM_PLAYER)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn frames(&self) -> u64 {
        self.frames
    }
}

/// The `gMPlayTable` slot music runs on (0 = BGM, `PlayBGM`'s own player).
const BGM_PLAYER: u8 = 0;

/// The slot cries run on: not a `gMPlayTable` row at all, but m4a's own cry
/// players (`gPokemonCryMusicPlayers`) — they never cut the BGM or an SE.
const CRY_PLAYER: u8 = 4;

/// `MAX_POKEMON_CRIES` (`include/gba/m4a_internal.h:377`): two cry voices.
const MAX_CRY_VOICES: usize = 2;

/// `m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 85)` while a cry plays
/// (src/sound.c:319-345): 85 of the 256 scale.
const BGM_DUCK: f32 = 85.0 / 256.0;

/// `volume`/`pan` → per-channel gains: linear panning, the song's `VOL`
/// scale times the module's master.
fn gains(volume: u8, pan: i8) -> (f32, f32) {
    let v = MASTER * (volume.min(127) as f32 / 127.0);
    let p = (pan.clamp(-64, 63) as f32) / 64.0;
    (v * (1.0 - p.max(0.0)), v * (1.0 + p.min(0.0)))
}

/// A WAV payload's channel count (the SEs are mono, the BGM loops stereo and
/// the cries the GBA's own 8-bit mono).
fn channels_of(pcm: &'static [u8]) -> u16 {
    firered_data::sfx::parse_wav(pcm).map(|w| w.channels).unwrap_or(1)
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
    // Only the `data` chunk is audio: at 8-bit the RIFF header would
    // otherwise be decoded as 44 samples of noise, at 16-bit as 22.
    let parsed = firered_data::sfx::parse_wav(pcm);
    let (bits, payload) = match &parsed {
        Some(w) => (w.bits, w.pcm),
        None => (16, pcm),
    };
    if bits == 6 {
        // The BFP middle rung (M798): the WAV's `bits` field is the marker and
        // the payload is `bfp.py`'s blocks, one lane at a time.
        let (channels, frames) = match &parsed {
            Some(w) => (w.channels.max(1) as usize, w.samples as usize),
            None => return None,
        };
        let decoded = firered_data::sfx::decode_bfp(payload, channels, frames);
        let leaked: &'static [i16] = Box::leak(decoded.into_boxed_slice());
        if let Ok(mut cache) = CACHE.lock() {
            cache.push((key, leaked));
        }
        return Some(leaked);
    }
    let mut buf = Vec::with_capacity(payload.len());
    if bits == 8 {
        // The cries are the GBA's own 8-bit unsigned samples: 128 is zero.
        for b in payload.iter() {
            buf.push(((*b as i16) - 128) << 8);
        }
    } else {
        if payload.len() % 2 != 0 {
            return None;
        }
        for c in payload.chunks_exact(2) {
            buf.push(i16::from_le_bytes([c[0], c[1]]));
        }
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
        m.play(pcm, volume, pan, name.player, self.device_rate, sfx::WAV_RATE, 1);
        true
    }

    /// Start a *looping* SE id (M556): the voice rewinds until
    /// [`Self::stop_id`] — `PlaySE(SE_LOW_HEALTH)` keeps beeping
    /// (`HandleLowHpMusicChange`, src/battle_gfx_sfx_util.c:811-832).
    pub fn play_loop_id(&self, id: u16, volume: u8, pan: i8) -> bool {
        let Some(name) = sfx::lookup(id) else { return false };
        let Some(pcm) = sfx::wav(name.label) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.play_loop(pcm, volume, pan, name.player, self.device_rate, sfx::WAV_RATE, 1, id);
        true
    }

    /// `m4aSongNumStop(id)`: the id's voices leave the mix. Whether anything
    /// was sounding is the caller's business (the bus logs it).
    pub fn stop_id(&self, id: u16) -> usize {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).stop_song(id)
    }

    /// Play one `MUS_*` id's rendered loop, if it has one (M528). The loop
    /// replaces whatever the BGM player was playing.
    pub fn play_music_id(&self, id: u16) -> bool {
        let Some(loop_) = sfx::music_for(id) else { return false };
        let Some(pcm) = sfx::music_wav(&loop_.label) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.play_music(
            pcm,
            loop_.volume,
            self.device_rate,
            loop_.rate,
            loop_.channels,
        );
        true
    }

    /// `PlayCry_Normal` / `PlayCry_ByMode` (M529): the species' sample on
    /// one of m4a's *cry* players with the mode's own parameters.
    ///
    /// `MAX_POKEMON_CRIES` is 2 (`include/gba/m4a_internal.h:377`), and
    /// `SetPokemonCryTone` picks a free player — else the one whose clock has
    /// run longest (src/m4a.c:1660-1700) — so at most two cries sound at
    /// once and the oldest is cut when a third arrives. Cries never touch the
    /// BGM or the SE voices: they live on their own players.
    pub fn play_cry_id(&self, cry_id: u16, mode: firered_data::cries::CryMode, pan: i8) -> bool {
        let Some(cry) = firered_data::cries::cry_of_id(cry_id) else { return false };
        let params = mode.params();
        let semis = params.pitch_semitones();
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.play_cry(
            cry.wav,
            params,
            pan,
            semis,
            self.device_rate,
            cry.rate,
        );
        true
    }

    /// `FadeOutBGM(speed)` / `FadeInBGM(speed)` (src/sound.c:301-309): the
    /// music's own volume ramps in quarter steps, one every `speed` game
    /// frames. Only the BGM player fades — SEs keep playing.
    pub fn fade_music(&self, speed: u8, up: bool) {
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.fade_music(speed, up, self.device_rate);
    }

    /// Voices still sounding (tests/debug).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_voices(&self) -> usize {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).active()
    }

    /// The BGM's duck multiplier while a cry plays (tests/debug).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn bgm_duck(&self) -> f32 {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).bgm_duck()
    }

    /// Whether a BGM loop is playing (tests/debug).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn music_playing(&self) -> bool {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).music_playing()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M747 — the 8-bit rungs: a song the size cap made step below the 16-bit
    /// top rung keeps 8 bits at twice the rate, and the decoder reads that
    /// unsigned-byte payload the same way the table does (`(b - 128) << 8`).
    /// Nothing about it is special-cased per song: the WAV header says which.
    #[test]
    fn an_eight_bit_music_asset_decodes_as_the_table_reads_it() {
        let eight_bit = firered_data::sfx::music_loops()
            .iter()
            .find(|m| m.bits == 8)
            .expect("the capped songs are on the 8-bit rungs");
        assert!(
            eight_bit.rate >= 4000,
            "{} is at {} Hz",
            eight_bit.label,
            eight_bit.rate
        );
        let pcm = firered_data::sfx::music_wav(&eight_bit.label).expect("its own asset");
        let decoded = decode(pcm).expect("the decoder takes it");
        let table = firered_data::sfx::parse_wav(pcm).expect("the header parses");
        assert_eq!(table.bits, 8, "the header says how deep it is");
        assert_eq!(
            decoded.len(),
            table.samples as usize * table.channels as usize,
            "one 16-bit sample a frame and channel after decoding"
        );
        // …and a 16-bit one still decodes by the straight read (a cry is the
        // 8-bit path's other user, the BGM at the top rung is this one).
        let sixteen_bit = firered_data::sfx::music_loops()
            .iter()
            .find(|m| m.bits == 16)
            .expect("the top rung is 16-bit");
        let pcm = firered_data::sfx::music_wav(&sixteen_bit.label).expect("its own asset");
        let decoded = decode(pcm).expect("the decoder takes it");
        assert_eq!(
            decoded.len(),
            firered_data::sfx::parse_wav(pcm).unwrap().samples as usize * 2
        );
    }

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
        m.play(pcm, 127, 0, 2, sfx::WAV_RATE, sfx::WAV_RATE, 1);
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
        m.play(pcm, 127, 0, 1, 48000, sfx::WAV_RATE, 1);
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
    /// for an id without a WAV (the bank still has unrendered ids), and the
    /// struct survives having no device at all.
    #[test]
    fn only_the_rendered_ids_reach_the_mixer() {
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: sfx::WAV_RATE,
            status: "silent: test".into(),
            _stream: None,
        };
        // M573 rendered the bank complete, so the id without a sample is one
        // past the bank (`SE_COUNT` is the music bank's first id).
        let unrendered = firered_data::sfx::SE_COUNT;
        assert!(firered_data::sfx::se_for(unrendered).is_none());
        assert!(
            !out.play_id(unrendered, 127, 0),
            "{} has no sample",
            firered_data::sfx::name_of(unrendered)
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

    /// A rendered BGM id starts a *looping* voice on the BGM player: it is
    /// still sounding after its own length, and a second `PlayBGM` replaces
    /// it (`MPlayStart` restarts the player).
    #[test]
    fn a_music_request_loops_on_the_bgm_player() {
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: sfx::WAV_RATE,
            status: "silent: test".into(),
            _stream: None,
        };
        // M573 rendered the last song in the table, so the unrendered case is
        // an id outside it; the credits themselves start a voice now.
        assert!(!out.play_music_id(0xFFFE), "0xFFFE is not a song");
        assert!(!out.music_playing());
        assert!(
            out.play_music_id(firered_data::sfx::MUS_CREDITS),
            "the credits rendered (a 249 s loop)"
        );
        // M555 rendered the title theme, so it starts a voice like any other.
        assert!(out.play_music_id(firered_data::sfx::MUS_TITLE), "mus_title is rendered");
        assert!(out.music_playing());
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET), "mus_pallet is rendered");
        assert!(out.music_playing());
        assert_eq!(out.active_voices(), 1);

        let frames = sfx::music_for(firered_data::sfx::MUS_PALLET).unwrap().frames;
        let mut m = out.mixer.lock().unwrap();
        let mut peak = 0.0f32;
        // Play well past the loop's own length: it must still be sounding.
        for _ in 0..(frames + 5_000) {
            let (l, r) = m.next_frame();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.01, "the loop sounded: {peak}");
        assert!(m.music_playing(), "and it is still going past its length");

        // A different song replaces the BGM voice (still exactly one voice).
        drop(m);
        assert!(out.play_music_id(firered_data::sfx::MUS_VS_WILD));
        assert_eq!(out.active_voices(), 1, "the BGM player was restarted");
        assert!(out.music_playing());
    }

    /// M529: a cry plays the species' own sample with the mode's pitch (the
    /// sample lasts longer when the pitch is lower), and `CRY_MODE_DOUBLES`'
    /// short `length` cuts it (`PlayCryInternal`'s length = held frames,
    /// src/sound.c:396-402).
    #[test]
    fn a_cry_plays_with_its_modes_pitch_and_length() {
        use firered_data::cries::{cry_of_id, CryMode};
        // Device rate == the sample rate, so one output frame is one sample
        // and the numbers below are the sample's own.
        let cry = cry_of_id(firered_data::cries::cry("BULBASAUR").unwrap().cry_id).unwrap();
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: cry.rate,
            status: "silent: test".into(),
            _stream: None,
        };
        let frames = |mode: CryMode| -> u64 {
            let mut m = out.mixer.lock().unwrap();
            let held = m.frames();
            m.play_cry(
                cry.wav,
                mode.params(),
                0,
                mode.params().pitch_semitones(),
                cry.rate,
                cry.rate,
            );
            while m.frames() - held < 40_000 && m.active() > 0 {
                m.next_frame();
            }
            m.frames() - held
        };
        let normal = frames(CryMode::Normal);
        // NORMAL's 140-frame hold is longer than the sample (0.78 s), so the
        // sample itself decides: one frame per sample.
        assert!(
            (normal as i64 - cry.frames as i64).abs() < 8,
            "normal {normal} vs sample {}",
            cry.frames
        );
        // DOUBLES holds for 20 game frames = 20 * rate/60 samples.
        let doubles = frames(CryMode::Doubles);
        let expect = 20 * cry.rate as u64 / 60;
        assert!(
            (doubles as i64 - expect as i64).abs() < 200,
            "doubles {doubles} vs {expect}"
        );
        // FAINT is ~3.19 semitones down: the same sample lasts longer.
        let faint = frames(CryMode::Faint);
        assert!(faint > normal, "faint {faint} vs normal {normal}");
        let ratio = faint as f32 / normal as f32;
        let want = 2.0f32.powf(3.1875 / 12.0);
        assert!((ratio - want).abs() < 0.02, "faint ratio {ratio} vs {want}");

        // `reverse` (`CRY_MODE_ECHO_START`): the first frame is the sample's
        // last value (8-bit unsigned flipped into a voice).
        let mut m = out.mixer.lock().unwrap();
        m.play_cry(cry.wav, CryMode::EchoStart.params(), 0, 0.0, cry.rate, cry.rate);
        let (l, _) = m.next_frame();
        let last = cry.wav[cry.wav.len() - 1] as f32 - 128.0;
        assert!(l.signum() == last.signum(), "reversed sample: {l} vs {last}");
    }

    /// M554: a cry ducks the BGM to 85/256 (`PlayCry_Normal`'s
    /// `m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 85)`) and
    /// `Task_DuckBGMForPokemonCry` restores it once the cry is done.
    #[test]
    fn a_cry_ducks_the_bgm_and_restores_it() {
        use firered_data::cries::CryMode;
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: firered_data::cries::cry("BULBASAUR").unwrap().rate,
            status: "silent: test".into(),
            _stream: None,
        };
        assert_eq!(out.bgm_duck(), 1.0, "nothing playing: no duck");
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));
        assert_eq!(out.bgm_duck(), 1.0, "music alone does not duck itself");

        let cry = firered_data::cries::cry("BULBASAUR").unwrap();
        assert!(out.play_cry_id(cry.cry_id, CryMode::Normal, 0));
        assert!(
            (out.bgm_duck() - 85.0 / 256.0).abs() < 1e-6,
            "ducked to {}",
            out.bgm_duck()
        );

        // The duck holds while the cry sounds and comes back after it ends.
        {
            let mut m = out.mixer.lock().unwrap();
            for _ in 0..10 {
                m.next_frame();
            }
        }
        assert!(out.bgm_duck() < 0.5, "still ducked mid-cry");
        let mut m = out.mixer.lock().unwrap();
        while m.active() > 1 {
            m.next_frame();
        }
        drop(m);
        for _ in 0..4 {
            let mut m = out.mixer.lock().unwrap();
            m.next_frame();
        }
        assert_eq!(out.bgm_duck(), 1.0, "restored once the cry finished");

        // …and the duck is really applied to the mix: the same song, one
        // mixer ducked, the other not — every sample of the first frame comes
        // out at 85/256.
        let fresh = || AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: firered_data::cries::cry("BULBASAUR").unwrap().rate,
            status: "silent: test".into(),
            _stream: None,
        };
        let (plain, ducked) = (fresh(), fresh());
        assert!(plain.play_music_id(firered_data::sfx::MUS_PALLET));
        assert!(ducked.play_music_id(firered_data::sfx::MUS_PALLET));
        {
            // Held so the automatic restore (no cry voice is playing here)
            // does not undo it before the comparison.
            let mut m = ducked.mixer.lock().unwrap();
            m.bgm_duck = 85.0 / 256.0;
            m.duck_hold = u32::MAX;
        }
        // Frame by frame until the left channel is in an unclipped stretch
        // (the loud ones saturate at ±1 and hide the ratio — this song's right
        // channel sits at the ceiling for most of its loop), then the ducked
        // mixer's left channel must be exactly 85/256 of the plain one, and
        // its right channel no louder.
        let mut checked = None;
        let mut plain_m = plain.mixer.lock().unwrap();
        let mut ducked_m = ducked.mixer.lock().unwrap();
        for _ in 0..400_000 {
            let (pl, pr) = plain_m.next_frame();
            let (dl, dr) = ducked_m.next_frame();
            if pl.abs() > 1e-3 && pl.abs() < 0.9 && dl.abs() < 0.9 {
                checked = Some(((pl, pr), (dl, dr)));
                break;
            }
        }
        drop(plain_m);
        drop(ducked_m);
        let ((pl, pr), (dl, dr)) = checked.expect("an unclipped frame to compare");
        assert!((dl - pl * 85.0 / 256.0).abs() < 1e-6, "{dl} vs {pl}");
        assert!(dr.abs() <= pr.abs() + 1e-6, "{dr} vs {pr}");
    }

    /// M556: a looping SE keeps sounding past the end of its own file (the
    /// voice rewinds — `PlaySE(SE_LOW_HEALTH)` beeps until
    /// `m4aSongNumStop`), and the stop takes it out of the mix.
    #[test]
    fn a_looping_se_rewinds_until_stopped() {
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: sfx::WAV_RATE,
            status: "silent: test".into(),
            _stream: None,
        };
        let id = firered_data::sfx::SE_LOW_HEALTH;
        assert!(out.play_loop_id(id, 100, 0), "the beep is rendered");
        assert_eq!(out.active_voices(), 1);
        let frames = firered_data::sfx::se_for(id).unwrap().samples;
        // Well past the file's own length: still sounding, and still loud —
        // a one-shot voice would have ended long ago.
        let mut peak = 0.0f32;
        {
            let mut m = out.mixer.lock().unwrap();
            for _ in 0..(frames * 3 + 1_000) {
                let (l, r) = m.next_frame();
                peak = peak.max(l.abs()).max(r.abs());
            }
        }
        assert!(out.active_voices() >= 1, "the loop is still up");
        assert!(peak > 0.01, "and audible: {peak}");

        // `m4aSongNumStop(id)` frees it (and reports that it did).
        assert_eq!(out.stop_id(id), 1, "one voice was cut");
        assert_eq!(out.active_voices(), 0, "gone");
        assert_eq!(out.stop_id(id), 0, "stopping again cuts nothing");
    }

    /// `FadeOutBGM(4)` / `FadeInBGM(4)`: the volume moves 4 of its 64 units
    /// every `speed` *game* frames (src/m4a.c:707/715, `FadeOutBody`
    /// :692-762), so a speed-4 fade takes **16 steps × 4 frames = 64 frames**
    /// and the voice is gone once it lands at zero; a fade-in brings it back
    /// up over the same 16 steps.
    #[test]
    fn music_fades_walk_the_volume_in_sixteen_steps() {
        let rate = 48_000; // the fade must be speed * rate/60 device frames
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: rate,
            status: "silent: test".into(),
            _stream: None,
        };
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));
        let step = rate / 60 * 4; // speed 4 in device frames
        out.fade_music(4, false);
        {
            let mut m = out.mixer.lock().unwrap();
            for _ in 0..step * 8 {
                m.next_frame();
            }
        }
        assert!(out.music_playing(), "halfway down the fade: still playing");
        {
            let mut m = out.mixer.lock().unwrap();
            for _ in 0..step * 8 {
                m.next_frame();
            }
        }
        assert!(!out.music_playing(), "16 steps empty the 64-unit volume");

        // …and a fade-in from nothing ramps back up (the ROM's FadeInBGM
        // unmutes a player that still has its tracks).
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));
        out.fade_music(4, true);
        assert!(out.music_playing());
        let mut m = out.mixer.lock().unwrap();
        let mut loudest = 0.0f32;
        for _ in 0..step * 17 {
            let (l, _) = m.next_frame();
            loudest = loudest.max(l.abs());
        }
        assert!(loudest > 0.01, "the fade-in played: {loudest}");
    }
}
