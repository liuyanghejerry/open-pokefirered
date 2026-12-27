//! Portable PCM mixing (`audio-mixer`) and optional cpal output (`audio`).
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

fn decode_bfp_lane_block(payload: &[u8], block_offset: usize) -> [i16; 16] {
    let mut out = [0i16; 16];
    if block_offset >= payload.len() {
        return out;
    }
    let e = (payload[block_offset] & 0x0F) as i32;
    let mut pos = block_offset + 1;
    let mut idx = 0usize;
    let mut pending: u32 = 0;
    let mut bits = 0usize;
    while idx < 16 && pos < payload.len() {
        pending = (pending << 8) | payload[pos] as u32;
        pos += 1;
        bits += 8;
        while bits >= 6 && idx < 16 {
            bits -= 6;
            let raw = (pending >> bits) & 0x3F;
            let mut q = raw as i32;
            if q > 31 {
                q -= 64;
            }
            out[idx] = (q << e).clamp(-32768, 32767) as i16;
            idx += 1;
        }
    }
    out
}

#[derive(Debug, Clone)]
enum VoiceSamples {
    Pcm16Le(&'static [u8]),
    Pcm8U(&'static [u8]),
    Bfp6 {
        payload: &'static [u8],
        #[cfg(feature = "split-bgm")]
        continuation: Option<&'static firered_data::split_music::Continuation>,
        frames: usize,
        channels: u8,
        cached_block: u32,
        cache: [[i16; 2]; 17],
    },
    Owned(Arc<[i16]>),
}

impl VoiceSamples {
    fn from_static_wav(pcm: &'static [u8]) -> Option<Self> {
        let parsed = firered_data::sfx::parse_wav(pcm);
        let (bits, payload) = match &parsed {
            Some(w) => (w.bits, w.pcm),
            None => (16, pcm),
        };
        if bits == 6 {
            let w = parsed?;
            let channels = w.channels.clamp(1, 2) as u8;
            let frames = w.samples as usize;
            return Some(Self::Bfp6 {
                payload,
                #[cfg(feature = "split-bgm")]
                continuation: firered_data::split_music::continuation(pcm),
                frames,
                channels,
                cached_block: u32::MAX,
                cache: [[0; 2]; 17],
            });
        }
        if bits == 8 {
            return Some(Self::Pcm8U(payload));
        }
        if payload.len() % 2 != 0 {
            return None;
        }
        Some(Self::Pcm16Le(payload))
    }

    // Replace only the samples, retaining the fractional cursor, loop point,
    // fade and player. If the host is late, hold this voice where interpolation
    // would first need an unavailable sample. Other players keep running.
    #[cfg(feature = "split-bgm")]
    fn waiting_for_music(&mut self, pos: f64) -> bool {
        let Self::Bfp6 { frames, continuation: Some(tail), .. } = self else {
            return false;
        };
        if let Some(full) = tail.full() {
            *self = Self::from_static_wav(full).expect("validated BFP music");
            return false;
        }
        pos as usize + 1 >= *frames
    }

    #[inline]
    fn sample_len(&self) -> usize {
        match self {
            Self::Pcm16Le(bytes) => bytes.len() / 2,
            Self::Pcm8U(bytes) => bytes.len(),
            Self::Bfp6 {
                frames, channels, ..
            } => *frames * (*channels as usize),
            Self::Owned(v) => v.len(),
        }
    }

    #[inline]
    fn sample_at(&mut self, i: usize) -> Option<i16> {
        match self {
            Self::Pcm16Le(bytes) => {
                let b = bytes.get(i * 2..i * 2 + 2)?;
                Some(i16::from_le_bytes([b[0], b[1]]))
            }
            Self::Pcm8U(bytes) => {
                let &b = bytes.get(i)?;
                Some(((b as i16) - 128) << 8)
            }
            Self::Bfp6 {
                payload,
                frames,
                channels,
                cached_block,
                cache,
                ..
            } => {
                let ch = (*channels).max(1) as usize;
                let frame_idx = i / ch;
                if frame_idx >= *frames {
                    return None;
                }
                let lane = (i % ch).min(1);
                if *cached_block != u32::MAX {
                    let start_frame = (*cached_block as usize) * 16;
                    if frame_idx >= start_frame && frame_idx <= start_frame + 16 {
                        return Some(cache[frame_idx - start_frame][lane]);
                    }
                }
                let b = frame_idx / 16;
                *cache = [[0; 2]; 17];
                for c in 0..ch.min(2) {
                    let decoded = decode_bfp_lane_block(payload, (b * ch + c) * 13);
                    for s in 0..16 {
                        if b * 16 + s < *frames {
                            cache[s][c] = decoded[s];
                        }
                    }
                    if (b + 1) * 16 < *frames {
                        let next_decoded = decode_bfp_lane_block(payload, ((b + 1) * ch + c) * 13);
                        cache[16][c] = next_decoded[0];
                    }
                }
                *cached_block = b as u32;
                Some(cache[frame_idx - b * 16][lane])
            }
            Self::Owned(v) => v.get(i).copied(),
        }
    }
}

/// One sounding SE: the decoded PCM, a read cursor and its gains.
#[derive(Debug, Clone)]
struct Voice {
    /// The WAV's 16-bit mono samples.
    samples: VoiceSamples,
    /// Keep sub-sample precision even minutes into an upsampled music loop.
    /// Rounding each advance to f32 changes pitch as the cursor grows.
    pos: f64,
    /// Source samples per output frame.
    step: f64,
    gain_l: f32,
    gain_r: f32,
    /// The `gMPlayTable` player this voice runs on: `MPlayStart` restarts a
    /// player, so starting a new SE on the same slot cuts the previous one
    /// (a dropped request never gets here at all — the bus gated it).
    player: u8,
    /// Cry track 0 is the primary channel that IsPokemonCryPlaying checks.
    cry_track: u8,
    /// Stereo sources interleave two samples a frame (the BGM renders do).
    channels: u16,
    /// A music loop rewinds instead of ending.
    looping: bool,
    /// The sample a music loop rewinds to (`assets/bgm/index.json`'s
    /// `loop_start_frame`, M1056): the ROM's `GOTO`/`PATT` target — the
    /// intro's own frames since M1071, and 0 for the songs whose `[` sits at
    /// tick 0 (their file is the bare loop). Only read while
    /// [`Self::looping`].
    loop_start: u32,
    /// The song id this voice was started for (0 when the caller had none):
    /// `m4aSongNumStop(id)` frees exactly these voices (M556).
    song: u16,
    /// A reversed sample (`PlayCryInternal`'s `reverse`, CRY_MODE_ECHO_START
    /// / CRY_MODE_GROWL_1): the read cursor walks backwards from the end.
    reverse: bool,
    /// Cry note release follows m4a's 8-bit multiplicative envelope at 60Hz.
    cry_envelope: Option<CryEnvelope>,
    /// Script-created channels start at the following SoundMain tick.
    start_at: u64,
    /// Primary/chorus link lifetime is independent of an audible release tail.
    cry_link_until: Option<u64>,
    /// A running fade, in output frames: the ROM's `FadeOutBody`
    /// (src/m4a.c:692-762) moves the volume 4 every `speed` game frames, so
    /// the 64-unit scale walks 64 → 60 → … → 0 in **16** steps and a speed-4
    /// fade-out runs `64` frames.
    fade: Option<Fade>,
}

#[derive(Debug, Clone, Copy)]
struct CryEnvelope {
    length: u16,
    release: u8,
    volume: u8,
    clock: u64,
    ticks: u64,
    rate: u32,
}
impl CryEnvelope {
    fn linked(&self) -> bool { self.ticks < u64::from(self.length) }
    fn release_now(&mut self) {
        if self.linked() {
            self.length = 0;
            self.volume = ((u16::from(self.volume) * u16::from(self.release)) >> 8) as u8;
        }
    }
    fn new(length: u16, release: u8, rate: u32) -> Self {
        Self { length, release, volume: if length == 0 { 0 } else { 255 }, clock: 0, ticks: 0, rate: rate.max(1) }
    }
    fn next_gain(&mut self) -> Option<f32> {
        if self.volume == 0 { return None; }
        let gain = f32::from(self.volume) / 255.0;
        self.clock += 60;
        while self.clock >= u64::from(self.rate) {
            self.clock -= u64::from(self.rate);
            self.ticks += 1;
            if self.ticks >= u64::from(self.length) {
                // SoundMain's STOP branch: r5 = (r5 * release) >> 8.
                // Cry tracks have no pseudo echo, so zero frees the channel.
                self.volume = ((u16::from(self.volume) * u16::from(self.release)) >> 8) as u8;
            }
        }
        Some(gain)
    }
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
    fn cry_linked(&self, now: u64) -> bool {
        self.cry_link_until.map_or_else(
            || self.cry_envelope.as_ref().is_some_and(CryEnvelope::linked),
            |end| now < end,
        )
    }
    /// Linear-interpolated stereo frame `(left, right)`.
    fn frame(&mut self) -> (f32, f32) {
        let ch = self.channels.max(1) as usize;
        let len = self.samples.sample_len();
        let base = self.pos as usize * ch;
        let t = self.pos.fract() as f32;
        let read_sample = |samples: &mut VoiceSamples, i: usize| -> f32 {
            if i + ch < len {
                let s0 = samples.sample_at(i).unwrap_or(0) as f32;
                let s1 = samples.sample_at(i + ch).unwrap_or(0) as f32;
                s0 * (1.0 - t) + s1 * t
            } else {
                samples.sample_at(i).unwrap_or(0) as f32
            }
        };
        let l = read_sample(&mut self.samples, base) / 32768.0;
        let r = if ch > 1 {
            read_sample(&mut self.samples, base + 1) / 32768.0
        } else {
            l
        };
        (l * self.gain_l, r * self.gain_r)
    }

    /// Output frame scaled for STEREO vs MONO (`SetPokemonCryStereo`, m4a.c:1758):
    /// in MONO mode, GBA `SOUNDCNT_H` mixes `0.5 * (volML + volMR) = 0.5 * vol`
    /// identically for all pan values (`-64..=63`), preserving full mono SE/cry
    /// amplitude instead of attenuating hard-panned voices by -6 dB, while still
    /// downmixing 2-channel stereo music via `(L + R) * 0.5`.
    fn frame_for_output(&mut self, stereo: bool) -> (f32, f32) {
        if stereo {
            return self.frame();
        }
        let ch = self.channels.max(1) as usize;
        let len = self.samples.sample_len();
        let base = self.pos as usize * ch;
        let t = self.pos.fract() as f32;
        let read_sample = |samples: &mut VoiceSamples, i: usize| -> f32 {
            if i + ch < len {
                let s0 = samples.sample_at(i).unwrap_or(0) as f32;
                let s1 = samples.sample_at(i + ch).unwrap_or(0) as f32;
                s0 * (1.0 - t) + s1 * t
            } else {
                samples.sample_at(i).unwrap_or(0) as f32
            }
        };
        let l = read_sample(&mut self.samples, base) / 32768.0;
        let r = if ch > 1 {
            read_sample(&mut self.samples, base + 1) / 32768.0
        } else {
            l
        };
        let gain = self.gain_l.max(self.gain_r);
        (l * gain, r * gain)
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
        if f.step == 0 { return; }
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
    pub stereo: bool,
    voices: Vec<Voice>,
    /// Frames mixed since the device opened (the debug server's counter).
    frames: u64,
    /// The BGM's own volume multiplier while a cry plays: `PlayCry_Normal` /
    /// `PlayCry_ByMode` hand `m4aMPlayVolumeControl(&gMPlayInfo_BGM,
    /// TRACKS_ALL, 85)` (85 of 256 ≈ a third) and restore it to 256 when the
    /// cry ends (`Task_DuckBGMForPokemonCry`, src/sound.c:311-345, 547-562).
    bgm_duck: f32,
    /// Volume control may be overwritten by HELP/Pokédex without creating or
    /// destroying Task_DuckBGMForPokemonCry.
    duck_task_active: bool,
    tasks_suspended: bool,
    /// The ROM's `gPokemonCryBGMDuckingCounter`: two frames pass before the
    /// restore is allowed to check the cry again.
    duck_hold: u32,
    /// Device samples accumulated toward the next 60 Hz ducking task tick.
    duck_clock: u64,
    duck_rate: u32,
    parked_music: Vec<Voice>,
    music_paused: bool,
    fanfare_left: Option<u64>,
    cry_players: [CryClock; MAX_CRY_PLAYERS],
    latest_cry_player: Option<u8>,
    cry_clear_at: [Option<u64>; MAX_CRY_PLAYERS],
}

#[derive(Debug, Clone, Copy, Default)]
struct CryClock {
    started: u64,
    length: u16,
    rate: u32,
    primary_until: Option<u64>,
}
impl CryClock {
    fn ticks(&self, now: u64) -> u64 {
        let rate = u64::from(self.rate.max(1));
        (now * 60 / rate).saturating_sub(self.started * 60 / rate)
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer { stereo: true, voices: Vec::new(), frames: 0, bgm_duck: 1.0, duck_task_active: false, tasks_suspended: false, duck_hold: 0, duck_clock: 0, duck_rate: 1, parked_music: Vec::new(), music_paused: false, fanfare_left: None, cry_players: [CryClock::default(); MAX_CRY_PLAYERS], latest_cry_player: None, cry_clear_at: [None; MAX_CRY_PLAYERS] }
    }
}

impl Mixer {
    /// One shared SoundMain grid. Rounding a fresh interval at each command
    /// loses the fractional device sample carried by earlier game ticks.
    fn next_sound_tick(&self, device_rate: u32) -> u64 {
        let rate = u64::from(device_rate.max(1));
        ((self.frames * 60 / rate + 1) * rate).div_ceil(60)
    }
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
        self.play_voice(pcm, volume, pan, player, device_rate, source_rate, channels, 1.0, false, None);
    }

    /// The full voice push: `pitch_rate` is an extra playback-rate factor
    /// (cries use it for `SetPokemonCryPitch`), `reverse` plays the sample
    /// backwards, and `cry_envelope` controls the cry note's release.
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
        cry_envelope: Option<CryEnvelope>,
    ) {
        let Some(samples) = VoiceSamples::from_static_wav(pcm) else { return };
        self.play_voice_samples(samples,volume,pan,player,device_rate,source_rate,channels,pitch_rate,reverse,cry_envelope);
    }

    #[allow(clippy::too_many_arguments)]
    fn play_voice_samples(&mut self,samples:VoiceSamples,volume:u8,pan:i8,player:u8,device_rate:u32,source_rate:u32,channels:u16,pitch_rate:f32,reverse:bool,cry_envelope:Option<CryEnvelope>){
        let (gain_l, gain_r) = gains(volume, pan);
        // Cry tracks share a player; their caller replaces that player once
        // before pushing both tracks. Song-table players still replace here.
        if !is_cry_player(player) { self.voices.retain(|v| v.player != player); }
        let channels = channels.max(1);
        let frames = samples.sample_len() / channels as usize;
        self.voices.push(Voice {
            samples,
            pos: if reverse { frames.saturating_sub(1) as f64 } else { 0.0 },
            step: f64::from(source_rate) / f64::from(device_rate.max(1)) * f64::from(pitch_rate),
            gain_l,
            gain_r,
            player,
            cry_track: 0,
            channels,
            looping: false,
            loop_start: 0,
            song: 0,
            reverse,
            cry_envelope,
            start_at: self.frames,
            cry_link_until: None,
            fade: None,
        });
    }

    /// Start a BGM loop on player 0 (`PlayBGM` → `m4aSongNumStart` →
    /// `MPlayStart(gMPlayInfo_BGM)`, src/sound.c:568-575, src/m4a.c:107-115):
    /// the player is restarted, so whatever it was playing is cut — the
    /// overworld's map-music change waits for that stop before starting the
    /// next song (`MapMusicMain` case 6, src/sound.c:88-97).
    ///
    /// `loop_start` is the sample the voice rewinds to at the end of the file
    /// (M1056) — the index's `loop_start_frame`, which is where the sequence's
    /// `[` marker (`PATT`/`GOTO`) sits inside the render.
    pub fn play_music(
        &mut self,
        pcm: &'static [u8],
        volume: u8,
        device_rate: u32,
        source_rate: u32,
        channels: u16,
        loop_start: u32,
    ) {
        // A new map/song replaces the parked background too; a pending
        // fanfare must never restore the previous map's music afterwards.
        self.parked_music.clear();
        self.music_paused = false;
        self.play(pcm, volume, 0, BGM_PLAYER, device_rate, source_rate, channels);
        if let Some(v) = self.voices.last_mut() {
            v.looping = true;
            v.loop_start = loop_start;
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
        self.play_cry_with_ducking(pcm, params, pan, semis, device_rate, source_rate, true);
    }

    #[allow(clippy::too_many_arguments)]
    fn play_cry_with_ducking(
        &mut self,
        pcm: &'static [u8],
        params: firered_data::cries::CryParams,
        pan: i8,
        semis: f32,
        device_rate: u32,
        source_rate: u32,
        duck: bool,
    ) {
        let Some(samples) = VoiceSamples::from_static_wav(pcm) else { return; };
        self.play_cry_samples(samples, channels_of(pcm), params, pan, semis, device_rate, source_rate, duck);
    }

    fn play_cry_view(&mut self, clip: firered_data::cries::CryView<'_>, mode: firered_data::cries::CryMode, pan: i8, device_rate: u32) -> bool {
        let Some(wav) = firered_data::sfx::parse_wav(clip.wav) else { return false; };
        if wav.bits != 16 || wav.channels != 1 || wav.pcm.len() % 2 != 0 { return false; }
        let samples: Arc<[i16]> = wav.pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        let params = mode.params();
        self.play_cry_samples(VoiceSamples::Owned(samples), 1, params, pan, params.pitch_semitones(), device_rate, clip.rate, mode != firered_data::cries::CryMode::Doubles);
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn play_cry_samples(&mut self, samples: VoiceSamples, channels: u16, params: firered_data::cries::CryParams, pan: i8, semis: f32, device_rate: u32, source_rate: u32, duck: bool) {
        // SetPokemonCryTone scans the first track of each of two players.
        // A finished sample does not free a still-running sequence. A free
        // primary track frees its player; detached release channels survive.
        let free = (0..MAX_CRY_PLAYERS).find(|&slot| {
            (self.cry_players[slot].rate == 0 || self.cry_players[slot].ticks(self.frames) > u64::from(self.cry_players[slot].length))
                && !self.cry_primary_playing(CRY_PLAYER + slot as u8)
        });
        let slot = free.unwrap_or_else(|| {
            let clock = |slot: usize| self.cry_players[slot].ticks(self.frames)
                .min(u64::from(self.cry_players[slot].length) + 2);
            // Native uses a strict greater-than comparison; tied clocks take 0.
            if clock(1) > clock(0) { 1 } else { 0 }
        });
        let player = CRY_PLAYER + slot as u8;
        let now = self.frames;
        self.voices.retain(|v| v.player != player || !v.cry_linked(now));
        self.cry_clear_at[slot] = None;
        self.cry_players[slot] = CryClock { started: self.frames, length: params.length, rate: device_rate, primary_until: None };
        self.latest_cry_player = Some(player);
        // The cry ducks the BGM (`PlayCry_Normal`'s volume control call).
        // PlayCry_ByMode exempts only CRY_MODE_DOUBLES (not WEAK_DOUBLES).
        // An existing task keeps its tick phase when another cry resets the
        // counter; creating a new task starts a fresh game-frame interval.
        if duck {
            if !self.duck_task_active { self.duck_clock = 0; }
            self.duck_task_active = true;
            self.bgm_duck = BGM_DUCK;
            self.duck_hold = 2;
            self.duck_rate = device_rate.max(1);
        }
        let pitch = 2.0f32.powf(semis / 12.0);
        for chorus in 0..if params.chorus > 0 { 2 } else { 1 } {
            let extra = if chorus == 1 { 2.0f32.powf(params.chorus_semitones() / 12.0) } else { 1.0 };
            self.play_voice_samples(
                samples.clone(),
                params.volume,
                pan,
                player,
                device_rate,
                source_rate,
                channels,
                pitch * extra,
                params.reverse,
                Some(CryEnvelope::new(params.length, params.release, device_rate)),
            );
            if let Some(voice) = self.voices.last_mut() { voice.cry_track = chorus; }
        }
    }

    /// `m4aMPlayFadeOut` / `m4aMPlayFadeIn` (src/m4a.c:202-230 + the tick in
    /// `FadeOutBody`, :692-762): the BGM's volume moves 4 of its 64 units
    /// every `speed` game frames (`speed` is the ROM's `fadeOI`, so the fade
    /// lasts `16 * speed` frames). It arrives in game frames and is scaled to
    /// the device's frames here; a fade-out drops the voice once it reaches
    /// zero (the ROM stops the tracks and pauses the player).
    pub fn fade_music(&mut self, speed: u8, up: bool, device_rate: u32) {
        // Native fadeOI=0 disables FadeOutBody. Track volX retains the
        // previous applied gain; resetting fadeOV does not rewrite volX.
        if speed == 0 && !up {
            for v in self.voices.iter_mut().chain(self.parked_music.iter_mut()).filter(|v| v.player == BGM_PLAYER) {
                if let Some(f) = &mut v.fade { f.step = 0; f.left = 0; }
            }
            return;
        }
        let step = if speed==0 {0}else{((speed as f32) * device_rate as f32 / 60.0).round().max(1.0) as u32};
        for v in self.voices.iter_mut().chain(self.parked_music.iter_mut()).filter(|v| v.player == BGM_PLAYER) {
            v.fade = Some(Fade { step, left: step, vol: if up { 0 } else { 64 }, up });
        }
    }

    fn park_music(&mut self) {
        let mut keep = Vec::new();
        for voice in self.voices.drain(..) {
            if voice.player == BGM_PLAYER { self.parked_music.push(voice); }
            else { keep.push(voice); }
        }
        self.voices = keep;
    }
    fn restore_music(&mut self) {
        if !self.music_paused {
            self.voices.append(&mut self.parked_music);
        }
    }

    /// Receive only requests which the sound bus's m4a priority gate accepted.
    /// Both cpal and Web Audio use this same asset/PCM dispatch.
    pub fn command(&mut self, command: crate::sfx::AudioCommand, device_rate: u32) -> bool {
        use crate::sfx::{AudioCommand, SfxSource};
        let req = match command {
            AudioCommand::PreviewMusic { samples, rate, channels, volume, loop_start, id } => {
                self.parked_music.clear(); self.music_paused = false;
                self.play_voice_samples(VoiceSamples::Owned(samples), volume, 0, BGM_PLAYER, device_rate, rate, channels, 1.0, false, None);
                if let Some(voice) = self.voices.last_mut() { voice.looping = true; voice.loop_start = loop_start; voice.song = id; }
                return true;
            }
            AudioCommand::PreviewSound { samples, rate, volume, pan, id } => {
                self.play_voice_samples(VoiceSamples::Owned(samples), volume, pan, 1, device_rate, rate, 1, 1.0, false, None);
                if let Some(voice) = self.voices.last_mut() { voice.song = id; }
                return true;
            }
            AudioCommand::PreviewCry { samples, rate, params, pan, duck } => {
                let cry_frames = samples.len() as u32;
                let was_duck_active = self.duck_task_active;
                self.play_cry_samples(VoiceSamples::Owned(samples), 1, params, pan, params.pitch_semitones(), device_rate, rate, duck);
                let player = self.latest_cry_player.unwrap();
                let view = firered_data::cries::CryView {
                    species: "",
                    cry_id: 0,
                    rate,
                    frames: cry_frames,
                    wav: &[],
                    cache_key: None,
                };
                for voice in self.voices.iter_mut().filter(|v| v.player == player && v.start_at == self.frames) {
                    let hz = if voice.cry_track == 0 { params.native_frequency(rate) }
                        else { params.native_chorus_frequency(rate) };
                    voice.step = f64::from(hz) / f64::from(device_rate.max(1));
                }
                let dev_rate = u64::from(device_rate.max(1));
                let tick = self.frames * 60 / dev_rate;
                let end = ((tick + u64::from(params.primary_link_view_frames(view))) * dev_rate).div_ceil(60);
                self.cry_players[(player - CRY_PLAYER) as usize].primary_until = Some(end);
                for voice in self.voices.iter_mut().filter(|v| v.player == player && v.start_at == self.frames) {
                    if let Some(envelope) = &mut voice.cry_envelope {
                        envelope.clock = self.frames * 60 % dev_rate;
                    }
                    voice.cry_link_until = Some(if voice.cry_track == 0 { end } else {
                        ((tick + u64::from(params.length + 1)) * dev_rate).div_ceil(60)
                    });
                }
                if duck && !was_duck_active {
                    self.duck_clock = self.frames * 60 % dev_rate;
                }
                return true;
            }
            AudioCommand::PolledFanfare => {
                self.music_paused = true;
                self.fanfare_left = None;
                return true;
            }
            AudioCommand::StopPlayer(player) => {
                if player == BGM_PLAYER { self.music_paused = true; self.park_music(); }
                else { self.voices.retain(|voice| voice.player != player); }
                return true;
            }
            AudioCommand::BgmVolume(volume) => { self.bgm_duck = f32::from(volume) / 256.0; return true; }
            AudioCommand::SuspendTasks(suspended) => { self.tasks_suspended = suspended; return true; }
            AudioCommand::Fade { speed, up } => { self.fade_music(speed, up, device_rate); return true; }
            AudioCommand::Pause => { self.music_paused = true; self.park_music(); return true; }
            AudioCommand::Resume => { self.music_paused = false; self.restore_music(); return true; }
            AudioCommand::StopAll => {
                self.music_paused = true; self.park_music(); self.voices.clear(); self.fanfare_left = None;
                self.cry_clear_at = [None; MAX_CRY_PLAYERS]; return true;
            }
            AudioCommand::StopCryAndClearSongs => {
                // m4aMPlayStop/TrackStop kills channels linked to the latest
                // player's tracks now. Detached release tails survive.
                if let Some(player)=self.latest_cry_player {
                    let now=self.frames;self.voices.retain(|v|v.player!=player || !v.cry_linked(now));
                    self.cry_players[(player-CRY_PLAYER) as usize]=CryClock::default();
                }
                return self.command(AudioCommand::ClearCrySongs,device_rate);
            }
            AudioCommand::ClearCrySongs => {
                // Zeroing the two templates is observed by their sequence
                // interpreters at the next SoundMain, not by detached tails.
                let at = self.next_sound_tick(device_rate);
                for pending in &mut self.cry_clear_at { pending.get_or_insert(at); }
                return true;
            }
            AudioCommand::Request(req) if req.source == SfxSource::SePanpot => {
                for voice in self.voices.iter_mut().filter(|v| matches!(v.player, 1 | 2)) {
                    let volume = voice.gain_l.max(voice.gain_r);
                    (voice.gain_l, voice.gain_r) = pan_gains(volume, req.pan.unwrap_or(0));
                }
                return true;
            }
            AudioCommand::Request(req) => req,
        };
        if req.source == SfxSource::LoopSeStop { self.stop_song(req.id); return true; }
        if matches!(req.source, SfxSource::Cry | SfxSource::ScriptCry | SfxSource::CryNoDuckingRs | SfxSource::CryReleaseDouble) {
            let Some(cry) = firered_data::cries::cry_of_id(req.id) else { return false; };
            let params = req.cry_params();
            let was_duck_active = self.duck_task_active;
            self.play_cry_with_ducking(cry.wav, params, req.pan.unwrap_or(0), params.pitch_semitones(), device_rate, cry.rate, req.cry_ducks_bgm());
            // The retail note handler uses MidiKeyToFreq's integer table
            // interpolation on each track, not an equal-tempered exponent.
            let player = self.latest_cry_player.unwrap();
            for voice in self.voices.iter_mut().filter(|v| v.player == player && v.start_at == self.frames) {
                let hz = if voice.cry_track == 0 { params.native_frequency(cry.rate) }
                    else { params.native_chorus_frequency(cry.rate) };
                voice.step = f64::from(hz) / f64::from(device_rate.max(1));
            }
            let rate = u64::from(device_rate.max(1));
            let tick = self.frames * 60 / rate;
            let is_script = req.source == SfxSource::ScriptCry;
            let start = if is_script { self.next_sound_tick(device_rate) } else { self.frames };
            let end = ((tick + u64::from(params.primary_link_frames(cry))) * rate).div_ceil(60);
            self.cry_players[(player - CRY_PLAYER) as usize].primary_until = Some(end);
            for voice in self.voices.iter_mut().filter(|v| v.player == player && v.start_at == self.frames) {
                voice.start_at = start;
                if let Some(envelope) = &mut voice.cry_envelope {
                    envelope.clock = start * 60 % rate;
                }
                // Both tracks share the held-note endpoint; primary's
                // natural sample end is the endpoint used by the task.
                voice.cry_link_until = Some(if voice.cry_track == 0 { end } else {
                    ((tick + u64::from(params.length + 1)) * rate).div_ceil(60)
                });
            }
            if req.cry_ducks_bgm() {
                self.duck_hold = if is_script && !self.tasks_suspended { 1 } else { 2 }; // same-frame RunTasks only when callbacks run
                if is_script || !was_duck_active {
                    self.duck_clock = self.frames * 60 % rate;
                }
            }
            return true;
        }
        if req.source == SfxSource::PlayBgm && req.id == 0 {
            self.voices.retain(|voice| voice.player != BGM_PLAYER);
            self.parked_music.clear(); self.music_paused = false; return true;
        }
        let Some(song) = sfx::lookup(req.id) else { return false; };
        if req.source == SfxSource::PlayBgm || req.source == SfxSource::PlayFanfare {
            let Some(music) = sfx::music_for(req.id) else { return false; };
            let Some(pcm) = sfx::music_wav(&music.label) else { return false; };
            if req.source == SfxSource::PlayBgm {
                self.play_music(pcm, music.volume, device_rate, music.rate, music.channels, music.loop_start_frame);
            } else {
                // PlayFanfare stops BGM where it stands, plays the tune once
                // on its own gSongTable player, then Task_Fanfare resumes BGM.
                self.music_paused = true;
                self.park_music();
                let frames = sfx::fanfares()
                    .iter()
                    .find(|f| f.song_id == req.id)
                    .or_else(|| sfx::fanfare(0))
                    .map_or(0, |f| f.frames);
                self.fanfare_left = Some((u64::from(device_rate) * u64::from(frames) + 59) / 60);
                self.play(pcm, music.volume, req.pan.unwrap_or(0), song.player, device_rate, music.rate, music.channels);
            }
        } else {
            // The native API accepts any song id: IntroCB_GF_Star uses
            // PlaySE(MUS_GAME_FREAK), though its stereo WAV is in MUSIC_FILES.
            let (pcm, rate, channels) = if let Some(pcm) = sfx::wav(song.label) {
                (pcm, firered_data::studio_audio::sound_rate(req.id).unwrap_or(sfx::WAV_RATE), channels_of(pcm))
            } else if let Some(music) = sfx::music_for(req.id) {
                let Some(pcm) = sfx::music_wav(&music.label) else { return false; };
                (pcm, music.rate, music.channels)
            } else { return false; };
            if req.source == SfxSource::LoopSe {
                self.play_loop(pcm, song.volume, req.pan.unwrap_or(0), song.player, device_rate, rate, channels, req.id);
            } else {
                self.play(pcm, song.volume, req.pan.unwrap_or(0), song.player, device_rate, rate, channels);
            }
        }
        if let Some(voice) = self.voices.last_mut() { voice.song = req.id; }
        true
    }

    /// One output frame, mixed and clipped to ±1.
    pub fn next_frame(&mut self) -> (f32, f32) {
        if !self.tasks_suspended && self.fanfare_left == Some(0) {
            self.fanfare_left = None;
            // Task_Fanfare calls m4aMPlayContinue even when the BGM was
            // explicitly stopped before or during the tune (sound.c:257-266).
            self.music_paused = false;
            self.restore_music();
        }
        if !self.tasks_suspended {
            if let Some(left) = &mut self.fanfare_left { *left = left.saturating_sub(1); }
        }
        let mut l = 0.0;
        let mut r = 0.0;
        let duck = self.bgm_duck;
        let stereo = self.stereo;
        self.voices.retain_mut(|v| {
            if self.frames < v.start_at { return true; }
            v.tick_fade();
            let mut g = v.fade_gain();
            if v.player == BGM_PLAYER { g *= duck; }
            if let Some(envelope) = &mut v.cry_envelope {
                let Some(gain) = envelope.next_gain() else { return false; };
                g *= gain;
            }
            #[cfg(feature = "split-bgm")]
            if v.samples.waiting_for_music(v.pos) {
                return !v.faded_out();
            }
            let (a, b) = v.frame_for_output(stereo);
            l += a * g;
            r += b * g;
            let end = v.samples.sample_len() as f64 / f64::from(v.channels.max(1));
            if v.reverse {
                v.pos -= v.step;
                if v.pos < 0.0 {
                    return false;
                }
            } else {
                v.pos += v.step;
                if v.pos >= end {
                    if v.looping {
                        // The sequence's `GOTO`/`PATT` jumps back to the `[`
                        // marker, which is `loop_start` samples into the file
                        // (M1056). `0` — the whole set today — rewinds to the
                        // file's own start, which is what the render's wrapped
                        // tail was written for; an intro-carrying file rewinds
                        // past it instead.
                        let at = f64::from(v.loop_start);
                        let back = if at > 0.0 && at < end { at } else { 0.0 };
                        v.pos = v.pos - end + back;
                    } else {
                        return false;
                    }
                }
            }
            // A finished fade-out drops the voice (the player is paused).
            !v.faded_out() && v.cry_envelope.as_ref().map_or(true, |envelope| envelope.volume > 0)
        });
        self.frames += 1;
        for slot in 0..MAX_CRY_PLAYERS {
            if self.cry_clear_at[slot].is_some_and(|at| self.frames >= at) {
                self.cry_clear_at[slot] = None;
                let player = CRY_PLAYER + slot as u8;
                for voice in self.voices.iter_mut().filter(|v| v.player == player) {
                    if voice.cry_linked(self.frames) {
                        if let Some(envelope) = &mut voice.cry_envelope { envelope.release_now(); }
                        voice.cry_link_until = Some(self.frames);
                    }
                }
                self.cry_players[slot] = CryClock::default();
            }
        }
        // `Task_DuckBGMForPokemonCry`: two frames, then restore once the cry
        // is no longer playing.
        if self.duck_task_active && !self.tasks_suspended {
            self.duck_clock += 60;
            while self.duck_clock >= u64::from(self.duck_rate) {
                self.duck_clock -= u64::from(self.duck_rate);
                if self.duck_hold > 0 {
                    self.duck_hold -= 1;
                } else if !self.latest_cry_player.is_some_and(|player| self.cry_primary_playing(player)) {
                    self.bgm_duck = 1.0;
                    self.duck_task_active = false;
                    break;
                }
            }
        }
        if self.stereo {
            (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
        } else {
            let mono = ((l + r) * 0.5).clamp(-1.0, 1.0);
            (mono, mono)
        }
    }

    fn cry_primary_playing(&self, player: u8) -> bool {
        if let Some(end) = self.cry_players[(player - CRY_PLAYER) as usize].primary_until {
            return self.frames < end;
        }
        self.voices.iter().any(|v| v.player == player && v.cry_track == 0 && v.cry_linked(self.frames))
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

/// `MAX_POKEMON_CRIES`: two players, each with a primary and chorus track.
const MAX_CRY_PLAYERS: usize = 2;
fn is_cry_player(player: u8) -> bool {
    (CRY_PLAYER..CRY_PLAYER + MAX_CRY_PLAYERS as u8).contains(&player)
}

/// `m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 85)` while a cry plays
/// (src/sound.c:319-345): 85 of the 256 scale.
const BGM_DUCK: f32 = 85.0 / 256.0;

/// `volume`/`pan` → per-channel gains: linear panning, the song's `VOL`
/// scale times the module's master.
fn gains(volume: u8, pan: i8) -> (f32, f32) {
    pan_gains(MASTER * (volume.min(127) as f32 / 127.0), pan)
}

fn pan_gains(v: f32, pan: i8) -> (f32, f32) {
    let p = (pan.clamp(-64, 63) as f32) / 64.0;
    (v * (1.0 - p.max(0.0)), v * (1.0 + p.min(0.0)))
}

/// A WAV payload's channel count (the SEs are mono, the BGM loops stereo and
/// the cries the GBA's own 8-bit mono).
fn channels_of(pcm: &'static [u8]) -> u16 {
    firered_data::sfx::parse_wav(pcm).map(|w| w.channels).unwrap_or(1)
}

/// Decode a WAV/PCM asset into owned 16-bit interleaved samples without leaking
/// into process-global memory (the live [`Mixer`] streams directly from
/// `&'static [u8]` via [`VoiceSamples`] with zero heap allocations).
pub fn decode(pcm: &'static [u8]) -> Option<Vec<i16>> {
    let parsed = firered_data::sfx::parse_wav(pcm);
    let (bits, payload) = match &parsed {
        Some(w) => (w.bits, w.pcm),
        None => (16, pcm),
    };
    if bits == 6 {
        let (channels, frames) = match &parsed {
            Some(w) => (w.channels.max(1) as usize, w.samples as usize),
            None => return None,
        };
        return Some(firered_data::sfx::decode_bfp(payload, channels, frames));
    }
    if bits == 8 {
        let mut buf = Vec::with_capacity(payload.len());
        for b in payload.iter() {
            buf.push(((*b as i16) - 128) << 8);
        }
        return Some(buf);
    }
    if payload.len() % 2 != 0 {
        return None;
    }
    let mut buf = Vec::with_capacity(payload.len() / 2);
    for c in payload.chunks_exact(2) {
        buf.push(i16::from_le_bytes([c[0], c[1]]));
    }
    Some(buf)
}

/// The open device and its mixer, or the reason there is none.
#[cfg(feature = "audio")]
pub struct AudioOut {
    mixer: Arc<Mutex<Mixer>>,
    device_rate: u32,
    status: String,
    /// Held so the stream keeps running; dropped when the game exits.
    #[cfg(feature="audio")]
    _stream: Option<cpal::Stream>,
    #[cfg(not(feature="audio"))]
    _stream: Option<()>,
}

#[cfg(feature = "audio")]
impl std::fmt::Debug for AudioOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AudioOut({})", self.status)
    }
}

#[cfg(feature = "audio")]
impl AudioOut {
    pub fn set_stereo(&self, stereo: bool) {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).stereo = stereo;
    }

    pub fn command(&self, command: crate::sfx::AudioCommand) -> bool {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).command(command, self.device_rate)
    }

    /// Open the default output device. Never fails hard: on a headless box
    /// (or an unsupported format) the returned backend is silent and
    /// [`Self::status`] says why.
    #[cfg(feature="audio")]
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

    #[cfg(feature="audio")]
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
    pub fn play_preview_music(&self,music:&firered_data::studio_audio::PreviewMusic){
        let mut mixer=self.mixer.lock().unwrap_or_else(|e|e.into_inner());
        mixer.play_voice_samples(VoiceSamples::Owned(music.samples.clone()),music.volume,0,BGM_PLAYER,self.device_rate,music.rate,music.channels,1.0,false,None);
        if let Some(voice)=mixer.voices.last_mut(){voice.looping=true;voice.loop_start=music.loop_start;}
    }

    pub fn play_preview_sound(&self,sound:&firered_data::studio_audio::PreviewSound,volume:u8,pan:i8){
        self.mixer.lock().unwrap_or_else(|e|e.into_inner()).play_voice_samples(VoiceSamples::Owned(sound.samples.clone()),volume,pan,1,self.device_rate,sound.rate,1,1.0,false,None);
    }

    pub fn play_id(&self, id: u16, volume: u8, pan: i8) -> bool {
        let Some(name) = sfx::lookup(id) else { return false };
        let Some(pcm) = sfx::wav(name.label).or_else(||sfx::music_wav(name.label)) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        let Some(header) = sfx::parse_wav(pcm) else { return false };
        m.play(pcm, volume, pan, name.player, self.device_rate, header.sample_rate, header.channels);
        true
    }

    /// Start a *looping* SE id (M556): the voice rewinds until
    /// [`Self::stop_id`] — `PlaySE(SE_LOW_HEALTH)` keeps beeping
    /// (`HandleLowHpMusicChange`, src/battle_gfx_sfx_util.c:811-832).
    pub fn play_loop_id(&self, id: u16, volume: u8, pan: i8) -> bool {
        let Some(name) = sfx::lookup(id) else { return false };
        let Some(pcm) = sfx::wav(name.label).or_else(||sfx::music_wav(name.label)) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        let Some(header) = sfx::parse_wav(pcm) else { return false };
        m.play_loop(pcm, volume, pan, name.player, self.device_rate, header.sample_rate, header.channels, id);
        true
    }

    /// `m4aSongNumStop(id)`: the id's voices leave the mix. Whether anything
    /// was sounding is the caller's business (the bus logs it).
    pub fn stop_id(&self, id: u16) -> usize {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).stop_song(id)
    }

    /// Play one `MUS_*` id's rendered loop, if it has one (M528). The loop
    /// replaces whatever the BGM player was playing, and rewinds to the index's
    /// `loop_start_frame` rather than to sample 0 (M1056).
    pub fn play_music_id(&self, id: u16) -> bool {
        let Some(loop_) = sfx::music_for(id) else { self.mixer.lock().unwrap_or_else(|e|e.into_inner()).voices.retain(|v|v.player!=BGM_PLAYER);return false };
        let Some(pcm) = sfx::music_wav(&loop_.label) else { return false };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.music_paused=false;
        m.play_music(
            pcm,
            loop_.volume,
            self.device_rate,
            loop_.rate,
            loop_.channels,
            loop_.loop_start_frame,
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
    pub fn play_cry_view(&self,clip:firered_data::cries::CryView<'_>,mode:firered_data::cries::CryMode,pan:i8)->bool{
        if clip.cache_key.is_none(){return self.play_cry_id(clip.cry_id,mode,pan);}
        self.mixer.lock().unwrap_or_else(|e|e.into_inner()).play_cry_view(clip,mode,pan,self.device_rate)
    }

    pub fn play_cry_id(&self, cry_id: u16, mode: firered_data::cries::CryMode, pan: i8) -> bool {
        self.play_cry_id_options(cry_id,mode,pan,true,None)
    }

    pub fn play_cry_id_options(&self,cry_id:u16,mode:firered_data::cries::CryMode,pan:i8,duck:bool,volume:Option<u8>)->bool{
        let Some(cry) = firered_data::cries::cry_of_id(cry_id) else { return false };
        let mut params = mode.params();
        if let Some(volume)=volume{params.volume=volume;}
        let semis = params.pitch_semitones();
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        m.play_cry_with_ducking(
            cry.wav,
            params,
            pan,
            semis,
            self.device_rate,
            cry.rate,
            duck,
        );
        true
    }

    pub fn pause_music(&self, paused: bool) {
        use crate::sfx::AudioCommand;
        self.command(if paused { AudioCommand::Pause } else { AudioCommand::Resume });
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

#[cfg(all(test, feature = "audio"))]
mod tests {
    #[test]
    fn owned_stereo_music_loops_at_frame_boundary_after_catalog_drop(){
        let catalog=firered_data::studio_audio::PreviewMusicCatalog::from_json(&serde_json::json!({"AUDIO_OUTPUT_THEME":{"name":"Theme","kind":"bgm","rate":8000,"channels":2,"volume":127,"loop_start":1,"loop_end":3,"samples":[1000,-1000,2000,-2000,3000,-3000,4000,-4000]}}).to_string()).unwrap();
        let music=catalog.get("AUDIO_OUTPUT_THEME").unwrap();let weak=Arc::downgrade(&music.samples);
        let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:"silent: test".into(),_stream:None};
        out.play_preview_music(music);drop(catalog);assert!(weak.upgrade().is_some());
        let mut mixer=out.mixer.lock().unwrap();let frames:Vec<_>=(0..7).map(|_|mixer.next_frame()).collect();
        assert!(frames[0].0>0.0&&frames[0].1<0.0);assert!(frames[1].0>frames[0].0);assert!(frames[2].0>frames[1].0);
        assert_eq!(frames[3],frames[1]);assert_eq!(frames[4],frames[2]);assert_eq!(frames[5],frames[1]);assert_eq!(mixer.active(),1);
        mixer.voices.clear();assert!(weak.upgrade().is_none());
    }
    #[test]
    fn owned_cry_samples_mix_after_catalog_drop_and_release_with_voice(){
        use super::*;use firered_data::cries::CryMode;
        for mode in [CryMode::Normal,CryMode::Faint,CryMode::EchoStart]{
            let catalog=Arc::new(firered_data::studio_audio::PreviewCries::from_json(&serde_json::json!({"AUDIO_OUTPUT_DRAFT":{"name":"Output","kind":"cry","rate":8000,"samples":(0..8000).map(|i|i*4-16000).collect::<Vec<_>>()}}).to_string()).unwrap());
            let catalog_weak=Arc::downgrade(&catalog);
            let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:"silent: test".into(),_stream:None};
            assert!(out.play_cry_view(catalog.clip("AUDIO_OUTPUT_DRAFT").unwrap(),mode,25));
            drop(catalog);assert!(catalog_weak.upgrade().is_none());
            let mut mixer=out.mixer.lock().unwrap();
            let samples_weak=match &mixer.voices[0].samples{VoiceSamples::Owned(s)=>Arc::downgrade(s),_=>panic!("draft audio must own its samples")};
            let first=mixer.next_frame();
            assert!(first.0.abs()>0.01&&first.1.abs()>0.01);assert!(first.1.abs()>first.0.abs(),"pan right");
            assert_eq!(first.0>0.0,mode.params().reverse,"reverse mode starts at opposite sample end");
            let mut frames=1;while mixer.active()>0&&frames<30000{mixer.next_frame();frames+=1;}
            assert_eq!(mixer.active(),0);assert!(frames>100);assert!(samples_weak.upgrade().is_none());
        }
    }
    use super::*;

    #[test]
    fn stereo_resampling_keeps_channels_separate_and_pause_holds_position() {
        let samples: Arc<[i16]>=Arc::from([1200i16,-800,1200,-800,1200,-800,1200,-800]);
        let mut voice=Voice{samples:VoiceSamples::Owned(samples),pos:0.5,step:0.5,gain_l:1.0,gain_r:1.0,player:BGM_PLAYER,cry_track:0,channels:2,looping:true,loop_start:0,song:0,reverse:false,cry_envelope:None,start_at:0,cry_link_until:None,fade:None};
        assert_eq!(voice.frame(),(1200.0/32768.0,-800.0/32768.0));
        let out = AudioOut {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: 48_000,
            status: "silent: test".into(),
            _stream: None,
        };
        out.mixer.lock().unwrap().voices.push(voice);
        out.pause_music(true);
        {
            let mut mixer = out.mixer.lock().unwrap();
            for _ in 0..32 {
                assert_eq!(mixer.next_frame(), (0.0, 0.0));
            }
            assert_eq!(mixer.parked_music[0].pos, 0.5);
        }
        out.pause_music(false);
        let mut mixer = out.mixer.lock().unwrap();
        assert_eq!(mixer.voices[0].pos, 0.5);
        let (left, right) = mixer.next_frame();
        assert!(left > 0.0 && left < 0.1 && right < 0.0 && right > -0.1);
        assert!((left / right + 1.5).abs() < 0.0001);
        assert_eq!(mixer.voices[0].pos, 1.0);
    }

    #[test]
    fn streaming_bfp_and_pcm_samples_match_eager_decode_sample_for_sample() {
        let pcm = firered_data::sfx::music_wav("mus_pallet").expect("mus_pallet");
        let expected = decode(pcm).expect("eager decode");
        let mut streaming = VoiceSamples::from_static_wav(pcm).expect("streaming bfp");
        assert_eq!(streaming.sample_len(), expected.len());
        for (i, &want) in expected.iter().enumerate() {
            assert_eq!(streaming.sample_at(i), Some(want), "bfp sample {i}");
        }
        assert_eq!(streaming.sample_at(expected.len()), None);

        let cry = firered_data::cries::cry("PIKACHU").expect("pikachu cry");
        let expected_cry = decode(cry.wav).expect("cry decode");
        let mut streaming_cry = VoiceSamples::from_static_wav(cry.wav).expect("streaming pcm8u");
        assert_eq!(streaming_cry.sample_len(), expected_cry.len());
        for (i, &want) in expected_cry.iter().enumerate() {
            assert_eq!(streaming_cry.sample_at(i), Some(want), "pcm8u sample {i}");
        }
    }

    /// M747's 8-bit rungs gave way to M800's BFP codec, and M1056 put the whole
    /// BGM set on it — but the point stands: an asset decodes from the payload
    /// its *header* names, nothing is special-cased per song.
    #[test]
    fn a_capped_music_asset_decodes_as_the_table_reads_it() {
        let bfp = firered_data::sfx::music_loops()
            .iter()
            .find(|m| m.bits == 6)
            .expect("the BFP rung is what the whole set is on");
        assert!(
            bfp.rate >= 4000,
            "{} is at {} Hz",
            bfp.label,
            bfp.rate
        );
        let pcm = firered_data::sfx::music_wav(&bfp.label).expect("its own asset");
        let decoded = decode(pcm).expect("the decoder takes it");
        let table = firered_data::sfx::parse_wav(pcm).expect("the header parses");
        assert_eq!(table.bits, 6, "the header says how deep it is");
        assert_eq!(
            decoded.len(),
            table.samples as usize * table.channels as usize,
            "one 16-bit sample a frame and channel after decoding"
        );
        // …and a real 16-bit asset still decodes by the straight read (M1056
        // left none in the BGM set — every song is BFP now — so this is the SE
        // bank's own 16-bit mono path, the one `se_select` plays through).
        let pcm = firered_data::sfx::wav("se_select").expect("se_select is rendered");
        let decoded = decode(pcm).expect("the decoder takes it");
        let table = firered_data::sfx::parse_wav(pcm).expect("the header parses");
        assert_eq!(table.bits, 16);
        assert_eq!(
            decoded.len(),
            table.samples as usize * table.channels as usize,
            "one 16-bit sample a frame and channel"
        );
    }

    /// The pan/volume math the bus fields feed: centred is equal, a target
    /// pan (63) leans right, an attacker pan (−64) leans left, and the song's
    /// `VOL` scale rides on both channels.
    #[test]
    fn pcm_normalization_and_stereo_resampling_preserve_amplitude_and_channels() {
        let raw:Vec<u8>=[8000i16,-16000,16000,-8000].iter().flat_map(|n|n.to_le_bytes()).collect();
        let mut mixer=Mixer::default();
        mixer.play(Box::leak(raw.into_boxed_slice()),127,0,0,16000,8000,2);
        let first=mixer.next_frame();let middle=mixer.next_frame();
        assert!((first.0-8000.0/32768.0*MASTER).abs()<1e-6);
        assert!((first.1+16000.0/32768.0*MASTER).abs()<1e-6);
        assert!((middle.0-12000.0/32768.0*MASTER).abs()<1e-6);
        assert!((middle.1+12000.0/32768.0*MASTER).abs()<1e-6);
    }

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
    #[cfg(feature="audio")]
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

    #[test]
    fn music_bank_fanfare_can_play_once_and_none_stops_background_music(){
        let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:48000,status:"test".into(),_stream:None};
        assert!(out.play_id(firered_data::sfx::MUS_HEAL,127,0));
        assert!(out.mixer.lock().unwrap().voices.iter().all(|v|!v.looping));
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));assert!(out.music_playing());
        assert!(!out.play_music_id(firered_data::sfx::id_of("MUS_NONE").unwrap()));assert!(!out.music_playing());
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
        // Music-bank fanfares also have samples; use an actually unknown id.
        let unrendered = 0xFFFE;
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

    /// A stereo 16-bit WAV with `intro` then `loop_` as its frames (M1056's
    /// loop-point test needs a file whose two halves are tellable apart).
    fn stereo_wav(intro: &[i16], loop_: &[i16], rate: u32) -> &'static [u8] {
        let mut payload = Vec::new();
        for v in intro.iter().chain(loop_.iter()) {
            for _ in 0..2 {
                payload.extend_from_slice(&v.to_le_bytes());
            }
        }
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + payload.len() as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * 4).to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&payload);
        Box::leak(out.into_boxed_slice())
    }

    /// M1056: a music loop rewinds to the index's `loop_start_frame`, not to
    /// sample 0 — the ROM's `GOTO`/`PATT` back to the `[` marker. The file's
    /// intro (positive frames here) plays once and never returns; the loop
    /// (negative) repeats. A file that starts at its loop point (`0`, which is
    /// every song in today's set) rewinds to its own first sample, exactly as
    /// the render's wrapped tail was written for.
    #[test]
    fn a_music_loop_rewinds_to_the_indexs_loop_point() {
        let rate = 13379;
        // One value a *frame*: `stereo_wav` writes each one to both channels.
        let intro = vec![16000i16; 8];
        let loop_ = vec![-16000i16; 8];
        let pcm = stereo_wav(&intro, &loop_, rate);
        let mut m = Mixer::default();
        m.play_music(pcm, 127, rate, rate, 2, 8);
        let mut heard = Vec::new();
        for _ in 0..40 {
            heard.push(m.next_frame().0);
        }
        // The sign distinguishes the intro and loop, at normalized PCM amplitude.
        assert!(heard[..8].iter().all(|v| *v > 0.0), "the intro plays first");
        assert!(
            heard[8..].iter().all(|v| *v < 0.0),
            "…and the loop repeats from sample 8, without the intro again"
        );
        // The whole set's own case: `loop_start_frame == 0` rewinds to sample 0.
        let mut m = Mixer::default();
        m.play_music(pcm, 127, rate, rate, 2, 0);
        let heard: Vec<f32> = (0..24).map(|_| m.next_frame().0).collect();
        assert!(heard[16] > 0.0, "the file restarts at its first sample");
    }

    /// M529: a cry plays the species' own sample with the mode's pitch (the
    /// sample lasts longer when the pitch is lower), and `CRY_MODE_DOUBLES`'
    /// short `length` releases it (`PlayCryInternal`'s length = held frames,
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
        // Release 225 decays gradually; this sample ends before the integer
        // envelope reaches zero. It is attenuated, not cut at 20 frames.
        assert!((doubles as i64 - normal as i64).abs() < 8,
            "doubles {doubles} vs sample duration {normal}");
        let roar = frames(CryMode::Roar1);
        let expected_roar = 15 * cry.rate as u64 / 60;
        assert!((roar as i64 - expected_roar as i64).abs() < 5,
            "release 100: roar {roar} vs {expected_roar}");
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
        for _ in 0..(out.device_rate + 59) / 60 {
            let mut m = out.mixer.lock().unwrap();
            m.next_frame();
        }
        assert_eq!(out.bgm_duck(), 1.0, "restored on the next task tick after the cry finished");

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

    #[test]
    fn zero_speed_fade_in_keeps_the_loaded_loop_at_zero_gain() {
        let out=AudioOut {mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:48_000,status:"silent: test".into(),_stream:None};
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));out.fade_music(0,true);
        let mut m=out.mixer.lock().unwrap();
        for _ in 0..100_000 {assert_eq!(m.next_frame(),(0.0,0.0));}
        assert_eq!(m.voices[0].fade_gain(),0.0);assert!(!m.voices.is_empty());
    }

    #[test]
    fn zero_speed_music_fade_cancels_an_existing_fade_without_stopping_tracks() {
        let out = AudioOut { mixer: Arc::new(Mutex::new(Mixer::default())),
            device_rate: 48_000, status: "silent: test".into(), _stream: None };
        assert!(out.play_music_id(firered_data::sfx::MUS_PALLET));
        out.fade_music(4, false);
        { let mut m = out.mixer.lock().unwrap(); for _ in 0..25_600 {m.next_frame();} }
        assert_eq!(out.mixer.lock().unwrap().voices[0].fade_gain(), 0.5);
        out.fade_music(0, false);
        { let mut m = out.mixer.lock().unwrap(); for _ in 0..100_000 {m.next_frame();} }
        assert!(out.music_playing());
        assert_eq!(out.mixer.lock().unwrap().voices[0].fade_gain(), 0.5);
    }
}

#[cfg(test)]
#[path = "tests/audio_help_effects_audio_tests.rs"]
mod help_effects_audio_tests;

#[cfg(test)]
mod tests_portable_output {
    use super::*;
    use crate::sfx::{AudioCommand, SfxRequest};
    fn bgm(id: u16) -> AudioCommand { AudioCommand::Request(SfxRequest::bgm(id)) }

    #[cfg(feature = "split-bgm")]
    #[test]
    fn late_music_keeps_its_fractional_cursor_and_matches_an_embedded_loop() {
        use firered_data::split_music::{Continuation, MusicFile};

        // Two independent stereo blocks. A silent second block has an
        // all-zero delta representation. Starve the player at the seam.
        let wav = |blocks: usize| {
            let mut bytes = sfx::music_wav("mus_pallet").unwrap()[..44].to_vec();
            let size = blocks * 26;
            bytes[4..8].copy_from_slice(&((size + 36) as u32).to_le_bytes());
            bytes[40..44].copy_from_slice(&(size as u32).to_le_bytes());
            bytes.extend_from_slice(&[0xff; 26]);
            bytes.resize(44 + size, 0);
            bytes.leak() as &'static [u8]
        };
        let full = wav(2);
        let hash = full.iter().fold(0xcbf29ce484222325_u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        let file = Box::leak(Box::new(MusicFile {
            file: "test.wav",
            wav: wav(1),
            tail: Some(Continuation::new("test.gz", hash, full.len())),
        }));
        let play = |bytes| {
            let mut mixer = Mixer::default();
            mixer.play_music(bytes, 110, 48_000, 13_379, 2, 4);
            mixer
        };
        let mut streamed = play(file.wav);
        let mut embedded = play(full);
        let VoiceSamples::Bfp6 { continuation, .. } = &mut streamed.voices[0].samples else {
            panic!("expected BFP6 fixture");
        };
        *continuation = file.tail.as_ref();
        while streamed.voices[0].pos < 15.0 {
            assert_eq!(streamed.next_frame(), embedded.next_frame());
        }
        let cursor = streamed.voices[0].pos;
        assert!(file.install(&[0; 33]).is_err());
        assert!(file.install(&[1; 34]).is_err());
        for _ in 0..100 {
            assert_eq!(streamed.next_frame(), (0.0, 0.0));
        }
        assert_eq!(streamed.voices[0].pos, cursor);
        let mut switched = Mixer::default();
        switched.voices.clone_from(&streamed.voices);
        assert!(switched.command(bgm(sfx::MUS_TITLE), 48_000));
        file.install(&[0; 34]).unwrap();
        assert_eq!(file.available(), full);
        for _ in 0..300 {
            assert_eq!(streamed.next_frame(), embedded.next_frame());
            assert_eq!(streamed.voices[0].pos, embedded.voices[0].pos);
            switched.next_frame();
        }
        assert_eq!(switched.voices.len(), 1);
        assert_eq!(switched.voices[0].song, sfx::MUS_TITLE);
    }

    #[test]
    fn long_music_keeps_its_source_rate_late_in_the_track() {
        let track = sfx::music_for(sfx::MUS_TITLE).unwrap();
        for rate in [44_100, 48_000] {
            let mut mixer = Mixer::default();
            assert!(mixer.command(bgm(track.id), rate));
            // Around 39 seconds into this track an f32 cursor rounds each
            // step to a multiple of 1/16 of a source frame.
            mixer.voices[0].pos = 524_288.0;
            for _ in 0..rate {
                mixer.next_frame();
            }
            let advanced = mixer.voices[0].pos - 524_288.0;
            assert!(
                (advanced - f64::from(track.rate)).abs() < 0.01,
                "{rate} Hz advanced {advanced} source frames in one second"
            );
        }
    }

    #[test]
    fn panpot_repositions_both_se_players_without_restarting_voices() {
        let rate = sfx::WAV_RATE;
        let pcm = sfx::wav("se_select").unwrap();
        let mut mixer = Mixer::default();
        for player in 0..=2 { mixer.play(pcm, 90, 0, player, rate, rate, 1); }
        mixer.next_frame();
        let pos = mixer.voices[1].pos;
        let control = crate::sfx::SfxRequest::se_pan(-64);
        assert!(mixer.command(crate::sfx::AudioCommand::Request(control), rate));
        assert_eq!(mixer.voices.len(), 3);
        for voice in &mixer.voices {
            let pan = if voice.player == 0 { 0 } else { -64 };
            assert_eq!((voice.gain_l, voice.gain_r), gains(90, pan));
            assert_eq!(voice.pos, pos);
        }
    }

    #[test]
    fn sound_option_downmixes_both_channels_and_restores_stereo() {
        let mut mixer = Mixer::default();
        mixer.command(AudioCommand::PreviewMusic {
            samples: std::sync::Arc::from([24_000, 0, 24_000, 0, 24_000, 0]),
            rate: 8000, channels: 2, volume: 127, loop_start: 0, id: 1,
        }, 8000);
        mixer.stereo = true;
        let (left, right) = mixer.next_frame();
        assert!(left > right);
        mixer.stereo = false;
        let mono = (left + right) * 0.5;
        assert_eq!(mixer.next_frame(), (mono, mono));
        mixer.stereo = true;
        assert_eq!(mixer.next_frame(), (left, right));
    }
    #[test]
    fn script_tail_and_clear_follow_global_ticks_at_fractional_device_rates() {
        use firered_data::cries::{cry,CryMode};
        for rate in [13379,44117,48001] {
            let boundary=|tick:u64| (tick*u64::from(rate)).div_ceil(60);
            let mut m=Mixer::default();
            m.command(AudioCommand::Request(SfxRequest::script_cry(
                cry("BULBASAUR").unwrap().cry_id,CryMode::Normal)),rate);
            while m.frames<boundary(6) {m.next_frame();}
            m.command(AudioCommand::Request(SfxRequest::script_cry(
                cry("CHARIZARD").unwrap().cry_id,CryMode::Roar1)),rate);
            while m.frames<boundary(18) {m.next_frame();}
            let tail=|m:&Mixer| m.voices.iter().find(|v|v.player==CRY_PLAYER+1 && v.cry_track==0)
                .unwrap().cry_envelope.unwrap().volume;
            assert_eq!(tail(&m),38,"ROM relative frame 12 at rate {rate}");
            m.command(AudioCommand::ClearCrySongs,rate);
            while m.frames<boundary(19)-1 {m.next_frame();}
            assert!(m.cry_primary_playing(CRY_PLAYER));
            m.next_frame();
            assert!(!m.cry_primary_playing(CRY_PLAYER),"ROM relative frame 13 at rate {rate}");
            assert_eq!(tail(&m),14,"ROM tail at rate {rate}");
        }
    }
    #[test]
    fn cry_output_tracks_use_retail_integer_pitch_at_each_device_rate() {
        use firered_data::cries::{cry,CryMode};
        let observed=[(10512,0),(10512,0),(11058,11261),(11426,11633),
            (11058,11716),(8746,0),(10834,11478),(9365,0),(11137,0),
            (10364,0),(10364,0),(9469,0),(9469,0)];
        for rate in [12000,13379,44100,48000] {
            for (mode,(primary,chorus)) in observed.into_iter().enumerate() {
                for script in [false,true] {
                    let mut m=Mixer::default();
                    let id=cry("BULBASAUR").unwrap().cry_id;
                    let mode=CryMode::from_id(mode as u8);
                    let req=if script {SfxRequest::script_cry(id,mode)} else {SfxRequest::cry(id,mode,0)};
                    assert!(m.command(AudioCommand::Request(req),rate));
                    assert_eq!(m.voices.len(),if chorus==0 {1} else {2});
                    for voice in &m.voices {
                        let native=if voice.cry_track==0 {primary} else {chorus};
                        assert!((voice.step*f64::from(rate)-f64::from(native)).abs()<0.001,
                            "{mode:?} track {} rate {rate}",voice.cry_track);
                    }
                }
            }
        }
    }
    #[test]
    fn script_duck_restores_at_retail_link_end_across_device_rates() {
        use firered_data::cries::{cry,CryMode};
        for rate in [12000,13379,44100,48000] {
            for (species, ends) in [
                ("BULBASAUR",[48,21,46,44,26,57,47,11,45,16,49,53,21]),
                ("CHARIZARD",[56,21,53,51,26,67,54,11,53,16,56,62,21]),
            ] {
                for (mode, end) in ends.into_iter().enumerate() {
                    let mut m=Mixer::default();
                    m.command(AudioCommand::Request(SfxRequest::script_cry(
                        cry(species).unwrap().cry_id,CryMode::from_id(mode as u8))),rate);
                    let samples=(u64::from(rate)*end).div_ceil(60);
                    for _ in 0..samples-1 {m.next_frame();}
                    assert_eq!(m.bgm_duck(),BGM_DUCK,"{species}/{mode}/{rate}");
                    m.next_frame();
                    assert_eq!(m.bgm_duck(),1.0,"{species}/{mode}/{rate}");
                }
            }
        }
    }
    #[test]
    fn clearing_overlapping_script_sequences_defers_one_tick_and_keeps_tail() {
        use firered_data::cries::{cry,CryMode};
        let rate=12000; let tick=200; let mut m=Mixer::default();
        m.command(AudioCommand::Request(SfxRequest::script_cry(
            cry("BULBASAUR").unwrap().cry_id,CryMode::Normal)),rate);
        // Probe plays older Normal and advances five normal frames before
        // the next callback plays CHARIZARD Roar1 on the second player.
        for _ in 0..tick*6 {m.next_frame();}
        m.command(AudioCommand::Request(SfxRequest::script_cry(
            cry("CHARIZARD").unwrap().cry_id,CryMode::Roar1)),rate);
        for _ in 0..tick*12 {m.next_frame();}
        let tail=|m:&Mixer| m.voices.iter().find(|v|v.player==CRY_PLAYER+1 && v.cry_track==0)
            .unwrap().cry_envelope.unwrap().volume;
        assert_eq!(tail(&m),38,"retail frame 12 detached release envelope");
        assert!(m.cry_primary_playing(CRY_PLAYER));
        assert!(!m.cry_primary_playing(CRY_PLAYER+1));
        m.command(AudioCommand::ClearCrySongs,rate);
        assert!(m.cry_primary_playing(CRY_PLAYER),"clearing template does not immediately stop track");
        for _ in 0..tick-1 {m.next_frame();}
        assert!(m.cry_primary_playing(CRY_PLAYER));
        m.next_frame();
        assert!(!m.cry_primary_playing(CRY_PLAYER));
        assert_eq!(tail(&m),14,"retail frame 13 tail survives old sequence stop");
        let before=m.voices.iter().filter(|v|v.player==CRY_PLAYER+1).count();
        // Reuse the newly free first slot, then second slot: detached Roar1
        // remains a channel even when its player starts a fresh sequence.
        for _ in 0..2 {m.command(AudioCommand::Request(SfxRequest::script_cry(
            cry("CHARIZARD").unwrap().cry_id,CryMode::Normal)),rate);}
        assert_eq!(m.latest_cry_player,Some(CRY_PLAYER+1));
        assert_eq!(m.voices.iter().filter(|v|v.player==CRY_PLAYER+1).count(),before+1);
        assert!(m.voices.iter().any(|v|v.player==CRY_PLAYER+1 && v.pos>0.0 && !v.cry_linked(m.frames)));
    }
    #[test]
    fn portable_pcm_normalization_and_stereo_interpolation_keep_channels_independent() {
        // Two stereo frames: half-scale left only, then half-scale right only.
        static PCM: [u8;8] = [0,64,0,0,0,0,0,64];
        let mut m = Mixer::default(); m.play(&PCM,127,0,0,2,1,2);
        let first = m.next_frame(); let halfway = m.next_frame(); let second = m.next_frame();
        assert!((first.0 - MASTER*0.5).abs()<0.00001); assert_eq!(first.1,0.0);
        assert!((halfway.0 - MASTER*0.25).abs()<0.00001);
        assert!((halfway.1 - MASTER*0.25).abs()<0.00001);
        assert_eq!(second.0,0.0); assert!((second.1 - MASTER*0.5).abs()<0.00001);
    }
    #[test]
    fn portable_game_freak_logo_music_reached_through_native_playse_api() {
        let mut m = Mixer::default(); let song = sfx::MUS_GAME_FREAK;
        assert!(sfx::wav(sfx::lookup(song).unwrap().label).is_none());
        assert!(m.command(AudioCommand::Request(SfxRequest::se(song)),sfx::WAV_RATE));
        assert_eq!(m.voices[0].player,sfx::lookup(song).unwrap().player);
        assert!(!m.voices[0].looping); assert!(m.fanfare_left.is_none());
        let mut energy = 0.0f64;
        while m.active()>0 {let(l,r)=m.next_frame();energy+=f64::from(l*l+r*r);}
        assert!(energy>1.0); assert_eq!(m.next_frame(),(0.0,0.0));
    }
    #[test]
    fn portable_fanfare_plays_music_once_on_native_player_and_restores_exact_bgm_cursor() {
        let rate = sfx::WAV_RATE; let mut m = Mixer::default();
        assert!(m.command(bgm(sfx::MUS_PALLET),rate));
        for _ in 0..500 { m.next_frame(); }
        let before = m.voices[0].pos;
        assert!(m.command(AudioCommand::Request(SfxRequest::fanfare(sfx::MUS_POKE_FLUTE)),rate));
        assert_eq!(m.parked_music.len(),1); assert_eq!(m.parked_music[0].pos,before);
        assert_eq!(m.voices[0].player,sfx::lookup(sfx::MUS_POKE_FLUTE).unwrap().player);
        assert!(!m.voices[0].looping);
        let duration = (u64::from(rate)*450+59)/60; let mut energy = 0.0f64;
        for frame in 0..duration {
            let (l,r) = m.next_frame(); energy += f64::from(l*l+r*r);
            assert_eq!(m.parked_music[0].pos,before);
            assert!(!m.voices.iter().any(|v| v.player == BGM_PLAYER));
            if frame > 95000 { assert_eq!((l,r),(0.0,0.0),"the 6.75s tune ends; it must not loop through the remaining fanfare wait"); }
        }
        assert!(energy > 1.0,"actual decoded stereo music reaches output");
        m.next_frame(); assert!(m.parked_music.is_empty());
        assert_eq!(m.voices[0].song,sfx::MUS_PALLET); assert_eq!(m.voices[0].pos,before+1.0);
    }
    #[test]
    fn portable_pause_resume_and_new_song_do_not_restart_or_restore_stale_background() {
        let rate = sfx::WAV_RATE; let mut m = Mixer::default();
        m.command(bgm(sfx::MUS_PALLET),rate); for _ in 0..250 {m.next_frame();}
        let pos = m.voices[0].pos; m.command(AudioCommand::Pause,rate);
        for _ in 0..250 {assert_eq!(m.next_frame(),(0.0,0.0));}
        assert_eq!(m.parked_music[0].pos,pos);
        m.command(AudioCommand::Resume,rate); m.next_frame(); assert_eq!(m.voices[0].pos,pos+1.0);
        m.command(AudioCommand::Request(SfxRequest::fanfare(sfx::MUS_POKE_FLUTE)),rate);
        m.command(bgm(sfx::MUS_TITLE),rate); assert!(m.parked_music.is_empty());
        for _ in 0..100345 {m.next_frame();}
        assert_eq!(m.voices.iter().filter(|v|v.player==BGM_PLAYER).count(),1);
        assert!(m.voices.iter().any(|v|v.song==sfx::MUS_TITLE));
        assert!(!m.voices.iter().any(|v|v.song==sfx::MUS_PALLET));
        m.command(bgm(0),rate); assert!(!m.music_playing());
    }
    #[test]
    fn script_doubles_ducks_and_primary_duration_model_matches_audio_output() {
        use firered_data::cries::{CryMode,cry};
        let rate=12000;
        for species in ["BULBASAUR","CHARIZARD","DEOXYS","CHIMECHO"] {
            let c=cry(species).unwrap();
            for id in 0..=12 {
                let mode=CryMode::from_id(id); let mut m=Mixer::default();
                assert!(m.command(AudioCommand::Request(SfxRequest::script_cry(c.cry_id,mode)),rate));
                assert_eq!(m.bgm_duck(),BGM_DUCK,"Script ducks mode {id}");
                let player=m.latest_cry_player.unwrap(); let mut samples=0u32;
                while m.voices.iter().any(|v|v.player==player && v.cry_track==0) {m.next_frame();samples+=1;assert!(samples<rate*5);}
                let actual=(samples*60+rate-1)/rate;
                let modeled=mode.params().primary_game_frames(c)+1; // next SoundMain start
                assert!(actual.abs_diff(modeled)<=1,
                    "{species} mode {id}: rendered primary {actual} vs logical {modeled}");
            }
        }
    }
    #[test]
    fn cry_release_pcm_matches_integer_envelope_at_game_ticks_for_all_device_rates() {
        // Oracle vectors follow the native SoundMain STOP instructions, not
        // a linear fade. Read actual PCM at each device sample, including the
        // fractional-rate tick boundaries and the zero-release hard stop.
        static PCM: [u8;120000] = [16;120000];
        for rate in [12000,13379,44100,48000] {
            for (release, levels) in [
                (225, vec![255,255,224,196,172,151,132,116]),
                (100, vec![255,255,99,38,14,5,1,0]),
                (255, vec![255,255,254,253,252,251,250,249]),
                (0, vec![255,255,0,0,0,0,0,0]),
            ] {
                let mut m=Mixer::default();
                let mut params=firered_data::cries::CryMode::Normal.params();
                params.length=2; params.release=release;
                m.play_cry(&PCM,params,0,0.0,rate,rate);
                let full=m.next_frame().0; assert!(full>0.0);
                for sample in 1..(rate*8/60) {
                    let tick=sample as u64 * 60 / u64::from(rate);
                    let (left,right)=m.next_frame();
                    let expected=full * levels[tick as usize] as f32/255.0;
                    assert!((left-expected).abs()<0.00001,
                        "rate {rate}, release {release}, sample {sample}: {left} vs {expected}");
                    assert_eq!(left,right);
                }
                if release==0 || release==100 {assert_eq!(m.active(),0);}
                else {assert_eq!(m.active(),1,"large release values keep the tail alive");}
            }
        }
    }
    #[test]
    fn overlapping_cries_keep_both_chorus_tracks_and_third_cry_steals_oldest_player() {
        // Constant quiet PCM lets us check the sum without clipping, while
        // different pans distinguish the two overlapping calls at the output.
        static PCM: [u8;48000] = [16;48000];
        let rate = 12000; let mut m = Mixer::default();
        let mut params = firered_data::cries::CryMode::Normal.params();
        params.chorus = 20;
        m.play_cry(&PCM,params,-64,0.0,rate,rate);
        assert_eq!(m.active(),2);
        let first = m.next_frame(); assert!(first.0>0.0); assert_eq!(first.1,0.0);
        for _ in 0..199 {m.next_frame();}
        let before: Vec<_> = m.voices.iter().map(|v|(v.pos,v.cry_track)).collect();
        m.play_cry(&PCM,params,63,0.0,rate,rate);
        assert_eq!(m.active(),4); assert_eq!(m.latest_cry_player,Some(CRY_PLAYER+1));
        assert_eq!(m.voices[..2].iter().map(|v|(v.pos,v.cry_track)).collect::<Vec<_>>(),before);
        let together = m.next_frame();
        assert!((together.0-first.0-together.1/64.0).abs()<0.00001);
        assert!((together.1-first.0).abs()<0.00001);
        for _ in 0..199 {m.next_frame();}
        m.play_cry(&PCM,params,0,0.0,rate,rate);
        assert_eq!(m.active(),4); assert_eq!(m.latest_cry_player,Some(CRY_PLAYER));
        assert!(m.voices.iter().filter(|v|v.player==CRY_PLAYER).all(|v|v.pos==0.0));
        assert!(m.voices.iter().filter(|v|v.player==CRY_PLAYER+1).all(|v|v.pos>0.0));
    }
    #[test]
    fn cry_players_tie_on_game_clock_and_sample_end_does_not_free_running_sequence() {
        static SHORT: [u8;2] = [0,16];
        static LONG: [u8;48000] = [16;48000];
        let rate=12000; let mut m=Mixer::default();
        let params=firered_data::cries::CryMode::Normal.params();
        m.play_cry(&SHORT,params,0,0.0,rate,rate); m.next_frame();
        assert_eq!(m.active(),0);
        m.play_cry(&LONG,params,0,0.0,rate,rate);
        assert_eq!(m.latest_cry_player,Some(CRY_PLAYER+1),"first sequence is still waiting on xWAIT");
        // Both clocks are still zero: strict > picks player 0 on a tie.
        m.play_cry(&LONG,params,0,0.0,rate,rate);
        assert_eq!(m.latest_cry_player,Some(CRY_PLAYER)); assert_eq!(m.active(),2);
        for _ in 0..rate*3 {m.next_frame();}
        m.play_cry(&SHORT,params,0,0.0,rate,rate);
        assert_eq!(m.latest_cry_player,Some(CRY_PLAYER),"first free player is reused");
    }
    #[test]
    fn ducking_watches_latest_primary_track_not_other_cry_or_its_chorus() {
        static LONG: [u8;48000] = [16;48000];
        let rate=12000; let mut m=Mixer::default();
        let normal=firered_data::cries::CryMode::Normal.params();
        m.play_cry(&LONG,normal,0,0.0,rate,rate);
        for _ in 0..200 {m.next_frame();}
        // With tune 64 and chorus 192 the second track is a semitone lower,
        // so it outlasts the primary. The task only checks primary track 0.
        static SHORT: [u8;600] = [16;600];
        let mut chorus=normal; chorus.chorus=192;
        m.play_cry(&SHORT,chorus,0,0.0,rate,rate);
        for _ in 0..600 {m.next_frame();}
        assert_eq!(m.bgm_duck(),1.0);
        assert!(m.cry_primary_playing(CRY_PLAYER),"older cry still sounds");
        // A fresh shorter call ends its primary before its chorus, between
        // task ticks. Restore at the next tick despite the chorus tail.
        static EDGE: [u8;1180] = [16;1180];
        m.play_cry(&EDGE,chorus,0,0.0,rate,rate);
        let selected=m.latest_cry_player.unwrap();
        for _ in 0..600 {m.next_frame();}
        assert_eq!(m.bgm_duck(),1.0);
        assert!(!m.cry_primary_playing(selected));
        assert!(m.voices.iter().any(|v|v.player==selected && v.cry_track==1));
    }
    #[test]
    fn cry_ducking_waits_two_game_frames_then_checks_on_task_ticks_at_each_device_rate() {
        // A one-sample cry ends immediately. The native task still decrements
        // its counter on two game frames and restores on its third invocation.
        static PCM: [u8;2] = [0,64];
        for rate in [12000, 13379, 44100, 48000] {
            let mut m = Mixer::default();
            m.play_cry(&PCM, firered_data::cries::CryMode::Normal.params(), 0, 0.0, rate, rate);
            let restore_at = (rate * 3 + 59) / 60;
            for _ in 0..restore_at - 1 {
                m.next_frame();
                assert_eq!(m.bgm_duck(), BGM_DUCK, "early restore at device rate {rate}");
            }
            assert_eq!(m.active(), 0, "the cry has already ended");
            m.next_frame(); assert_eq!(m.bgm_duck(), 1.0);
        }
    }
    #[test]
    fn by_mode_doubles_leaves_bgm_volume_alone_but_weak_doubles_ducks_it() {
        use firered_data::cries::CryMode;
        let rate = 48000; let mut m = Mixer::default();
        let cry = firered_data::cries::cry("CHARIZARD").unwrap().cry_id;
        m.command(bgm(sfx::MUS_PALLET), rate);
        assert!(m.command(AudioCommand::Request(SfxRequest::cry(cry, CryMode::Doubles, 0)),rate));
        assert_eq!(m.bgm_duck(), 1.0);
        assert!(m.command(AudioCommand::Request(SfxRequest::cry(cry, CryMode::WeakDoubles, 0)),rate));
        assert_eq!(m.bgm_duck(), BGM_DUCK);
        // A second doubles cry must not clear or restart the existing task.
        for _ in 0..800 {m.next_frame();}
        let before = (m.duck_hold,m.duck_clock);
        m.command(AudioCommand::Request(SfxRequest::cry(cry, CryMode::Doubles, 0)),rate);
        assert_eq!(m.bgm_duck(), BGM_DUCK); assert_eq!((m.duck_hold,m.duck_clock), before);
        for _ in 0..rate {m.next_frame();}
        assert_eq!(m.bgm_duck(), 1.0);
    }
    #[test]
    fn portable_output_plays_se_and_cry_and_stops_all_while_retaining_paused_music() {
        let rate = sfx::WAV_RATE; let mut m = Mixer::default();
        m.command(bgm(sfx::MUS_PALLET),rate);
        assert!(m.command(AudioCommand::Request(SfxRequest::se(sfx::SE_GLASS_FLUTE)),rate));
        let cry = firered_data::cries::cry("CHARIZARD").unwrap().cry_id;
        assert!(m.command(AudioCommand::Request(SfxRequest::cry(cry,firered_data::cries::CryMode::Normal,0)),rate));
        assert!(m.voices.iter().any(|v|v.player==CRY_PLAYER)); assert!(m.active()>=3);
        m.command(AudioCommand::StopAll,rate); assert_eq!(m.active(),0); assert_eq!(m.parked_music.len(),1);
        m.command(AudioCommand::Resume,rate); assert_eq!(m.active(),1);
    }
}

#[cfg(test)]
mod tests_cry_stop {
    use super::*;
    use crate::sfx::{AudioCommand,SfxRequest};
    use firered_data::cries::{cry,CryMode};
    #[test]
    fn stop_latest_cry_kills_linked_tracks_preserves_other_player_and_detached_tails() {
        let c=cry("BULBASAUR").unwrap();
        for rate in [32000,44100,48000] {
            let mut m=Mixer::default();
            assert!(m.command(AudioCommand::Request(SfxRequest::bgm(firered_data::sfx::MUS_PALLET)),rate));
            assert!(m.command(AudioCommand::Request(SfxRequest::se(firered_data::sfx::SE_SELECT)),rate));
            m.command(AudioCommand::Request(SfxRequest::cry(c.cry_id,CryMode::Doubles,0)),rate);assert_eq!(m.latest_cry_player,Some(CRY_PLAYER));
            m.command(AudioCommand::Request(SfxRequest::cry(c.cry_id,CryMode::Roar1,0)),rate);assert_eq!(m.latest_cry_player,Some(CRY_PLAYER+1));
            for _ in 0..(rate*11/60+3) {m.next_frame();}
            assert!(m.voices.iter().any(|v|v.player==CRY_PLAYER+1 && !v.cry_linked(m.frames)),"natural detached release tail");
            m.command(AudioCommand::Request(SfxRequest::cry(c.cry_id,CryMode::Normal,0)),rate);assert_eq!(m.latest_cry_player,Some(CRY_PLAYER+1));
            let other=m.voices.iter().filter(|v|v.player==CRY_PLAYER && v.cry_linked(m.frames)).count();assert!(other>0);
            let tails:Vec<_>=m.voices.iter().filter(|v|v.player==CRY_PLAYER+1 && !v.cry_linked(m.frames)).map(|v|(v.pos,v.cry_track)).collect();assert!(!tails.is_empty());
            let unrelated:Vec<_>=m.voices.iter().filter(|v|!is_cry_player(v.player)).map(|v|(v.player,v.pos)).collect();assert!(!unrelated.is_empty());let duck=m.duck_hold;
            m.command(AudioCommand::StopCryAndClearSongs,rate);
            assert!(!m.cry_primary_playing(CRY_PLAYER+1));assert_eq!(m.voices.iter().filter(|v|v.player==CRY_PLAYER && v.cry_linked(m.frames)).count(),other,"other player stops only through next SoundMain template clear");
            assert_eq!(m.voices.iter().filter(|v|v.player==CRY_PLAYER+1 && !v.cry_linked(m.frames)).map(|v|(v.pos,v.cry_track)).collect::<Vec<_>>(),tails);
            assert_eq!(m.voices.iter().filter(|v|!is_cry_player(v.player)).map(|v|(v.player,v.pos)).collect::<Vec<_>>(),unrelated);assert_eq!(m.duck_hold,duck);assert!(!m.music_paused);
            for _ in 0..(rate/60+2) {m.next_frame();}
            assert!(!m.cry_primary_playing(CRY_PLAYER));assert!(m.voices.iter().any(|v|is_cry_player(v.player)),"template clear releases tails instead of StopAll");
        }
    }
}

#[cfg(test)]
#[path = "credits_cry_mixer_tests.rs"]
mod credits_cry_mixer_tests;

#[cfg(test)]
mod tests_owned_portable_output {
    use super::*;
    use crate::sfx::AudioCommand;

    #[test]
    fn owned_stereo_music_command_retains_pcm_and_loops_at_source_frame() {
        let samples: Arc<[i16]> = Arc::from([1000, -1000, 2000, -2000, 3000, -3000]);
        let weak = Arc::downgrade(&samples);
        let mut mixer = Mixer::default();
        assert!(mixer.command(AudioCommand::PreviewMusic {
            samples: samples.clone(), rate: 8000, channels: 2, volume: 127,
            loop_start: 1, id: 0x6000,
        }, 8000));
        drop(samples);
        assert!(weak.upgrade().is_some());
        let frames: Vec<_> = (0..5).map(|_| mixer.next_frame()).collect();
        assert!(frames[0].0 > 0.001 && frames[0].1 < -0.001);
        assert_eq!(frames[3], frames[1]);
        assert_eq!(frames[4], frames[2]);
        drop(mixer);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn owned_sound_command_normalizes_pcm_once_and_stops_by_its_id() {
        let mut mixer = Mixer::default();
        mixer.command(AudioCommand::PreviewSound {
            samples: Arc::from([16000, 16000, 16000]), rate: 8000,
            volume: 127, pan: 0, id: 0x7000,
        }, 8000);
        let (left, right) = mixer.next_frame();
        assert!(left > 0.1 && left < 0.55);
        assert_eq!(left, right);
        assert_eq!(mixer.stop_song(0x7000), 1);
        assert_eq!(mixer.active(), 0);
    }
}

#[cfg(test)] mod credits_audio_tests{
 use super::*;
 #[test] fn credits_cry_plays_samples_without_ducking_or_resetting_existing_duck(){
  let cry=firered_data::cries::cry("PIKACHU").unwrap();let mut m=Mixer::default();let mut params=firered_data::cries::CryMode::Normal.params();params.volume=125;
  m.play_cry_with_ducking(cry.wav,params,0,0.0,cry.rate,cry.rate,false);
  assert_eq!(m.bgm_duck,1.0);assert_eq!(m.duck_hold,0);
  assert!((0..cry.frames).any(|_|{let(l,r)=m.next_frame();l.abs()>0.001||r.abs()>0.001}),"cry contains audible samples");
  m.bgm_duck=BGM_DUCK;m.duck_hold=2;m.play_cry_with_ducking(cry.wav,params,0,0.0,cry.rate,cry.rate,false);assert_eq!(m.bgm_duck,BGM_DUCK);assert_eq!(m.duck_hold,2);
 }
}

#[cfg(test)]
#[path = "tests/audio_bus_m4a_parity_tests.rs"]
mod audio_bus_m4a_parity_tests;
