//! The port's sound-event bus (M510, extended in M511).
//!
//! The decomp asks for a sound with `PlaySE` / `PlaySE1WithPanning` /
//! `PlayBGM` / `PlayFanfare` and the m4a engine starts it on one of the four
//! `gMPlayTable` players (`src/sound.c`, `src/m4a.c`:
//! `m4aSongNumStart` → `MPlayStart`). Call sites record requests and forward
//! accepted commands to the shared PCM mixer through optional native or
//! browser output:
//!
//! ```text
//! game.sfx.play(SE_SELECT)                       // PlaySE(SE_SELECT)
//! game.sfx.play_panned(SE_EFFECTIVE, 63)         // PlaySE2WithPanning(…)
//! game.sfx.bgm(MUS_VS_WILD)                      // PlayBGM(MUS_VS_WILD)
//! game.sfx.fanfare(MUS_HEAL)                     // PlayFanfare(MUS_HEAL)
//! ```
//!
//! Every entry point funnels into [`SfxBus::request`], which applies the
//! ROM's own gates and produces one unified [`SfxEvent`] — the same shape
//! whether the request came from a menu, the battle, a ball throw or a move
//! animation:
//!
//! - **priority gate** (`MPlayStart`, src/m4a.c:611-666 with `unk_B` from
//!   `gMPlayTable`, src/m4a.c:87): a start on a *busy* SE1/SE2 player is
//!   **dropped** unless the new song's priority (`midi.cfg -P`) is at least
//!   the playing one's. BGM and SE3 are never gated (`unk_B` 0).
//! - **busy window**: a player stays busy for the song's own length
//!   (`midi.cfg` + the MIDI's tempo map, in GBA frames); `sFanfares`' own
//!   duration (src/sound.c:49-64) is what a fanfare holds for.
//! - **pan / volume** are request and event fields: the panning APIs pass a
//!   pan (±64 attacker/target), and every song carries its own `VOL` scale
//!   (`midi.cfg -V`, 0..127).
//! - `PlayBGM`'s `MUS_NONE` → `mus_dummy` (id 0) and `gDisableMusic` are
//!   modelled in [`SfxBus::bgm`].
//!
//! Events are frame-stamped with [`SfxBus::frame`], which counts `update`
//! calls since boot — the same clock the debug protocol's traces stamp their
//! records with, so a trace record's `f` is the frame an event fired on. The
//! last [`RECENT_CAP`] events are kept for `debug_server_state()`'s `sfx` key
//! and for tests (`names_on(frame)`).
//!
//! An audio backend, if one is ever wired, drains the same events: [`request`]
//! is the single funnel every call site goes through.
//!
//! [`request`]: SfxBus::request

use std::collections::VecDeque;

use firered_data::sfx;

/// The id a cry event carries when the species has no rendered sample (M554
/// renders the whole dex, so this is the defensive path for names outside
/// the pokedex).
pub const NO_CRY: u16 = u16::MAX;

/// How many of the most recent events the bus keeps (the debug server's
/// window; `total` counts them all).
pub const RECENT_CAP: usize = 64;

/// The `gMPlayTable` players: 0 BGM, 1 SE1, 2 SE2, 3 SE3.
pub const NUM_PLAYERS: usize = 4;

/// A cry with no rendered entry (`cry_of_id` misses): the bus still holds the
/// player for this long (`waitmoncry` then has something to wait on, M585).
const DEFAULT_CRY_FRAMES: u32 = 60;

/// `SOUND_PAN_ATTACKER` (include/constants/battle_anim.h:317): the attacking
/// side sits on the left.
pub const SOUND_PAN_ATTACKER: i8 = -64;
/// `SOUND_PAN_TARGET` (include/constants/battle_anim.h:318).
pub const SOUND_PAN_TARGET: i8 = 63;

/// Which decomp call the request stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxSource {
    /// `PlaySE(id)` — the plain one, no panning.
    PlaySe,
    /// `PlaySE1WithPanning` / `PlaySE2WithPanning` / `PlaySE12WithPanning` /
    /// `SE12PanpotControl`.
    PannedSe,
    /// `PlayBGM(id)` — map music, battle music, the victory themes.
    PlayBgm,
    /// `PlayFanfare(id)` / `PlayFanfareByFanfareNum(num)`.
    PlayFanfare,
    /// A move animation's `playsound` / `playse` command.
    MoveAnim,
    /// The ball-throw choreography (`TossBallAnimation`).
    BallAnim,
    /// A battle cue outside the animations: effectiveness, faint, exp.
    Battle,
    /// `PlayCry_Normal` / `PlayCry_ByMode` — a species' cry (M529). The id
    /// is `SpeciesToCryId`, not a song id.
    Cry,
    /// `PlayCry_NormalNoDucking(..., CRY_VOLUME_RS, CRY_PRIORITY_NORMAL)`.
    /// Credits keep the BGM untouched and use the original R/S volume125.
    CryNoDuckingRs,
    /// PlayCry_ReleaseDouble: volume120, original mode, no restore task.
    CryReleaseDouble,
    /// PlayCry_Script always ducks, including CRY_MODE_DOUBLES.
    ScriptCry,
    /// StopCryAndClearCrySongs, on the latest cry player only.
    CryStopClear,
    /// IsCryPlayingOrClearCrySongs then conditional StopCryAndClearCrySongs.
    CryPollStopClear,
    /// `m4aMPlayStop(&gMPlayInfo_BGM)` — `EXT_CTRL_CODE_PAUSE_MUSIC`
    /// (src/text.c:751-753): the BGM player goes quiet where it is.
    BgmPause,
    /// `m4aMPlayContinue(&gMPlayInfo_BGM)` — `EXT_CTRL_CODE_RESUME_MUSIC`
    /// (:754-756): the song picks up from where it was stopped.
    BgmResume,
    /// `PlaySE` for a cue that *loops* until stopped (M556): the battle's
    /// low-HP beep (`HandleLowHpMusicChange`, src/battle_gfx_sfx_util.c:811-832).
    LoopSe,
    /// `m4aSongNumStop(id)` (include/m4a.h:13) — the low-HP beep's stop
    /// (src/battle_controller_player.c:803-840, battle_main.c:1470/3937).
    LoopSeStop,
    /// IsBattleSEPlaying's timeout stops SE1 and SE2, retaining BGM/cry.
    StopSePlayers,
    /// SE12PanpotControl retunes both live SE players without restarting them.
    SePanpot,
}

impl SfxSource {
    /// The name the debug state prints.
    pub fn name(self) -> &'static str {
        match self {
            SfxSource::PlaySe => "play-se",
            SfxSource::PannedSe => "play-se-panned",
            SfxSource::PlayBgm => "play-bgm",
            SfxSource::PlayFanfare => "play-fanfare",
            SfxSource::MoveAnim => "move-anim",
            SfxSource::BallAnim => "ball-anim",
            SfxSource::Battle => "battle",
            SfxSource::Cry => "cry",
            SfxSource::CryNoDuckingRs => "cry-no-ducking-rs",
            SfxSource::CryReleaseDouble => "cry-release-double",
            SfxSource::ScriptCry => "cry-script",
            SfxSource::CryStopClear => "cry-stop-clear",
            SfxSource::CryPollStopClear => "cry-poll-stop-clear",
            SfxSource::BgmPause => "bgm-pause",
            SfxSource::BgmResume => "bgm-resume",
            SfxSource::LoopSe => "loop-se",
            SfxSource::LoopSeStop => "loop-se-stop",
            SfxSource::StopSePlayers => "stop-se-players",
            SfxSource::SePanpot => "se-panpot",
        }
    }
}

/// One sound request, in the decomp's terms: an id, the pan the call passed
/// (`None` = the plain `PlaySE`), and which call it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SfxRequest {
    pub id: u16,
    pub pan: Option<i8>,
    pub source: SfxSource,
    /// The `CRY_MODE_*` a cry request carries (M529).
    pub cry_mode: Option<firered_data::cries::CryMode>,
}

impl SfxRequest {
    pub(crate) fn se_pan(pan: i8) -> Self {
        Self { id: 0, pan: Some(pan), source: SfxSource::SePanpot, cry_mode: None }
    }

    /// `PlaySE(id)`.
    pub fn se(id: u16) -> Self {
        Self { id, pan: None, source: SfxSource::PlaySe, cry_mode: None }
    }

    /// `PlaySE(id)` for a cue that loops until stopped (M556).
    pub fn loop_se(id: u16) -> Self {
        Self { id, pan: None, source: SfxSource::LoopSe, cry_mode: None }
    }

    /// `m4aSongNumStop(id)` — the stop half of a looping cue.
    pub fn stop_loop_se(id: u16) -> Self {
        Self { id, pan: None, source: SfxSource::LoopSeStop, cry_mode: None }
    }

    /// `m4aMPlayStop(&gMPlayInfo_SE1/SE2)`, not a song-id stop.
    pub fn stop_se_players() -> Self {
        Self { id: u16::MAX, pan: None, source: SfxSource::StopSePlayers, cry_mode: None }
    }

    /// A `playsound`/`PlaySE*WithPanning` cue.
    pub fn panned(id: u16, pan: i8, source: SfxSource) -> Self {
        Self { id, pan: Some(pan), source, cry_mode: None }
    }

    /// `PlayBGM(id)`.
    pub fn bgm(id: u16) -> Self {
        Self { id, pan: None, source: SfxSource::PlayBgm, cry_mode: None }
    }

    /// `PlayFanfare(id)`.
    pub fn fanfare(id: u16) -> Self {
        Self { id, pan: None, source: SfxSource::PlayFanfare, cry_mode: None }
    }

    /// `PlayCry_Normal(species, pan)` / `PlayCry_ByMode(species, pan, mode)`
    /// (M529): `id` is `SpeciesToCryId`, and the mode's parameters ride
    /// along in `cry_mode`.
    pub fn cry(cry_id: u16, mode: firered_data::cries::CryMode, pan: i8) -> Self {
        Self { id: cry_id, pan: Some(pan), source: SfxSource::Cry, cry_mode: Some(mode) }
    }
    pub fn cry_no_ducking_rs(cry_id: u16, pan: i8) -> Self {
        Self { id: cry_id, pan: Some(pan), source: SfxSource::CryNoDuckingRs,
            cry_mode: Some(firered_data::cries::CryMode::Normal) }
    }
    /// Shared event/mixer parameters for the original no-ducking caller.
    /// Keep Normal's pitch, held length, release and chorus; only its caller's
    /// explicit CRY_VOLUME_RS125 differs from sound.c's ordinary volume120.
    pub fn cry_params(self) -> firered_data::cries::CryParams {
        if self.source == SfxSource::CryNoDuckingRs {
            let mut params = firered_data::cries::CryMode::Normal.params();
            params.volume = 125;
            params
        } else { self.cry_mode.unwrap_or(firered_data::cries::CryMode::Normal).params() }
    }
    pub fn cry_ducks_bgm(self) -> bool {
        self.source != SfxSource::CryNoDuckingRs && self.source != SfxSource::CryReleaseDouble && (self.source == SfxSource::ScriptCry
            || self.cry_mode.unwrap_or(firered_data::cries::CryMode::Normal) != firered_data::cries::CryMode::Doubles)
    }
    pub fn stop_cry_and_clear(only_if_playing:bool)->Self {
        Self {id:NO_CRY,pan:None,source:if only_if_playing {SfxSource::CryPollStopClear}else{SfxSource::CryStopClear},cry_mode:None}
    }
    pub fn script_cry(cry_id: u16, mode: firered_data::cries::CryMode) -> Self {
        Self { id: cry_id, pan: Some(0), source: SfxSource::ScriptCry, cry_mode: Some(mode) }
    }
}

/// Accepted output commands, independent of the native/browser device.
#[derive(Debug, Clone)]
pub enum AudioCommand {
    Request(SfxRequest), Fade { speed: u8, up: bool }, Pause, Resume, StopAll,
    PolledFanfare,
    ClearCrySongs,
    StopCryAndClearSongs,
    StopPlayer(u8),
    BgmVolume(u16),
    SuspendTasks(bool),
    PreviewMusic { samples: std::sync::Arc<[i16]>, rate: u32, channels: u16, volume: u8, loop_start: u32, id: u16 },
    PreviewSound { samples: std::sync::Arc<[i16]>, rate: u32, volume: u8, pan: i8, id: u16 },
    PreviewCry { samples: std::sync::Arc<[i16]>, rate: u32, params: firered_data::cries::CryParams, pan: i8, duck: bool },
}

/// One sound event: which id fired, on which frame, and how the ROM's gates
/// treated it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxEvent {
    /// The frame `update` was on when it fired (0 = before the first frame).
    pub frame: u32,
    /// The decomp id (include/constants/songs.h).
    pub id: u16,
    /// That id's constant name (`SE_SELECT`), from `firered_data::sfx`.
    pub name: std::borrow::Cow<'static,str>,
    /// The pan the call passed (0 = centred; the plain `PlaySE` leaves it 0).
    pub pan: i8,
    /// The song's own `VOL` scale (`midi.cfg -V`, 0..127).
    pub volume: u8,
    pub source: SfxSource,
    /// False when `MPlayStart`'s priority gate dropped the request (the
    /// player was busy with something at least as important).
    pub started: bool,
    /// For a cry: the `CRY_MODE_*` the call passed (`PlayCry_ByMode`'s own
    /// argument, M529). `None` for everything else.
    pub cry_mode: Option<&'static str>,
}

impl SfxEvent {
    /// The `gMPlayTable` player the id runs on (0 BGM, 1 SE1, 2 SE2, 3 SE3),
    /// from the song table; `None` for an id the table does not carry.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn starting_player(&self) -> Option<u8> {
        sfx::lookup(self.id).map(|s| s.player)
    }

    /// `{"frame": 12, "id": 5, "name": "SE_SELECT", "pan": 0, "volume": 80,
    ///   "source": "play-se", "started": true}`.
    pub fn json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({
            "frame": self.frame,
            "id": self.id,
            "name": self.name,
            "pan": self.pan,
            "volume": self.volume,
            "source": self.source.name(),
            "started": self.started,
        });
        if let Some(mode) = self.cry_mode {
            v["cry_mode"] = serde_json::json!(mode);
        }
        v
    }
}

/// One `gMPlayTable` player's live state.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct PlayerSlot {
    /// `(id, priority)` of the song playing, if any.
    current: Option<(u16, u8)>,
    /// Frame the song ends at (`current` is stale after it).
    free_at: u32,
    /// What took the player (M585): the scripts' `waitse` family waits for a
    /// *kind* of sound — `IsSEPlaying` is the SE players alone, the fanfare
    /// task is its own (`src/sound.c:612-619`, `src/scrcmd.c:889-918`), and
    /// the port's fanfare takes the song's own player.
    source: Option<SfxSource>,
}

/// Platform-injected preview/WebAudio bridge (e.g. `firered-web::web_audio`),
/// decoupling `firered-app` from `wasm-bindgen` / JS module imports.
#[derive(Clone, Copy)]
pub struct ExternalPreviewAudioBackend {
    pub set_preview_frame: fn(u32),
    pub set_stereo: fn(bool),
    pub set_se_pan: fn(i8),
    pub stop: fn(u16),
    pub pause: fn(bool),
    pub fade: fn(u8, bool),
    pub release_buffer: fn(&str),
    pub play: fn(u16, SfxSource, u8, i8),
    pub preview_music: fn(&firered_data::studio_audio::PreviewMusic, bool),
    pub preview_sound: fn(&firered_data::studio_audio::PreviewSound, u8, i8, bool),
    pub cry_view_with_params:
        fn(firered_data::cries::CryView<'_>, firered_data::cries::CryParams, i8, bool, bool),
}

static EXTERNAL_PREVIEW_AUDIO: std::sync::Mutex<Option<ExternalPreviewAudioBackend>> =
    std::sync::Mutex::new(None);

pub fn register_external_preview_audio_backend(backend: ExternalPreviewAudioBackend) {
    *EXTERNAL_PREVIEW_AUDIO.lock().expect("preview audio backend lock") = Some(backend);
}

#[inline]
pub(crate) fn external_preview_audio() -> Option<ExternalPreviewAudioBackend> {
    #[cfg(feature = "web-audio")]
    {
        *EXTERNAL_PREVIEW_AUDIO.lock().expect("preview audio backend lock")
    }
    #[cfg(not(feature = "web-audio"))]
    {
        None
    }
}

#[inline]
pub(crate) fn notify_external_preview_frame(frame: u32) {
    if let Some(b) = external_preview_audio() {
        (b.set_preview_frame)(frame);
    }
}

/// The game's sound-event log: a frame counter, the four players' busy
/// state, and the events fired so far.
#[derive(Debug, Default)]
pub struct SfxBus {
    #[cfg(feature = "web-audio")]
    preview_buffers: std::collections::HashSet<String>,
    preview_cries:std::sync::Arc<firered_data::studio_audio::PreviewCries>,
    preview_sounds:std::sync::Arc<firered_data::studio_audio::PreviewSounds>,
    preview_music:std::sync::Arc<firered_data::studio_audio::PreviewMusicCatalog>,
    #[cfg(feature = "web-audio")]
    preview_sound_buffers: std::collections::HashSet<String>,
    #[cfg(feature = "web-audio")]
    preview_music_buffers: std::collections::HashSet<String>,
    cry_sources:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    frame: u32,
    total: u32,
    recent: VecDeque<SfxEvent>,
    external_audio: bool,
    sound_stereo: bool,
    audio_commands: Vec<AudioCommand>,
    players: [PlayerSlot; NUM_PLAYERS],
    /// `gDisableMusic` (src/sound.c:66): `PlayBGM` asks for `mus_dummy`
    /// instead of the song while set.
    music_disabled: bool,
    /// Current m4a BGM volume control. None is the initial full-volume 256.
    bgm_control_volume: Option<u16>,
    /// Original gDisableHelpSystemVolumeReduce, owned by Pokédex open/close.
    help_volume_reduction_disabled: bool,
    tasks_suspended: bool,
    /// Legacy bare-sample endpoint used by calibrated opening/evolution gates.
    cry_free_at: u32,
    /// Logical Task_DuckBGMForPokemonCry and latest primary-channel endpoint.
    cry_task_counter: Option<u8>,
    cry_primary_end: u32,
    /// Field script polling precedes RunTasks; observe a stopped task next frame.
    cry_task_stopped_at: Option<u32>,
    /// `{PAUSE_MUSIC}` stopped the BGM player (`m4aMPlayStop`): the song is
    /// still loaded, just silent (`{RESUME_MUSIC}` continues it).
    music_paused: bool,
    /// The song the last BGM request started (`GetCurrentMapMusic`'s own
    /// reading for `Overworld_ChangeMusicTo`, src/overworld.c:1098).
    current_bgm: Option<u16>,
    /// FadeOutMapMusic's state5 is separate from whether a loop is audible.
    map_music: firered_data::map_music::MapMusic,
    bgm_tracks_active: bool,
    fanfare_task_counter: Option<u16>,
    /// PlayFanfareByFanfareNum without CreateFanfareTask: only WaitFanfare
    /// advances this counter (Party Rare Candy), including while text prints.
    polled_fanfare_counter: Option<u16>,
    bgm_fade: BgmFade,
    bgm_raster: firered_data::bgm_scanlines::BgmRasterClock,
    /// The output backend (M512). `None` in every build without the `audio`
    /// feature, and until [`Self::enable_audio`] opens a device — the bus
    /// itself works identically either way.
    #[cfg(feature = "audio")]
    audio: Option<crate::audio::AudioOut>,
}

/// FadeOutBody's sound-tick arithmetic, independent of the output device.
#[derive(Debug, Default, Clone, Copy)]
struct BgmFade { interval: u8, counter: u8, volume: u8, up: bool }
impl BgmFade {
    fn new(speed: u8) -> Self { Self { interval: speed, counter: speed, volume: 64, up:false } }
    fn tick(&mut self) -> bool {
        if self.interval == 0 { return false; }
        self.counter = self.counter.wrapping_sub(1);
        if self.counter != 0 { return false; }
        self.counter = self.interval;
        if self.up {
            self.volume=(self.volume+4).min(64);
            if self.volume==64 {self.interval=0;}
        } else {
            self.volume = self.volume.saturating_sub(4);
            if self.volume == 0 { self.interval = 0; return true; }
        }
        false
    }
}

// Only `request` / `frame_tick` / `json` and the themed helpers are used by
// the game loop itself; the rest is the observation surface (the debug
// server, tests).
#[cfg_attr(not(test), allow(dead_code))]
impl SfxBus {
    pub fn new() -> Self {
        Self::default()
    }
    /// Register an external output device before the first game frame.
    pub fn enable_external_audio(&mut self) {
        if self.external_audio { return; }
        if let Some(b) = external_preview_audio() {
            for id in self.players.iter().filter_map(|player| player.current.map(|(id, _)| id)) {
                (b.stop)(id);
            }
        }
        self.external_audio = true;
        if let Some((id, _)) = self.players[0].current {
            if let Some(track) = self.preview_music.get_by_id(id) {
                self.output(AudioCommand::PreviewMusic { samples: track.samples.clone(), rate: track.rate, channels: track.channels, volume: track.volume, loop_start: track.loop_start, id: track.id });
            } else {
                self.output(AudioCommand::Request(SfxRequest::bgm(id)));
            }
            if self.music_paused { self.output(AudioCommand::Pause); }
        }
    }
    pub fn sound_stereo(&self) -> bool { self.sound_stereo }

    /// SetPokemonCryStereo switches the two hardware output buses for the whole mix.
    pub fn set_sound_stereo(&mut self, stereo: bool) {
        self.sound_stereo = stereo;
        #[cfg(feature = "audio")]
        if let Some(audio) = &self.audio { audio.set_stereo(stereo); }
        if !self.external_audio {
            if let Some(b) = external_preview_audio() {
                (b.set_stereo)(stereo);
            }
        }
    }

    pub fn take_audio_commands(&mut self) -> Vec<AudioCommand> { std::mem::take(&mut self.audio_commands) }
    /// Drain queued audio commands in-place without freeing `audio_commands`'s heap capacity.
    pub fn drain_audio_commands<F: FnMut(AudioCommand)>(&mut self, mut f: F) {
        for cmd in self.audio_commands.drain(..) {
            f(cmd);
        }
    }
    fn output(&mut self, command: AudioCommand) {
        if self.external_audio { self.audio_commands.push(command.clone()); }
        #[cfg(feature = "audio")]
        if let Some(audio) = &self.audio { audio.command(command); }
    }


    /// Frames of play so far — one per `update`.
    pub fn frame(&self) -> u32 {
        self.frame
    }

    /// Events fired since boot (including ones already dropped from
    /// [`Self::recent`]).
    pub fn total(&self) -> u32 {
        self.total
    }

    /// Standalone complete sound frame for probes and screens.
    pub fn frame_tick(&mut self) {self.begin_frame();self.finish_frame();}
    /// Timestamp events before callbacks; cry timing retains its own owner.
    pub fn begin_frame(&mut self) {
        self.frame=self.frame.wrapping_add(1);
        if let Some(counter) = &mut self.cry_task_counter {
            if *counter > 0 { *counter -= 1; }
            else if self.frame >= self.cry_primary_end {
                self.cry_task_counter = None;
                self.cry_task_stopped_at = Some(self.frame);
                self.bgm_control_volume = Some(256);
            }
        }
    }
    /// HELP replaces the game callbacks: RunTasks does not run, while the
    /// global SoundMain clock and event timestamp still advance.
    pub fn begin_suspended_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }
    /// main.c polls MapMusicMain after game callbacks/RunTasks, before
    /// VBlank SoundMain. Keeping this at the frame end also starts state1
    /// requests issued by the current script/evolution callback this frame.
    pub fn finish_frame(&mut self) {
        if let Some(counter)=self.fanfare_task_counter.as_mut() {
            if *counter>0 {*counter-=1;}else{self.fanfare_task_counter=None;self.music_paused=false;}
        }
        self.finish_sound_frame();
    }
    /// MapMusicMain is outside CallCallbacks in main.c. SoundMain fades also
    /// continue; Task_Fanfare retains its counter while HELP owns callbacks.
    pub fn finish_suspended_frame(&mut self) {
        self.finish_sound_frame();
    }
    fn finish_sound_frame(&mut self) {
        let fanfare_active=self.fanfare_task_counter.is_some();
        if let Some(action)=self.map_music.tick(self.bgm_tracks_active,fanfare_active) {
            use firered_data::map_music::Action;
            match action {
                Action::Play(song)=>{self.start_bgm(song);},
                Action::FadeIn(song,speed)=>{
                    self.start_bgm(song);
                    self.bgm_fade=BgmFade {interval:speed,counter:speed,volume:0,up:true};
                    self.output(AudioCommand::Fade {speed,up:true});
                },
            }
            self.current_bgm=Some(self.map_music.current);
        }
        self.finish_interrupted_callback_frame();
    }
    /// A CPU callback spanning VBlank has not reached MapMusicMain or the
    /// remaining RunTasks yet. Only the interrupt's SoundMain fade advances.
    pub(crate) fn finish_interrupted_callback_frame(&mut self) {
        if self.bgm_fade.tick() {
            self.bgm_tracks_active = false;
            self.players[0].current = None;
            self.bgm_raster.reset();
        }
    }
    /// VBlankIntr's m4aSoundMain pass, advancing the BGM sequencer/voice load.
    pub(crate) fn vblank_sound_tick(&mut self) {
        self.bgm_raster.step_vblank(self.music_paused || !self.bgm_tracks_active);
    }
    pub(crate) fn last_sound_scanlines(&self) -> u16 {
        self.bgm_raster.last_scanlines()
    }
    /// IsCryFinished checks the ducking task, not the raw sample duration.
    pub fn script_cry_finished(&mut self) -> bool {
        let finished = self.cry_task_counter.is_none()
            && self.cry_task_stopped_at.is_none_or(|stopped| self.frame > stopped);
        if finished { self.output(AudioCommand::ClearCrySongs); }
        finished
    }


    /// `IsSEPlaying` (src/sound.c:612-619): an SE is still on one of the SE
    /// players. Returns the frame it frees at — what `waitse` waits out
    /// (M585). The fanfare is *not* an SE here, the way `IsFanfareTaskInactive`
    /// is its own predicate.
    pub fn se_busy_until(&self) -> Option<u32> {
        self.busy_until(|src| {
            matches!(
                src,
                SfxSource::PlaySe | SfxSource::PannedSe | SfxSource::LoopSe
            )
        })
    }

    /// `IsFanfareTaskInactive` (src/scrcmd.c:909-918): the fanfare player.
    pub fn fanfare_busy_until(&self) -> Option<u32> {
        self.busy_until(|src| matches!(src, SfxSource::PlayFanfare))
    }

    /// IsFanfareTaskInactive observes Task_Fanfare's lifetime. A player may
    /// finish its notes before this task's zero-counter destruction callback.
    pub(crate) fn fanfare_task_active(&self) -> bool {
        self.fanfare_task_counter.is_some()
    }

    /// `IsCryFinished` (src/scrcmd.c:2097-2101): the cry's own length
    /// (`assets/cries/index.json`'s frames).
    pub fn cry_busy_until(&self) -> Option<u32> {
        (self.cry_free_at > self.frame).then_some(self.cry_free_at)
    }

    /// `IsCryFinished()` as the evolution scene reads it (M878): the ROM's cry
    /// player keeps its track bit set while the last note's *release* rings, so
    /// the gate opens `release` frames after the samples are done — a measured
    /// tail, not `cry_busy_until`'s bare length.
    pub fn cry_finished_after(&self, release: u32) -> bool {
        self.cry_free_at.saturating_add(release) <= self.frame
    }

    /// `IsSEPlaying()` with the same release tail (M878): true while any SE
    /// player is inside its cue's samples *or* the `release` frames after them.
    pub fn se_playing_after(&self, release: u32) -> bool {
        self.players.iter().any(|slot| {
            matches!(
                slot.source,
                Some(SfxSource::PlaySe | SfxSource::PannedSe | SfxSource::LoopSe)
            ) && slot.free_at.saturating_add(release) > self.frame
        })
    }

    /// Original IsSEPlaying tests both m4a SE players, independent of which
    /// host caller logged the sound. Cries and BGM have separate players.
    pub(crate) fn native_se_playing(&self)->bool {
        [1usize,2].into_iter().any(|i|self.players[i].free_at>self.frame)
    }

    /// The latest `free_at` among the players whose last request matches
    /// `want` — `None` when none of them is still busy.
    fn busy_until(&self, want: impl Fn(SfxSource) -> bool) -> Option<u32> {
        self.players
            .iter()
            .filter(|slot| slot.free_at > self.frame && slot.source.is_some_and(&want))
            .map(|slot| slot.free_at)
            .max()
    }

    pub fn set_preview_sounds(&mut self,sounds:std::sync::Arc<firered_data::studio_audio::PreviewSounds>){
        if std::sync::Arc::ptr_eq(&self.preview_sounds,&sounds){return;}
        #[cfg(feature = "web-audio")]
        if let Some(b) = external_preview_audio() {
            for key in self.preview_sound_buffers.drain() { (b.release_buffer)(&key); }
        } else {
            self.preview_sound_buffers.clear();
        }
        self.preview_sounds=sounds;
    }
    pub fn set_preview_music(&mut self,music:std::sync::Arc<firered_data::studio_audio::PreviewMusicCatalog>){
        if std::sync::Arc::ptr_eq(&self.preview_music,&music){return;}
        #[cfg(feature = "web-audio")]
        if let Some(b) = external_preview_audio() {
            for key in self.preview_music_buffers.drain() { (b.release_buffer)(&key); }
        } else {
            self.preview_music_buffers.clear();
        }
        self.preview_music=music;
    }
    pub fn is_music(&self,name:&str)->bool{self.preview_music.get(name).is_some()||sfx::id_of(name).is_some_and(|id|id==sfx::MUS_NONE||id==sfx::MUS_DUMMY||sfx::music_for(id).is_some())}
    pub fn music_id(&self,name:&str)->Option<u16>{self.preview_music.get(name).map(|m|m.id).or_else(||sfx::id_of(name))}

    pub fn sound_id(&self,name:&str)->Option<u16>{self.preview_sounds.get(name).map(|s|s.id).or_else(||sfx::id_of(name))}
    pub fn is_sound_effect(&self,name:&str)->bool{self.preview_sounds.get(name).is_some()||sfx::lookup_name(name).is_some_and(|s|sfx::is_se(s.id))}

    /// `PlaySE(id)`: record the request against the current frame.
    pub fn play(&mut self, id: u16) -> SfxEvent {
        self.request(SfxRequest::se(id))
    }

    /// `PlaySE1WithPanning` / `PlaySE2WithPanning` / `SE12PanpotControl`:
    /// the same request with a pan (±64 = attacker/target).
    pub fn play_panned(&mut self, id: u16, pan: i8) -> SfxEvent {
        self.request(SfxRequest::panned(id, pan, SfxSource::PannedSe))
    }

    /// `PlaySE(id)` for a cue that loops until stopped (M556) — the battle's
    /// low-HP beep: the ROM starts it once and calls `m4aSongNumStop` when the
    /// bar leaves the red band or the battle ends.
    pub fn loop_se(&mut self, id: u16) -> SfxEvent {
        self.request(SfxRequest { id, pan: None, source: SfxSource::LoopSe, cry_mode: None })
    }

    /// `m4aSongNumStop(id)` (include/m4a.h:13): the song goes quiet *now* and
    /// its player is free again. Logged even when nothing was playing — the
    /// ROM's call happens either way (`started` says whether it cut a voice).
    #[inline]
    fn push_recent(&mut self, event: &SfxEvent) {
        #[cfg(target_os = "none")]
        {
            let _ = event;
        }
        #[cfg(not(target_os = "none"))]
        {
            self.recent.push_back(event.clone());
            while self.recent.len() > RECENT_CAP {
                self.recent.pop_front();
            }
        }
    }

    pub fn stop_se(&mut self, id: u16) -> SfxEvent {
        if !self.external_audio {
            if let Some(b) = external_preview_audio() {
                (b.stop)(id);
            }
        }
        let song = sfx::lookup(id);
        let player = song.map(|s| s.player as usize).unwrap_or(1).min(NUM_PLAYERS - 1);
        let was_playing = self.players[player].current.map(|(cur, _)| cur) == Some(id);
        if was_playing {
            self.players[player].current = None;
            self.players[player].free_at = self.frame;
        }
        self.output(AudioCommand::Request(SfxRequest::stop_loop_se(id)));
        let event = SfxEvent {
            frame: self.frame,
            id,
            name: sfx::name_of(id).into(),
            pan: 0,
            volume: song.map(|s| s.volume).unwrap_or(0),
            source: SfxSource::LoopSeStop,
            started: was_playing,
            cry_mode: None,
        };
        self.total = self.total.wrapping_add(1);
        self.push_recent(&event);
        event
    }

    /// m4aMPlayAllStop: keep the loaded BGM silent and stop active SE players.
    pub fn stop_all(&mut self) {
        self.pause_bgm();
        self.output(AudioCommand::StopAll);
        let ids:Vec<_>=self.players.iter().skip(1).filter_map(|p|p.current.map(|(id,_)|id)).collect();
        for id in ids {self.stop_se(id);}
        self.cry_free_at=self.frame;
        self.cry_primary_end=self.frame;
    }

    /// Reset the game's sound globals while retaining the platform's open
    /// output device. A cartridge reset stops all players; recreating only
    /// the game state must also keep browser audio connected to the new bus.
    pub(crate) fn take_after_soft_reset(&mut self) -> Self {
        self.stop_all();
        let mut fresh = Self::new();
        fresh.external_audio = self.external_audio;
        fresh.audio_commands = std::mem::take(&mut self.audio_commands);
        #[cfg(feature = "audio")]
        {
            fresh.audio = self.audio.take();
            if let Some(audio) = &fresh.audio {
                audio.set_stereo(fresh.sound_stereo);
            }
        }
        fresh
    }

    /// m4aMPlayStop on one selected player. HELP invokes this only for SE1/2;
    /// it leaves BGM, SE3/fanfare and the separate cry players alone.
    pub fn stop_player(&mut self, player: u8) {
        let Some(slot) = self.players.get_mut(usize::from(player)) else { return; };
        if player == 0 {
            self.music_paused = true;
        } else {
            slot.current = None;
            slot.free_at = self.frame;
            slot.source = None;
        }
        self.output(AudioCommand::StopPlayer(player));
    }

    /// Direct track volume control, not an extra multiplier and not a cry task.
    pub fn set_bgm_volume(&mut self, volume: u16) {
        self.bgm_control_volume = Some(volume);
        self.output(AudioCommand::BgmVolume(volume));
    }
    pub fn bgm_volume(&self) -> u16 { self.bgm_control_volume.unwrap_or(256) }
    pub fn help_volume_reduction_disabled(&self) -> bool { self.help_volume_reduction_disabled }
    pub fn set_bgm_volume_suppress_help_system_reduction(&mut self, volume: u16) {
        self.help_volume_reduction_disabled = true;
        self.set_bgm_volume(volume);
    }
    pub fn bgm_volume_max_enable_help_system_reduction(&mut self) {
        self.help_volume_reduction_disabled = false;
        self.set_bgm_volume(256);
    }
    pub fn suspend_tasks(&mut self, suspended: bool) {
        if self.tasks_suspended != suspended {
            self.tasks_suspended = suspended;
            self.output(AudioCommand::SuspendTasks(suspended));
        }
    }
    pub fn tasks_suspended(&self) -> bool { self.tasks_suspended }

    /// The song the last BGM request named (`None` before any request).
    pub fn current_bgm(&self) -> Option<u16> {
        self.current_bgm
    }

    /// `PlayBGM(id)`: `MUS_NONE` becomes `mus_dummy` (id 0) and
    /// `gDisableMusic` silences the request entirely (src/sound.c:568-575).
    pub fn bgm(&mut self, id: u16) -> Option<SfxEvent> {
        if self.music_disabled {
            return None;
        }
        Some(self.bgm_request(id))
    }

    /// The request itself, regardless of `gDisableMusic` (`PlayBGM`'s own
    /// body: `if (songNum == MUS_NONE) songNum = 0; m4aSongNumStart(songNum)`,
    /// src/sound.c:568-575).
    pub fn bgm_request(&mut self, id: u16) -> SfxEvent {
        let id = if id == sfx::MUS_NONE { sfx::MUS_DUMMY } else { id };
        self.current_bgm = Some(id);
        self.map_music.current=id;self.map_music.next=0;self.map_music.state=2;
        self.start_bgm(id)
    }

    /// Hardware PlayBGM, without changing MapMusicMain's control storage.
    fn start_bgm(&mut self,id:u16)->SfxEvent {
        let id=if self.music_disabled || id==sfx::MUS_NONE {sfx::MUS_DUMMY}else{id};
        self.bgm_tracks_active = id != sfx::MUS_DUMMY;
        self.bgm_fade = BgmFade::default();
        if self.bgm_tracks_active {
            self.bgm_raster.start_song(id);
        } else {
            self.bgm_raster.reset();
        }
        // A new song replaces the stopped one (`MPlayStart` on the same
        // player), so the pause no longer applies.
        self.music_paused = false;
        self.request(SfxRequest::bgm(id))
    }

    /// `PlayFanfare(id)` (src/sound.c:228-240): starts the fanfare song and
    /// holds its player for the fanfare's own duration (`sFanfares`), then
    /// the BGM resumes.
    pub fn fanfare(&mut self, id: u16) -> SfxEvent {
        self.request(SfxRequest::fanfare(id))
    }

    /// `PlayFanfareByFanfareNum(num)`: the `FANFARE_*` table's own song.
    pub fn fanfare_num(&mut self, num: u8) -> Option<SfxEvent> {
        sfx::fanfare(num).map(|f| self.fanfare(f.song_id))
    }

    pub(crate) fn play_polled_fanfare(&mut self, num: u8) {
        if let Some(f) = sfx::fanfare(num) {
            self.pause_bgm();
            self.fanfare(f.song_id);
            self.fanfare_task_counter = None;
            self.output(AudioCommand::PolledFanfare);
            self.polled_fanfare_counter = Some(f.frames);
        }
    }
    pub fn polled_fanfare_counter(&self) -> Option<u16> {
        self.polled_fanfare_counter
    }
    /// PlayFanfareByFanfareNum's Quest Log playback branch sets only its
    /// polled counter. It does not stop BGM or start the fanfare song.
    pub(crate) fn play_polled_fanfare_context(&mut self, num: u8, playback: bool) {
        if playback { self.polled_fanfare_counter = Some(255); }
        else { self.play_polled_fanfare(num); }
    }
    /// WaitFanfare(FALSE), not IsFanfareTaskInactive. Zero is observed on
    /// the call AFTER the final decrement; a held key cannot advance a page.
    pub(crate) fn wait_polled_fanfare(&mut self) -> bool {
        if let Some(n) = self.polled_fanfare_counter.as_mut().filter(|n| **n != 0) {
            *n -= 1; false
        } else {
            self.polled_fanfare_counter = None;
            self.resume_bgm();
            true
        }
    }

    /// `m4aMPlayStop(&gMPlayInfo_BGM)` — what `EXT_CTRL_CODE_PAUSE_MUSIC`
    /// does (src/text.c:751-753): the BGM player stops where it is, keeping
    /// the song so a later `m4aMPlayContinue` can carry on from there.
    /// Returns the event it logged (`None` = nothing was playing to stop).
    pub fn pause_bgm(&mut self) -> Option<SfxEvent> {
        if self.music_paused {
            return None; // `m4aMPlayStop` on a stopped player does nothing
        }
        let (id, _) = self.players[0].current?;
        self.music_paused = true;
        self.output(AudioCommand::Pause);
        Some(self.log_bgm_control(SfxSource::BgmPause, id))
    }

    /// `m4aMPlayContinue(&gMPlayInfo_BGM)` — `EXT_CTRL_CODE_RESUME_MUSIC`
    /// (:754-756). `None` = the music was not paused.
    pub fn resume_bgm(&mut self) -> Option<SfxEvent> {
        if !self.music_paused {
            return None;
        }
        self.music_paused = false;
        self.output(AudioCommand::Resume);
        let id = self.players[0].current.map(|(id, _)| id).unwrap_or(sfx::MUS_NONE);
        Some(self.log_bgm_control(SfxSource::BgmResume, id))
    }

    /// Whether the BGM is stopped where it stands (`{PAUSE_MUSIC}`).
    pub fn music_paused(&self) -> bool {
        self.music_paused
    }

    /// The log entry a pause/resume leaves, without touching the players: the
    /// song keeps its slot either way (`m4aMPlayStop` stops the player, it
    /// does not clear what it was playing).
    fn log_bgm_control(&mut self, source: SfxSource, id: u16) -> SfxEvent {
        if !self.external_audio {
            if let Some(b) = external_preview_audio() {
                (b.pause)(source == SfxSource::BgmPause);
            }
        }
        let event = SfxEvent {
            frame: self.frame,
            id,
            name: self.preview_music.get_by_id(id).map(|m|std::borrow::Cow::Owned(m.name.clone())).unwrap_or_else(||sfx::name_of(id).into()),
            pan: 0,
            volume: self.preview_music.get_by_id(id).map(|m|m.volume).or_else(||sfx::lookup(id).map(|s|s.volume)).unwrap_or(0),
            source,
            started: source == SfxSource::BgmResume,
            cry_mode: None,
        };
        self.total = self.total.wrapping_add(1);
        self.push_recent(&event);
        event
    }

    /// `gDisableMusic` (src/sound.c:66): while set, `PlayBGM` asks for
    /// `mus_dummy` instead of the song.
    pub fn set_music_disabled(&mut self, disabled: bool) {
        self.music_disabled = disabled;
    }

    pub fn music_disabled(&self) -> bool {
        self.music_disabled
    }

    /// Open the default output device and play the rendered SEs from now on
    /// (M512, `audio` feature only). Never fails: a machine without a device
    /// gets a silent backend whose [`Self::audio_status`] says why.
    ///
    /// Only the windowed run calls this — tests, the regression harness and
    /// the `--screenshot`/`--script` paths never open a device.
    #[cfg(feature = "audio")]
    pub fn enable_audio(&mut self) -> String {
        let out = crate::audio::AudioOut::open();
        out.set_stereo(self.sound_stereo);
        let status = out.status().to_string();
        self.audio = Some(out);
        status
    }

    /// What the backend is doing, or `None` when audio was never enabled
    /// (the default build always answers `None`).
    #[cfg(feature = "audio")]
    pub fn audio_status(&self) -> Option<&str> {
        self.audio.as_ref().map(|a| a.status())
    }

    /// `FadeOutBGM(speed)` / `FadeInBGM(speed)` (src/sound.c:301-309 →
    /// `m4aMPlayFadeOut`/`m4aMPlayFadeIn`, src/m4a.c:202-230): the music's
    /// volume moves a quarter step every `speed` game frames, so a speed-4
    /// fade is 16 frames long. Only the BGM player fades.
    ///
    /// Not a sound request, so nothing goes into the event log — the debug
    /// server's `sfx` list stays a list of `PlaySE`/`PlayBGM`/`PlayFanfare`
    /// calls (M511's schema). The call site is the same in both builds (the
    /// default one just has no backend to forward to).
    pub fn fade_music(&mut self, speed: u8, up: bool) {
        if !self.external_audio {
            if let Some(b) = external_preview_audio() {
                (b.fade)(speed, up);
            }
        }
        // Only an owned map-stop task consumes tracks here. Existing raw
        // fades include temporary fades which retain the loaded song.
        if !self.map_music.ready() {
            self.bgm_fade = if up { BgmFade::default() } else { BgmFade::new(speed) };
        }
        self.output(AudioCommand::Fade { speed, up });
    }

    /// Native MapMusicMain state1 defers hardware playback to the next poll.
    pub fn play_new_map_music(&mut self,song:u16) {
        self.map_music.play_new(song);self.current_bgm=Some(song);
    }
    pub fn stop_map_music(&mut self) {
        self.map_music.stop();self.current_bgm=Some(0);
    }
    pub fn reset_map_music(&mut self) {
        self.map_music.reset();self.current_bgm=Some(0);
    }
    pub fn fade_out_map_music(&mut self, speed:u8) {
        let start=self.map_music.fade_out();
        if start {self.fade_music(speed,false);self.bgm_fade=BgmFade::new(speed);}
        self.current_bgm=Some(0);
    }
    pub fn fade_out_and_play_new_map_music(&mut self,song:u16,speed:u8) {
        let start=self.map_music.fade_to(song,None);
        if start {self.fade_music(speed,false);self.bgm_fade=BgmFade::new(speed);}
        self.current_bgm=Some(0);
    }
    pub fn fade_out_and_fade_in_new_map_music(&mut self,song:u16,out:u8,input:u8) {
        let start=self.map_music.fade_to(song,Some(input));
        if start {self.fade_music(out,false);self.bgm_fade=BgmFade::new(out);}
        self.current_bgm=Some(0);
    }
    /// IsNotWaitingForBGMStop: active ordinary music is ready too.
    pub fn map_music_stopped(&self)->bool {self.map_music.ready()}

    /// Whether a rendered BGM loop is playing (the backend's own view).
    #[cfg(feature = "audio")]
    pub fn music_playing(&self) -> bool {
        self.audio.as_ref().is_some_and(|a| a.music_playing())
    }

    /// The single funnel: apply `MPlayStart`'s gate, then log the event.
    ///
    /// A cry (M529) is its own kind of request: it runs on m4a's *cry*
    /// players, not on `gMPlayTable` (`gPokemonCryMusicPlayers`, at most
    /// `MAX_POKEMON_CRIES` = 2 at a time, `SetPokemonCryTone`, src/m4a.c:
    /// 1660-1700), so it never goes through the priority gate and never cuts
    /// the BGM or an SE.
    pub fn request(&mut self, req: SfxRequest) -> SfxEvent {
        if req.source == SfxSource::SePanpot {
            let pan = req.pan.unwrap_or(0);
            self.output(AudioCommand::Request(req));
            if !self.external_audio {
                if let Some(b) = external_preview_audio() {
                    (b.set_se_pan)(pan);
                }
            }
            let event = SfxEvent { frame: self.frame, id: 0, name: "SE12_PAN".into(), pan,
                volume: 0, source: req.source, started: false, cry_mode: None };
            self.total = self.total.wrapping_add(1);
            self.push_recent(&event);
            return event;
        }
        if req.source == SfxSource::StopSePlayers {
            let playing=self.native_se_playing();
            self.stop_player(1);self.stop_player(2);
            let event=SfxEvent {frame:self.frame,id:req.id,name:"STOP_SE_PLAYERS".into(),pan:0,volume:0,
                source:req.source,started:playing,cry_mode:None};
            self.total=self.total.wrapping_add(1);
            self.push_recent(&event);
            return event;
        }
        if matches!(req.source,SfxSource::CryStopClear|SfxSource::CryPollStopClear) {
            let playing=self.frame<self.cry_primary_end;
            if req.source==SfxSource::CryStopClear || playing {
                self.cry_primary_end=self.frame;self.cry_free_at=self.frame;
                self.output(AudioCommand::StopCryAndClearSongs);
            } else {self.output(AudioCommand::ClearCrySongs);}
            let event=SfxEvent {frame:self.frame,id:NO_CRY,name:"CRY_STOP_CLEAR".into(),pan:0,volume:0,source:req.source,started:playing,cry_mode:None};
            self.total=self.total.wrapping_add(1);
            self.push_recent(&event);
            return event;
        }
        if matches!(req.source, SfxSource::Cry | SfxSource::ScriptCry | SfxSource::CryNoDuckingRs | SfxSource::CryReleaseDouble) {
            return self.log_cry(req);
        }
        // A stop is not a start: `m4aSongNumStop` frees the player instead of
        // taking it (the game queues both through the same drain).
        if req.source == SfxSource::LoopSeStop {
            return self.stop_se(req.id);
        }
        let catalog=self.preview_sounds.clone();
        let preview=catalog.get_by_id(req.id);
        let music_catalog=self.preview_music.clone();
        let music=music_catalog.get_by_id(req.id);
        let song = sfx::lookup(req.id);
        let player = music.map(|_|0).or_else(||song.map(|s|s.player as usize)).unwrap_or(1).min(NUM_PLAYERS - 1);
        let priority = music.map(|_|5).or_else(||preview.map(|_|5)).or_else(||song.map(|s|s.priority)).unwrap_or(0);
        let volume = music.map(|m|m.volume).or_else(||preview.map(|_|127)).or_else(||song.map(|s|s.volume)).unwrap_or(0);
        // A fanfare holds its player for `sFanfares`' own frame count
        // (src/sound.c:49-64); everything else for its sequence's length.
        let hold = if req.source == SfxSource::PlayFanfare {
            sfx::bound_audio_frames(req.id)
                .or_else(|| sfx::fanfares().iter().find(|f| f.song_id == req.id).map(|f| f.frames as u32))
                .or_else(|| if music.is_none() && preview.is_none() { sfx::fanfare(0).map(|f| f.frames as u32) } else { None })
                .unwrap_or_else(|| music.map(|m|(u64::from(m.frames)*60).div_ceil(u64::from(m.rate)) as u32)
                    .or_else(||preview.map(|sound|sound.ticks)).or_else(||song.map(|song|song.frames)).unwrap_or(0))
        } else {
            music.map(|m|(u64::from(m.frames)*60).div_ceil(u64::from(m.rate)) as u32).or_else(||preview.map(|s|s.ticks)).or_else(||song.map(|s|s.frames)).unwrap_or(0)
        };
        if req.source==SfxSource::PlayFanfare {
            // PlayFanfare stops BGM where it stands and creates Task_Fanfare
            // before this frame's RunTasks.
            if self.players[0].current.is_some() {
                self.music_paused = true;
            }
            self.fanfare_task_counter=Some(hold as u16);
        }
        let pan = req.pan.unwrap_or(0);
        let started = self.gate(player, priority);
        if started {
            #[cfg(feature = "web-audio")]
            if !self.external_audio {
                if let Some(b) = external_preview_audio() {
                    if let Some(track) = music {
                        let retain = self.preview_music_buffers.insert(track.cache_key.clone());
                        (b.preview_music)(track, retain);
                    } else if let Some(sound) = preview {
                        let retain = self.preview_sound_buffers.insert(sound.cache_key.clone());
                        (b.preview_sound)(sound, volume, pan, retain);
                    } else {
                        (b.play)(req.id, req.source, volume, pan);
                    }
                }
            }
            let slot = &mut self.players[player];
            slot.current = Some((req.id, priority));
            slot.free_at = self.frame.saturating_add(hold);
            slot.source = Some(req.source);
            // The output backend (M512/M528) hears exactly what the gate let
            // through, with the song's own `VOL` scale and the request's pan.
            // Ids without a rendered WAV stay silent; `PlayBGM` requests
            // whose id has a rendered loop (M528) start it on the BGM player,
            // replacing whatever was playing (`MPlayStart`).
            if let Some(track) = music {
                self.output(AudioCommand::PreviewMusic { samples: track.samples.clone(), rate: track.rate, channels: track.channels, volume: track.volume, loop_start: track.loop_start, id: track.id });
            } else if let Some(sound) = preview {
                self.output(AudioCommand::PreviewSound { samples: sound.samples.clone(), rate: sound.rate, volume, pan, id: sound.id });
            } else {
                self.output(AudioCommand::Request(req));
            }
        }
        let event = SfxEvent {
            frame: self.frame,
            id: req.id,
            name: music.map(|m|std::borrow::Cow::Owned(m.name.clone())).or_else(||preview.map(|s|std::borrow::Cow::Owned(s.name.clone()))).unwrap_or_else(||sfx::name_of(req.id).into()),
            pan,
            volume,
            source: req.source,
            started,
            cry_mode: None,
        };
        self.total = self.total.wrapping_add(1);
        self.push_recent(&event);
        event
    }

    /// A cry's own path through the funnel: the species' id, the mode's
    /// parameters, and (with the backend) the sample.
    fn log_cry(&mut self, req: SfxRequest) -> SfxEvent {
        self.log_cry_options(req,true,None)
    }

    fn log_cry_options(&mut self,req:SfxRequest,duck:bool,volume:Option<u8>)->SfxEvent{
        let mode = req.cry_mode.unwrap_or(firered_data::cries::CryMode::Normal);
        let params = req.cry_params();
        let pan = req.pan.unwrap_or(0);
        let catalog = self.preview_cries.clone();
        let clip = catalog.clip_by_id(req.id);
        #[cfg(feature = "web-audio")]
        if !self.external_audio {
            if let (Some(b), Some(clip)) = (external_preview_audio(), clip) {
                let retain = clip.cache_key.is_some_and(|key| self.preview_buffers.insert(key.to_string()));
                (b.cry_view_with_params)(clip, params, pan, req.cry_ducks_bgm(), retain);
            }
        }
        if let Some(clip) = clip.filter(|clip| clip.cache_key.is_some()) {
            if let Some(wav) = firered_data::sfx::parse_wav(clip.wav) {
                let samples = wav.pcm.chunks_exact(2).map(|bytes| i16::from_le_bytes([bytes[0], bytes[1]])).collect();
                self.output(AudioCommand::PreviewCry { samples, rate: clip.rate, params, pan, duck: req.cry_ducks_bgm() });
            }
        } else {
            self.output(AudioCommand::Request(req));
        }
        let event = SfxEvent {
            frame: self.frame,
            id: req.id,
            name: self.preview_cries.get_by_id(req.id).map(|c|std::borrow::Cow::Owned(c.view().species.to_string())).unwrap_or_else(||firered_data::cries::species_of_id(req.id).unwrap_or("UNKNOWN_SPECIES").into()),
            pan,
            volume: params.volume,
            source: if req.source == SfxSource::CryNoDuckingRs { req.source } else { SfxSource::Cry },
            // A cry always starts: its own player set is separate from the
            // song players the gate guards (MAX_POKEMON_CRIES = 2, handled by
            // the backend).
            started: true,
            cry_mode: Some(mode.name()),
        };
        // Retain the legacy bare-sample endpoint for calibrated scene gates.
        // Script IsCryFinished now polls the separate ducking task below,
        // whose endpoint is the linked primary, independently of release tails.
        let cry_frames = self.preview_cries.clip_by_id(req.id)
            .map(|c| c.duration_gba_frames())
            .unwrap_or(DEFAULT_CRY_FRAMES);
        self.cry_free_at = self.frame.saturating_add(cry_frames);
        let primary_frames = self.preview_cries.clip_by_id(req.id)
            .map_or(0, |cry| params.primary_link_view_frames(cry));
        self.cry_primary_end = self.frame.saturating_add(primary_frames);
        if req.cry_ducks_bgm() {
            // Script play precedes this frame's RunTasks, which already
            // decrements the native initial counter of two once.
            self.cry_task_counter = Some(if req.source == SfxSource::ScriptCry && !self.tasks_suspended { 1 } else { 2 });
            self.cry_task_stopped_at = None;
            self.bgm_control_volume = Some(85);
        }
        self.total = self.total.wrapping_add(1);
        self.push_recent(&event);
        event
    }

    /// Primary linked cry status, independent of chorus/release tails. Native
    /// IsCryPlayingOrClearCrySongs does NOT stop a cry that is still playing.
    pub(crate) fn native_cry_playing_or_clear_songs(&mut self) -> bool {
        let playing = self.native_cry_primary_active();
        if !playing { self.output(AudioCommand::ClearCrySongs); }
        playing
    }
    pub(crate) fn native_cry_primary_active(&self) -> bool { self.frame < self.cry_primary_end }
    pub(crate) fn native_cry_release_double(&mut self, species: &str,
        mode: firered_data::cries::CryMode, pan: i8) -> SfxEvent {
        let id = self.resolved_cry_id(species);
        self.request(SfxRequest { id, pan: Some(pan), source: SfxSource::CryReleaseDouble,
            cry_mode: Some(mode) })
    }
    /// IsBGMPlaying reads the logical m4a BGM tracks/pause owner on every
    /// platform, including builds with no native CPAL output device.
    pub(crate) fn native_bgm_playing(&self) -> bool {
        self.bgm_tracks_active && !self.music_paused
    }

    /// `PlayCry_Normal` / `PlayCry_ByMode` (src/sound.c:319-338): the call
    /// sites pass a species *name*, the bus wants `SpeciesToCryId`.
    pub fn set_preview_cries(&mut self,cries:std::sync::Arc<firered_data::studio_audio::PreviewCries>){
        if std::sync::Arc::ptr_eq(&self.preview_cries,&cries){return;}
        #[cfg(feature = "web-audio")]
        if let Some(b) = external_preview_audio() {
            for key in self.preview_buffers.drain() { (b.release_buffer)(&key); }
        } else {
            self.preview_buffers.clear();
        }
        self.preview_cries=cries;
    }
    #[inline]
    pub fn set_preview_cries_ref(&mut self,cries:&std::sync::Arc<firered_data::studio_audio::PreviewCries>){
        if std::sync::Arc::ptr_eq(&self.preview_cries,cries){return;}
        self.set_preview_cries(cries.clone());
    }
    pub fn set_cry_sources(&mut self,sources:std::sync::Arc<std::collections::BTreeMap<String,String>>){
        if std::sync::Arc::ptr_eq(&self.cry_sources,&sources){return;}
        self.cry_sources=sources;
    }
    #[inline]
    pub fn set_cry_sources_ref(&mut self,sources:&std::sync::Arc<std::collections::BTreeMap<String,String>>){
        if std::sync::Arc::ptr_eq(&self.cry_sources,sources){return;}
        self.cry_sources=sources.clone();
    }

    fn resolved_cry_id(&self, species: &str) -> u16 {
        let source=self.cry_sources.get(species).map(String::as_str).unwrap_or(species);
        self.preview_cries.clip(source).map_or(NO_CRY, |clip| clip.cry_id)
    }

    pub fn cry(&mut self, species: &str, mode: firered_data::cries::CryMode, pan: i8) -> SfxEvent {
        let id=self.resolved_cry_id(species);
        self.request(SfxRequest::cry(id, mode, pan))
    }
    /// Original credits.c's PlayCry_NormalNoDucking call, normal priority and
    /// CRY_VOLUME_RS125. It does not create/reset or cancel an existing duck task.
    pub fn cry_no_duck(&mut self, species: &str, pan: i8) -> SfxEvent {
        self.cry_no_ducking_rs(species, pan)
    }
    pub fn cry_no_ducking_rs(&mut self, species: &str, pan: i8) -> SfxEvent {
        let id = self.resolved_cry_id(species);
        self.request(SfxRequest::cry_no_ducking_rs(id, pan))
    }
    pub fn script_cry(&mut self, species: &str, mode: firered_data::cries::CryMode) -> SfxEvent {
        let id = self.resolved_cry_id(species);
        self.request(SfxRequest::script_cry(id, mode))
    }


    /// `MPlayStart`'s gate (src/m4a.c:611-666): a request starts when the
    /// player is free, or when the player does not gate at all (`unk_B` 0 —
    /// BGM and SE3), or when its priority is at least the playing one's.
    fn gate(&self, player: usize, priority: u8) -> bool {
        let Some(slot) = self.players.get(player) else { return true };
        let busy = slot.current.is_some() && slot.free_at > self.frame;
        if !busy {
            return true;
        }
        if !sfx::players().get(player).map(|p| p.gate).unwrap_or(false) {
            return true;
        }
        slot.current.map(|(_, playing)| priority >= playing).unwrap_or(true)
    }

    /// What a `gMPlayTable` player is playing right now: `(id, frame it
    /// frees up)`. `None` once the song's own length has run out.
    pub fn player_state(&self, player: usize) -> Option<(u16, u32)> {
        let slot = self.players.get(player)?;
        let (id, _) = slot.current?;
        (slot.free_at > self.frame).then_some((id, slot.free_at))
    }

    /// The events still in the window, oldest first.
    pub fn recent(&self) -> &VecDeque<SfxEvent> {
        &self.recent
    }

    /// The most recent event, if the window is not empty.
    pub fn last(&self) -> Option<SfxEvent> {
        self.recent.back().cloned()
    }

    /// Every still-remembered event that fired on `frame` (oldest first).
    pub fn fired_on(&self, frame: u32) -> Vec<SfxEvent> {
        self.recent.iter().cloned().filter(|e| e.frame == frame).collect()
    }

    /// The names fired on `frame` — the test-facing form of [`Self::fired_on`]
    /// (dropped requests included; use [`Self::started_on`] to skip them).
    pub fn names_on(&self, frame: u32) -> Vec<&str> {
        self.recent.iter().filter(|e|e.frame==frame).map(|e|e.name.as_ref()).collect()
    }

    /// The names that actually started on `frame`.
    pub fn started_on(&self, frame:u32)->Vec<&str>{
        self.recent.iter().filter(|e|e.frame==frame&&e.started).map(|e|e.name.as_ref()).collect()
    }

    /// The most recent event from `source`, if the window still holds one.
    pub fn last_from(&self, source: SfxSource) -> Option<SfxEvent> {
        self.recent.iter().rev().cloned().find(|e| e.source == source)
    }

    /// Forget the window (the counter, `total` and the players survive).
    pub fn clear(&mut self) {
        self.recent.clear();
    }

    /// The debug server's `sfx` value: the recent events, newest last
    /// (`[{frame, id, name, …}, …]`). `sfx_total` next to it counts them all.
    pub fn json(&self) -> serde_json::Value {
        serde_json::Value::Array(self.recent.iter().map(|e| e.json()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_music_keeps_player_identity_pause_and_isolation(){
        use std::sync::Arc;
        let catalog=Arc::new(firered_data::studio_audio::PreviewMusicCatalog::from_json(&serde_json::json!({"AUDIO_BUS_THEME":{"name":"Theme","kind":"bgm","rate":8000,"channels":2,"volume":63,"loop_start":4000,"loop_end":8000,"samples":vec![100;16000]}}).to_string()).unwrap());
        let weak=Arc::downgrade(&catalog);let mut bus=SfxBus::new();bus.set_preview_music(catalog);let id=bus.music_id("AUDIO_BUS_THEME").unwrap();let event=bus.bgm(id).unwrap();assert!(event.started);assert_eq!(event.name,"AUDIO_BUS_THEME");assert_eq!(event.volume,63);assert_eq!(bus.current_bgm(),Some(id));assert_eq!(bus.player_state(0).unwrap().0,id);assert!(bus.se_busy_until().is_none());
        let pause=bus.pause_bgm().unwrap();assert_eq!(pause.name,event.name);assert_eq!(pause.volume,63);assert!(bus.music_paused());assert_eq!(bus.resume_bgm().unwrap().name,event.name);assert!(!bus.music_paused());
        assert!(SfxBus::new().music_id("AUDIO_BUS_THEME").is_none());assert!(firered_data::sfx::lookup(id).is_none());bus.set_preview_music(Default::default());assert!(weak.upgrade().is_none());
    }
    #[test]
    fn owned_sound_uses_se_player_duration_and_instance_directory(){
        use std::sync::Arc;
        let make=|frames|Arc::new(firered_data::studio_audio::PreviewSounds::from_json(&serde_json::json!({"AUDIO_BUS_EFFECT":{"name":"Effect","kind":"sfx","rate":8000,"samples":vec![100;frames]}}).to_string()).unwrap());
        let sounds=make(4000);let weak=Arc::downgrade(&sounds);let mut bus=SfxBus::new();bus.set_preview_sounds(sounds);let id=bus.sound_id("AUDIO_BUS_EFFECT").unwrap();
        bus.frame_tick();let e=bus.play(id);assert!(e.started);assert_eq!(e.name,"AUDIO_BUS_EFFECT");assert_eq!(e.volume,127);assert_eq!(bus.se_busy_until(),Some(31));assert_eq!(bus.cry_busy_until(),None);
        let mut other=SfxBus::new();other.set_preview_sounds(make(8000));other.play(other.sound_id("AUDIO_BUS_EFFECT").unwrap());assert_eq!(other.se_busy_until(),Some(60));assert_eq!(bus.se_busy_until(),Some(31));
        for _ in 0..30{bus.frame_tick();}assert_eq!(bus.se_busy_until(),None);
        bus.set_preview_sounds(Default::default());assert!(weak.upgrade().is_none());assert!(bus.sound_id("AUDIO_BUS_EFFECT").is_none());assert_eq!(e.name,"AUDIO_BUS_EFFECT");assert!(firered_data::sfx::lookup(id).is_none());
    }
    #[test]
    fn owned_pcm_cry_events_keep_names_timing_and_release_catalogs(){
        use std::sync::Arc;use firered_data::cries::CryMode;
        let make=|frames|Arc::new(firered_data::studio_audio::PreviewCries::from_json(&serde_json::json!({"AUDIO_BUS_DRAFT":{"name":"Draft","kind":"cry","rate":8000,"samples":vec![100;frames]}}).to_string()).unwrap());
        let catalog=make(4000);let id=catalog.clip("AUDIO_BUS_DRAFT").unwrap().cry_id;let weak=Arc::downgrade(&catalog);
        let mut a=SfxBus::new();a.set_preview_cries(catalog);a.set_cry_sources(Arc::new(std::collections::BTreeMap::from([("CHARMANDER".into(),"AUDIO_BUS_DRAFT".into())])));
        a.frame_tick();let event=a.cry("CHARMANDER",CryMode::Weak,-25);
        assert_eq!(event.id,id);assert_eq!(event.name,"AUDIO_BUS_DRAFT");assert_eq!(event.pan,-25);assert_eq!(event.cry_mode,Some("weak"));assert_eq!(a.cry_busy_until(),Some(31));
        let mut b=SfxBus::new();b.set_preview_cries(make(8000));let other=b.cry("AUDIO_BUS_DRAFT",CryMode::Faint,25);
        assert_eq!(event.id,other.id);assert_eq!(b.cry_busy_until(),Some(60));assert_eq!(a.cry_busy_until(),Some(31));
        a.set_preview_cries(Default::default());assert!(weak.upgrade().is_none());
        assert_eq!(a.last().unwrap().name,"AUDIO_BUS_DRAFT");assert_eq!(event.json()["name"],"AUDIO_BUS_DRAFT");
        assert!(firered_data::cries::cry_of_id(id).is_none());
    }
    #[test]
    fn owned_cry_sources_keep_modes_pan_and_independent_lifetimes() {
        use std::sync::Arc;
        use firered_data::cries::CryMode;
        let sources=Arc::new(std::collections::BTreeMap::from([("STUDIO_CRY_ALIAS".into(),"WEEZING".into())]));
        let weak=Arc::downgrade(&sources);
        let mut draft=SfxBus::new();draft.set_cry_sources(sources);
        for mode in [CryMode::Normal,CryMode::Weak,CryMode::Faint]{
            let mut native=SfxBus::new();let a=draft.cry("STUDIO_CRY_ALIAS",mode,-25);let b=native.cry("WEEZING",mode,-25);
            assert_eq!(a.id,b.id);assert_eq!(a.pan,b.pan);assert_eq!(a.cry_mode,b.cry_mode);assert_eq!(draft.cry_busy_until(),native.cry_busy_until());
        }
        let mut other=SfxBus::new();assert_eq!(other.cry("STUDIO_CRY_ALIAS",CryMode::Normal,0).id,NO_CRY);
        draft.set_cry_sources(Default::default());assert!(weak.upgrade().is_none());
        assert_eq!(draft.cry("STUDIO_CRY_ALIAS",CryMode::Normal,0).id,NO_CRY);
    }

    #[test]
    fn map_music_transitions_wait_for_tracks_and_fanfare_task_then_emit_new_song() {
        let mut bus=SfxBus::new();bus.enable_external_audio();bus.bgm(sfx::MUS_PALLET);
        bus.fanfare_num(0);bus.take_audio_commands();
        bus.fade_out_and_play_new_map_music(sfx::MUS_SURF,4);
        for _ in 0..80 {bus.frame_tick();assert!(!bus.map_music_stopped());}
        assert_eq!(bus.current_bgm(),Some(0));assert!(!bus.bgm_tracks_active);
        assert!(!bus.take_audio_commands().iter().any(|c|matches!(c,AudioCommand::Request(_))));
        bus.frame_tick();assert!(bus.map_music_stopped());assert_eq!(bus.current_bgm(),Some(sfx::MUS_SURF));
        let commands=bus.take_audio_commands();assert_eq!(commands.iter().filter(|c|matches!(c,AudioCommand::Request(_))).count(),1);
        bus.fade_out_and_fade_in_new_map_music(sfx::MUS_PALLET,2,4);
        for _ in 0..32 {bus.frame_tick();assert!(!bus.map_music_stopped());}
        bus.frame_tick();assert!(bus.map_music_stopped());assert_eq!(bus.current_bgm(),Some(sfx::MUS_PALLET));
        assert!(bus.take_audio_commands().iter().any(|c|matches!(c,AudioCommand::Fade {speed:4,up:true})));
        assert_eq!(bus.bgm_fade.volume,0);assert!(bus.bgm_tracks_active);
        for _ in 0..63 {bus.frame_tick();}
        assert_eq!(bus.bgm_fade.volume,64);assert!(bus.bgm_tracks_active);
    }

    #[test]
    fn map_music_state_one_defers_playback_and_replacement_keeps_existing_fade() {
        let mut bus=SfxBus::new();bus.enable_external_audio();bus.play_new_map_music(sfx::MUS_PALLET);
        assert!(bus.take_audio_commands().is_empty());assert_eq!(bus.current_bgm(),Some(sfx::MUS_PALLET));
        bus.frame_tick();assert_eq!(bus.map_music.state,2);assert_eq!(bus.take_audio_commands().len(),1);
        bus.fade_out_and_play_new_map_music(sfx::MUS_SURF,4);
        for _ in 0..32 {bus.frame_tick();}
        let fade=bus.bgm_fade;
        bus.fade_out_and_fade_in_new_map_music(sfx::MUS_PALLET,8,0);
        assert_eq!((bus.bgm_fade.interval,bus.bgm_fade.counter,bus.bgm_fade.volume),(fade.interval,fade.counter,fade.volume));
        for _ in 0..33 {bus.frame_tick();}
        assert_eq!(bus.map_music.state,2);assert_eq!(bus.current_bgm(),Some(sfx::MUS_PALLET));
        for _ in 0..100 {bus.frame_tick();}
        assert_eq!(bus.bgm_fade.volume,0);assert!(bus.bgm_tracks_active);
        bus.stop_map_music();assert_eq!(bus.map_music.state,1);bus.frame_tick();assert!(!bus.bgm_tracks_active);
    }

    #[test]
    fn map_music_stop_matches_original_cpu_fade_and_poll_records() {
        let mut bus = SfxBus::new();
        let mut key = None;
        let mut count = 0;
        for line in include_str!("../../../docs/regression-map-music-stop-rom/trace.csv").lines().skip(1) {
            let v: Vec<u16> = line.split(',').map(|x| x.parse().unwrap()).collect();
            if key != Some((v[0], v[1])) {
                bus = SfxBus::new();
                bus.bgm_tracks_active = v[0] != 0;
                bus.fade_out_map_music(v[1] as u8);
                key = Some((v[0], v[1]));
            } else { bus.frame_tick(); }
            assert_eq!(bus.frame, u32::from(v[2]), "{line}");
            assert_eq!(u16::from(bus.map_music.state), v[3], "{line}");
            assert_eq!(bus.map_music_stopped(), v[4] != 0, "{line}");
            assert_eq!([u16::from(bus.bgm_fade.interval), u16::from(bus.bgm_fade.counter),
                u16::from(bus.bgm_fade.volume)], v[5..8], "{line}");
            assert_eq!(bus.bgm_tracks_active, v[8] != 0, "{line}");
            count += 1;
        }
        assert_eq!(count, 510);
    }

    #[test]
    fn map_music_stop_keeps_existing_fade_and_does_not_wait_for_a_playing_loop() {
        let mut bus = SfxBus::new();
        bus.enable_external_audio();
        bus.bgm(sfx::MUS_EVOLUTION);
        assert!(bus.map_music_stopped(), "playing music without a transition is ready");
        bus.take_audio_commands();
        bus.fade_out_map_music(4);
        for _ in 0..32 { bus.frame_tick(); }
        assert!(!bus.map_music_stopped());
        bus.fade_out_map_music(8);
        let commands = bus.take_audio_commands();
        assert_eq!(commands.iter().filter(|c| matches!(c, AudioCommand::Fade {..})).count(), 1);
        for _ in 0..32 { bus.frame_tick(); }
        assert!(!bus.map_music_stopped(), "MapMusicMain has not observed the final SoundMain yet");
        bus.frame_tick();
        assert!(bus.map_music_stopped());
        let mut zero = SfxBus::new();
        zero.bgm(sfx::MUS_EVOLUTION); zero.fade_out_map_music(0);
        for _ in 0..256 { zero.frame_tick(); }
        assert!(!zero.map_music_stopped(), "native fadeOI=0 does not fade an active song");
    }

    #[test]
    fn interrupted_callback_keeps_tasks_and_map_music_waiting_while_sound_main_fades() {
        let mut bus = SfxBus::new();
        bus.bgm(sfx::MUS_EVOLUTION);
        bus.fade_out_map_music(1);
        bus.cry_task_counter = Some(2);
        bus.fanfare_task_counter = Some(10);
        let map_state = bus.map_music.state;
        for _ in 0..16 {
            bus.begin_suspended_frame();
            bus.finish_interrupted_callback_frame();
            assert_eq!(bus.map_music.state, map_state);
            assert_eq!(bus.cry_task_counter, Some(2));
            assert_eq!(bus.fanfare_task_counter, Some(10));
            assert!(!bus.map_music_stopped());
        }
        assert_eq!(bus.frame(), 16);
        assert!(!bus.bgm_tracks_active, "SoundMain completes the hardware fade");
        bus.finish_frame();
        assert!(bus.map_music_stopped(), "MapMusicMain polls only after CB2 returns");
        assert_eq!(bus.fanfare_task_counter, Some(9));
    }

    #[test]
    fn map_music_stop_does_not_consume_loaded_tracks_of_unowned_raw_fades() {
        let mut bus = SfxBus::new();
        bus.bgm(sfx::MUS_EVOLUTION);
        let loaded = bus.players[0].current;
        bus.fade_music(4, false);
        for _ in 0..100 {bus.frame_tick();}
        assert_eq!(bus.players[0].current, loaded);
        assert!(bus.map_music_stopped());
    }

    #[test]
    fn play_stamps_the_current_frame_and_names_the_id() {
        let mut bus = SfxBus::new();
        assert_eq!(bus.frame(), 0, "no frames played yet");
        bus.play(sfx::SE_SELECT);
        assert_eq!(bus.last().unwrap().frame, 0, "before the first update");

        bus.frame_tick();
        bus.frame_tick();
        bus.play(sfx::SE_BAG_CURSOR);
        assert_eq!(bus.frame(), 2);
        let e = bus.last().unwrap();
        assert_eq!((e.frame, e.id, e.name.as_ref()), (2, 245, "SE_BAG_CURSOR"));
        assert!(e.started, "SE2 is free");
        assert_eq!(e.source, SfxSource::PlaySe);
        assert_eq!(e.pan, 0);
        assert_eq!(e.volume, 127, "se_bag_cursor has no -V (default 127)");
        assert_eq!(bus.names_on(2), vec!["SE_BAG_CURSOR"]);
        assert!(bus.names_on(1).is_empty(), "nothing fired on frame 1");
        assert_eq!(bus.total(), 2);
    }

    #[test]
    fn ids_the_table_does_not_carry_are_still_recorded() {
        let mut bus = SfxBus::new();
        let e = bus.play(60000);
        assert_eq!(e.id, 60000);
        assert_eq!(e.name, "UNKNOWN_SONG");
        assert!(e.started, "an unknown id has no gate to fail");
        assert_eq!(bus.total(), 1);
    }

    /// `{PAUSE_MUSIC}` / `{RESUME_MUSIC}` are `m4aMPlayStop` /
    /// `m4aMPlayContinue` on the BGM player (src/text.c:751-756): the song
    /// stops where it is and carries on from there — so the player keeps its
    /// slot, the log names the song both ways, and a new `PlayBGM` clears the
    /// pause.
    #[test]
    fn evolution_stop_all_silences_music_and_se_without_starting_dummy() {
        let mut bus=SfxBus::new();bus.bgm(sfx::MUS_EVOLUTION);bus.play(sfx::SE_SELECT);
        assert!(bus.se_busy_until().is_some());
        let total=bus.total();bus.stop_all();
        assert!(bus.music_paused());assert_eq!(bus.current_bgm(),Some(sfx::MUS_EVOLUTION));
        assert!(bus.se_busy_until().is_none());
        assert!(bus.total()>total);
        assert!(!bus.recent().iter().any(|e|e.source==SfxSource::PlayBgm && e.id==sfx::MUS_DUMMY));
        bus.bgm(sfx::MUS_PALLET);assert!(!bus.music_paused());
    }

    #[test]
    fn pausing_the_bgm_stops_the_song_in_place() {
        let mut bus = SfxBus::new();
        assert!(bus.pause_bgm().is_none(), "nothing playing, nothing to stop");
        assert!(bus.bgm(sfx::MUS_PALLET).is_some());
        let paused = bus.pause_bgm().expect("the playing song stops");
        assert_eq!(paused.source, SfxSource::BgmPause);
        assert_eq!(paused.name, "MUS_PALLET", "the log names what was stopped");
        assert!(bus.music_paused());
        assert!(bus.pause_bgm().is_none(), "already stopped");
        let resumed = bus.resume_bgm().expect("and carries on");
        assert_eq!(resumed.source, SfxSource::BgmResume);
        assert!(!bus.music_paused());
        assert!(bus.resume_bgm().is_none(), "not paused any more");
        // A new song replaces the stopped one: the pause is over.
        bus.pause_bgm();
        bus.bgm(sfx::MUS_HEAL);
        assert!(!bus.music_paused());
    }

    #[test]
    fn the_window_is_capped_but_the_total_keeps_counting() {
        let mut bus = SfxBus::new();
        for _ in 0..RECENT_CAP + 10 {
            bus.frame_tick();
            bus.play(60000); // an id no table row carries
        }
        assert_eq!(bus.recent().len(), RECENT_CAP);
        assert_eq!(bus.total() as usize, RECENT_CAP + 10);
        // The dropped events are the oldest ones.
        assert_eq!(bus.recent().front().unwrap().frame, 11);
        bus.clear();
        assert!(bus.recent().is_empty());
        assert_eq!(bus.total() as usize, RECENT_CAP + 10);
    }

    #[test]
    fn json_is_the_debug_servers_shape() {
        let mut bus = SfxBus::new();
        bus.frame_tick();
        bus.play(sfx::SE_DOOR);
        let v = bus.json();
        let list = v.as_array().expect("the value is the event list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["frame"], 1);
        assert_eq!(list[0]["id"], 241);
        assert_eq!(list[0]["name"], "SE_DOOR");
        assert_eq!(list[0]["source"], "play-se");
        assert_eq!(list[0]["started"], true);
        assert_eq!(bus.total(), 1);
    }

    #[test]
    fn a_busy_player_drops_a_lower_priority_se() {
        // `MPlayStart` (src/m4a.c:611-666) on SE1 (`unk_B` 1): se_bag_cursor
        // is priority 5 and runs on SE1 for 4 frames, so a priority-4 ball
        // bounce on the same player inside that window never starts.
        let mut bus = SfxBus::new();
        let first = bus.play(sfx::SE_BAG_CURSOR);
        assert!(first.started, "SE1 is free");
        assert_eq!(bus.player_state(1).map(|(id, _)| id), Some(sfx::SE_BAG_CURSOR));
        assert_eq!(bus.player_state(1).map(|(_, at)| at), Some(4), "72 ms of hold");

        let second = bus.play(sfx::SE_BALL_BOUNCE_1);
        assert_eq!(second.id, sfx::SE_BALL_BOUNCE_1);
        assert!(!second.started, "priority 4 < 5 while SE1 is busy");
        assert_eq!(bus.names_on(0), vec!["SE_BAG_CURSOR", "SE_BALL_BOUNCE_1"]);
        assert_eq!(bus.started_on(0), vec!["SE_BAG_CURSOR"], "only one started");

        // A higher priority (or an equally loud one) replaces it.
        let third = bus.play(sfx::SE_DOOR);
        assert!(third.started, "priority 5 >= 5");

        // Once the hold runs out the player is free again.
        for _ in 0..40 {
            bus.frame_tick();
        }
        let late = bus.play(sfx::SE_BALL_BOUNCE_1);
        assert!(late.started, "SE1 freed up");
    }

    #[test]
    fn bgm_and_se3_players_never_gate() {
        // gMPlayTable's `unk_B` is 0 for BGM and SE3, so MPlayStart starts
        // unconditionally there (src/m4a.c:87 + 622).
        let mut bus = SfxBus::new();
        assert!(bus.bgm(sfx::MUS_VS_WILD).unwrap().started);
        assert!(bus.bgm(sfx::MUS_VS_TRAINER).unwrap().started, "BGM never gates");
        assert_eq!(bus.player_state(0).map(|(id, _)| id), Some(sfx::MUS_VS_TRAINER));
        // SE3 is the weather loop player (se_rain, se_thunderstorm, …) and
        // never gates either.
        let rain = sfx::id_of("SE_RAIN").expect("SE_RAIN is in the table");
        assert!(bus.play(rain).started);
        assert!(bus.play(rain).started, "SE3 replaces itself without asking");
    }

    #[test]
    fn bgm_maps_mus_none_and_the_gates() {
        let mut bus = SfxBus::new();
        assert_eq!(bus.bgm(sfx::MUS_NONE).unwrap().id, sfx::MUS_DUMMY);
        assert_eq!(bus.last_from(SfxSource::PlayBgm).unwrap().name, "MUS_DUMMY");
        bus.clear();
        bus.set_music_disabled(true);
        assert!(bus.bgm(sfx::MUS_VS_WILD).is_none(), "gDisableMusic silences BGM");
        assert!(bus.recent().is_empty());
        bus.set_music_disabled(false);
        assert!(bus.bgm(sfx::MUS_VS_WILD).is_some());
    }

    #[test]
    fn fanfares_hold_their_player_for_the_tables_own_frames() {
        // FANFARE_HEAL = { MUS_HEAL, 160 } (src/sound.c:55).
        let mut bus = SfxBus::new();
        let e = bus.fanfare_num(4).expect("fanfare 4 is in the table");
        assert_eq!(e.id, sfx::MUS_HEAL);
        assert_eq!(e.source, SfxSource::PlayFanfare);
        assert!(e.started);
        assert_eq!(bus.player_state(2).map(|(_, at)| at), Some(160));
    }

    #[test]
    fn panned_se_requests_carry_their_pan() {
        let mut bus = SfxBus::new();
        let e = bus.play_panned(sfx::SE_SUPER_EFFECTIVE, 63);
        assert_eq!(e.pan, 63);
        assert_eq!(e.source, SfxSource::PannedSe);
        assert_eq!(bus.last_from(SfxSource::PannedSe).unwrap().id, sfx::SE_SUPER_EFFECTIVE);
    }

    /// M528: a `PlayBGM` event names a rendered loop, and that loop's WAV is
    /// exactly the loop the converter took out of the sequence — the length
    /// the player loops on.
    #[test]
    fn a_bgm_request_carries_a_rendered_loop() {
        let mut bus = SfxBus::new();
        bus.frame_tick();
        let e = bus.bgm(sfx::MUS_PALLET).expect("PlayBGM");
        assert_eq!(e.source, SfxSource::PlayBgm);
        assert_eq!(e.name, "MUS_PALLET");
        let m = sfx::music_for(e.id).unwrap_or_else(|| panic!("{} has a rendered loop", e.name));
        assert_eq!(m.label, "mus_pallet");
        let w = sfx::parse_wav(sfx::music_wav(&m.label).expect("the loop is embedded")).unwrap();
        assert_eq!(w.samples, m.frames, "the file is intro + loop");
        assert_eq!(w.channels, 2);
        assert!(
            (m.loop_frames as f32 / w.sample_rate as f32 - m.loop_seconds).abs() < 0.02,
            "the loop's own frames are the loop's own length ({} vs {})",
            m.loop_frames as f32 / w.sample_rate as f32,
            m.loop_seconds
        );
        assert!(m.loop_end_tick > m.loop_start_tick, "the loop is a real span");
        // M1056: the index says where the loop starts *inside the file*, and
        // the mixer rewinds there rather than to sample 0 — the ROM's `GOTO`
        // back to the `[` marker. `mus_pallet`'s `[` is at tick 0, so its file
        // starts at the loop; the 56 intro-carrying songs put the intro's own
        // frames here since M1071 (the ledger is in
        // docs/regression-m1071/notes.md).
        assert_eq!(m.loop_start_tick, 0);
        assert_eq!(m.loop_start_frame, 0, "the file starts at the `[` marker");
        assert_eq!(m.loop_start_frame + m.loop_frames, m.frames, "intro + loop");
        assert_eq!(m.rate, 13379, "the ROM's own mixer rate (M1056)");
        // M573 rendered the last song, so every id in the table has a loop —
        // the ending's four-minute track included.
        let e = bus.bgm(sfx::MUS_CREDITS).unwrap();
        let credits = sfx::music_for(e.id).expect("the credits rendered");
        assert_eq!(credits.id, sfx::MUS_CREDITS);
        assert!(credits.loop_seconds > 249.0, "one loop is the whole piece");
        // An id outside the table still logs its request (silent).
        let e = bus.bgm(0xFFFE).unwrap();
        assert!(sfx::music_for(e.id).is_none(), "0xFFFE is not a song");
        assert_eq!(e.name, "UNKNOWN_SONG");
        // …and switching songs is two events on the same player.
        let e = bus.bgm(sfx::MUS_VS_WILD).unwrap();
        assert_eq!(e.starting_player(), Some(0), "music runs on the BGM player");
        assert_eq!(
            bus.names_on(e.frame),
            vec!["MUS_PALLET", "MUS_CREDITS", "UNKNOWN_SONG", "MUS_VS_WILD"]
        );
    }

    /// M1056: the index says where each song's loop starts *inside its file*
    /// (`loop_start_frame`) and how long that loop is (`loop_frames`) — the
    /// pair the mixer rewinds by (`Mixer::play_music`), which is the ROM's
    /// `GOTO`/`PATT` back to the `[` marker. The file is the intro (when one is
    /// rendered) followed by exactly one loop, so the two must add up to
    /// `frames`; a song whose `[` sits at tick 0 starts its file at the loop.
    #[test]
    fn every_rendered_loop_says_where_it_starts() {
        let mut intros = 0;
        let mut carrying_intro = 0;
        for m in sfx::music_loops() {
            assert_eq!(
                m.loop_start_frame + m.loop_frames,
                m.frames,
                "{}: intro frames + loop frames is the file",
                m.label
            );
            assert!(m.loop_frames > 0, "{}: an empty loop", m.label);
            assert!(m.loop_start_frame <= m.frames, "{}: loop past the file", m.label);
            let w = sfx::parse_wav(
                sfx::music_wav(&m.label).unwrap_or_else(|| panic!("{} is embedded", m.label)),
            )
            .unwrap();
            assert_eq!(w.samples, m.frames, "{}: the file's own frames", m.label);
            if m.loop_start_tick > 0 {
                intros += 1;
                if m.loop_start_frame > 0 {
                    carrying_intro += 1;
                }
            } else {
                assert_eq!(m.loop_start_frame, 0, "{}: `[` at tick 0 starts the file", m.label);
            }
        }
        // The set's own shape (M1071): 56 songs open with an intro — their `[`
        // is not at tick 0 — and every one of them now *renders* it. The file
        // is the intro, then the loop, and the mixer rewinds to the loop's own
        // start inside it (`docs/regression-m1071/notes.md` has the ledger).
        assert_eq!(intros, 56, "the songs whose `[` is not at tick 0");
        assert_eq!(carrying_intro, 56, "…and every one of them renders it");
        let intro_secs: f32 = sfx::music_loops()
            .iter()
            .map(|m| m.loop_start_frame as f32 / m.rate as f32)
            .sum();
        assert!(
            (intro_secs - 282.1).abs() < 0.5,
            "the intros the files carry: {intro_secs} s (the sequence's own 282 s)"
        );
    }

    /// M1071: an intro song's file opens with its *own* audio — the region the
    /// mixer skips on every pass after the first. `mus_oak` is the widest of
    /// them (13.5 s before the loop): the frames before `loop_start_frame` have
    /// real sound in them, and they are not the loop repeated.
    #[test]
    fn an_intro_song_carries_its_own_opening() {
        let m = sfx::music_loop_of("mus_oak").expect("mus_oak is rendered");
        assert_eq!(m.loop_start_tick, 864, "its `[` is not at tick 0");
        assert!(m.loop_start_frame > 0, "…so the file opens with the intro");
        let w = sfx::parse_wav(sfx::music_wav("mus_oak").expect("embedded")).unwrap();
        // The set is BFP (M1056), so the samples come from the codec, not the
        // straight read — the same decode the mixer plays.
        let samples =
            firered_data::sfx::decode_bfp(w.pcm, w.channels as usize, w.samples as usize);
        let intro = &samples[..m.loop_start_frame as usize * 2];
        let peak = intro.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 4000, "the intro is audio, not padding (peak {peak})");
        let nonzero = intro.iter().filter(|s| **s != 0).count();
        assert!(
            nonzero * 10 > intro.len() * 8,
            "…and it is not mostly silence ({nonzero} of {} samples)",
            intro.len()
        );
        // The loop's own opening (the tail is what the mixer wraps through):
        // the intro is its own music, not the loop repeated a second time.
        let loop_at = m.loop_start_frame as usize * 2;
        let window = intro.len().min(samples.len() - loop_at);
        assert!(window > 0, "the file has a loop after the intro");
        assert_ne!(
            &intro[..window],
            &samples[loop_at..][..window],
            "the intro is not the loop copied in front of itself"
        );
    }

    /// M556: the bus knows which cues *loop*. `loop_se` starts one on its own
    /// player (`MPlayStart` restarts it, so a second start does not stack),
    /// and `stop_se` is `m4aSongNumStop`: it frees the player and logs the
    /// stop, saying whether anything was actually cut.
    #[test]
    fn a_looping_se_starts_and_stops_by_hand() {
        let mut bus = SfxBus::new();
        bus.frame_tick();
        let id = firered_data::sfx::SE_LOW_HEALTH;
        assert!(firered_data::sfx::loops(id), "the low-HP beep is the looping one");
        assert!(
            !firered_data::sfx::loops(firered_data::sfx::SE_SELECT),
            "a one-shot cue is not"
        );

        let e = bus.loop_se(id);
        assert_eq!(e.source, SfxSource::LoopSe);
        assert_eq!(e.source.name(), "loop-se");
        assert_eq!(e.name, "SE_LOW_HEALTH");
        assert!(e.started, "the player was free");

        // A second start replaces the voice rather than stacking.
        let e = bus.loop_se(id);
        assert!(e.started);
        assert_eq!(bus.names_on(e.frame), vec!["SE_LOW_HEALTH", "SE_LOW_HEALTH"]);

        let e = bus.stop_se(id);
        assert_eq!(e.source, SfxSource::LoopSeStop);
        assert_eq!(e.source.name(), "loop-se-stop");
        assert!(e.started, "it cut the sounding voice");
        // …and stopping a silent cue is the ROM's own no-op.
        let e = bus.stop_se(id);
        assert!(!e.started, "nothing was playing");

        // The queued shape the battle uses goes through the same funnel.
        let e = bus.request(SfxRequest::loop_se(id));
        assert_eq!(e.source, SfxSource::LoopSe);
        let e = bus.request(SfxRequest::stop_loop_se(id));
        assert_eq!(e.source, SfxSource::LoopSeStop);
        assert!(e.started);
    }

    /// M529: a `PlayCry` request names the species (`SpeciesToCryId`), the
    /// mode it was called with, and the pan the call passed.
    #[test]
    fn a_cry_request_names_the_species_and_its_mode() {
        use firered_data::cries::CryMode;
        let mut bus = SfxBus::new();
        bus.frame_tick();
        let e = bus.cry("CHARMANDER", CryMode::Faint, -25);
        assert_eq!(e.source, SfxSource::Cry);
        assert_eq!(e.name, "CHARMANDER");
        assert_eq!(e.cry_mode, Some("faint"));
        assert_eq!(e.pan, -25);
        assert_eq!(e.volume, 120, "CRY_VOLUME");
        assert!(e.started, "a cry runs on its own players, never gated");
        let cry = firered_data::cries::cry("CHARMANDER").unwrap();
        assert_eq!(e.id, cry.cry_id, "SpeciesToCryId");
        // The mode's own parameters ride along (CRY_MODE_FAINT is lower).
        assert!((CryMode::Faint.params().pitch_semitones() + 3.1875).abs() < 1e-4);

        // The wild send-out's call: `PlayCry_Normal(species, 25)`.
        let e = bus.cry("PIDGEY", CryMode::Normal, 25);
        assert_eq!(e.cry_mode, Some("normal"));
        assert_eq!(e.id, firered_data::cries::cry("PIDGEY").unwrap().cry_id);
        // The debug state carries the mode too.
        let json = e.json();
        assert_eq!(json["source"], "cry");
        assert_eq!(json["cry_mode"], "normal");
        assert_eq!(json["name"], "PIDGEY");

        // A species outside the rendered table still logs an event (the
        // call happened), but with no cry id to play.
        let e = bus.cry("MISSINGNO", CryMode::Normal, 0);
        assert_eq!(e.source, SfxSource::Cry);
        assert_eq!(e.id, NO_CRY);
        assert_eq!(e.name, "UNKNOWN_SPECIES");
    }

    /// `MUS_EVOLUTION_INTRO`'s own SE id — the evolution scene's own cue.
    fn evolution_intro_id() -> u16 {
        firered_data::sfx::MUS_EVOLUTION_INTRO
    }

    /// The two gates the evolution scene reads (M878): `IsCryFinished()` and
    /// `IsSEPlaying()` hold *past* the cue's samples, the way the ROM's m4a
    /// player keeps its track bit set through the last note's release.  The
    /// release tail is the scene's own measured constant
    /// (docs/regression-m878): one frame for a cry, twelve for the jingle.
    #[test]
    fn evolution_gates_hold_past_the_samples() {
        use firered_data::cries::CryMode;
        let mut bus = SfxBus::new();
        bus.cry("CHARMANDER", CryMode::Normal, 0);
        let free = bus.cry_busy_until().expect("the cry's own length");
        for _ in 0..free {
            bus.frame_tick();
        }
        assert_eq!(bus.frame(), free, "the samples are done");
        assert!(bus.cry_finished_after(0), "the bare length is over");
        assert!(!bus.cry_finished_after(1), "the release still holds the gate");
        bus.frame_tick();
        assert!(bus.cry_finished_after(1), "one frame of release later");

        let mut bus = SfxBus::new();
        bus.play(evolution_intro_id());
        let free = bus.se_busy_until().expect("the jingle's own length");
        for _ in 0..free {
            bus.frame_tick();
        }
        assert!(bus.se_playing_after(12), "the release still holds the gate");
        for _ in 0..11 {
            bus.frame_tick();
        }
        assert!(bus.se_playing_after(12), "one frame short of the tail");
        bus.frame_tick();
        assert!(
            !bus.se_playing_after(12),
            "the gate opens exactly at samples + release"
        );
        assert!(bus.se_busy_until().is_none(), "the bare length is long over");
    }

    /// `FadeOutBGM`/`FadeInBGM` are not sound requests: they never enter the
    /// event log, and the call site works in a build without the backend.
    #[test]
    fn fading_the_music_is_not_a_sound_event() {
        let mut bus = SfxBus::new();
        bus.bgm(sfx::MUS_PALLET);
        let before = bus.total();
        bus.fade_music(4, false);
        bus.fade_music(4, true);
        assert_eq!(bus.total(), before, "a fade adds no events");
    }
}

#[cfg(feature = "web-audio")]
impl Drop for SfxBus {
    fn drop(&mut self) {
        if let Some(b) = external_preview_audio() {
            for key in self
                .preview_buffers
                .drain()
                .chain(self.preview_sound_buffers.drain())
                .chain(self.preview_music_buffers.drain())
            {
                (b.release_buffer)(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests_external_output {
    use super::*;
    #[test]
    fn battle_se_timeout_stops_both_actual_players_and_preserves_bgm_and_cry() {
        let mut bus=SfxBus::new();bus.enable_external_audio();
        bus.bgm(sfx::MUS_PALLET);
        bus.cry("CHARIZARD",firered_data::cries::CryMode::Normal,0);
        for player in [1,2] {
            let song=sfx::songs().iter().find(|s|s.player==player&&s.id!=0&&s.frames>0).unwrap();
            assert!(bus.play(song.id).started);
            assert_eq!(bus.player_state(player as usize).unwrap().0,song.id);
        }
        assert!(bus.native_se_playing());
        let music=bus.player_state(0);let cry=bus.cry_busy_until();
        let cry_primary=bus.cry_primary_end;let cry_task=bus.cry_task_counter;
        let volume=bus.bgm_control_volume;
        assert!(music.is_some()&&cry.is_some());
        bus.take_audio_commands();let total=bus.total();
        let event=bus.request(SfxRequest::stop_se_players());
        assert!(event.started);assert_eq!(event.source,SfxSource::StopSePlayers);
        assert_eq!(event.volume,0);assert_eq!(bus.total(),total+1);
        assert_eq!(bus.last(),Some(event));
        assert!(!bus.native_se_playing());
        assert!(bus.player_state(1).is_none()&&bus.player_state(2).is_none());
        assert_eq!(bus.player_state(0),music);assert_eq!(bus.cry_busy_until(),cry);
        assert_eq!(bus.cry_primary_end,cry_primary);assert_eq!(bus.cry_task_counter,cry_task);
        assert_eq!(bus.bgm_control_volume,volume);
        assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::StopPlayer(1),AudioCommand::StopPlayer(2)]),
            "both native and Web output receive actual player stops, without a BGM/cry stop");
        let idle=bus.request(SfxRequest::stop_se_players());assert!(!idle.started);
        assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::StopPlayer(1),AudioCommand::StopPlayer(2)]),
            "the original timeout still issues both stop calls when no SE remains active");
    }
    #[test]
    fn external_output_preserves_controls_and_emits_only_accepted_starts() {
        let mut bus = SfxBus::new(); bus.play(sfx::SE_SELECT); assert!(bus.take_audio_commands().is_empty());
        bus.enable_external_audio(); bus.bgm(sfx::MUS_PALLET); bus.pause_bgm(); bus.resume_bgm(); bus.fade_music(4,false);
        let commands = bus.take_audio_commands();
        assert!(matches!(commands.as_slice(),[AudioCommand::Request(SfxRequest {source:SfxSource::PlayBgm,..}),AudioCommand::Pause,AudioCommand::Resume,AudioCommand::Fade {speed:4,up:false}]));
        let high = sfx::songs().iter().filter(|song|song.player==1 && song.id>0 && song.frames>0).max_by_key(|s|s.priority).unwrap();
        let low = sfx::songs().iter().find(|song|song.player==1 && song.id>0 && song.priority<high.priority).unwrap();
        assert!(bus.play(high.id).started); assert!(!bus.play(low.id).started);
        assert_eq!(bus.take_audio_commands().len(),1,"priority rejection never reaches either audio backend");
        bus.stop_se(high.id); assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::Request(SfxRequest {source:SfxSource::LoopSeStop,..})]));
        bus.fanfare(sfx::MUS_POKE_FLUTE); assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::Request(SfxRequest {source:SfxSource::PlayFanfare,..})]));
    }
    #[test]
    fn external_output_is_lossless_beyond_the_recent_event_window_and_drains_once() {
        let mut bus = SfxBus::new(); bus.enable_external_audio();
        for _ in 0..100 {bus.play(sfx::SE_SELECT);}
        assert_eq!(bus.recent().len(),RECENT_CAP); assert_eq!(bus.take_audio_commands().len(),100);
        assert!(bus.take_audio_commands().is_empty());
    }
}

#[cfg(test)]
#[path = "tests/sfx_help_effects_sfx_tests.rs"]
mod help_effects_sfx_tests;

#[cfg(test)]
mod tests_script_cry {
    use super::*;
    use firered_data::cries::{CryMode,cry};
    #[test]
    fn successful_native_poll_outputs_sequence_clear_without_a_sound_event() {
        let mut bus=SfxBus::new(); bus.enable_external_audio();
        bus.script_cry("CHARIZARD",CryMode::Roar1);
        bus.take_audio_commands();
        for _ in 0..11 {
            bus.frame_tick();assert!(!bus.script_cry_finished());
        }
        assert!(bus.take_audio_commands().is_empty());
        bus.frame_tick();assert!(bus.script_cry_finished());
        assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::ClearCrySongs]));
        assert_eq!(bus.total(),1,"template clearing is not a sound request");
    }
    #[test]
    fn field_poll_matches_retail_task_phase_for_all_modes() {
        for (species, finished) in [
            ("BULBASAUR", [49,22,47,45,27,58,48,12,46,17,50,54,22]),
            ("CHARIZARD", [57,22,54,52,27,68,55,12,54,17,57,63,22]),
        ] {
            for (mode, end) in finished.into_iter().enumerate() {
                let mut bus=SfxBus::new();
                bus.script_cry(species,CryMode::from_id(mode as u8));
                for frame in 0..=end {
                    assert_eq!(bus.script_cry_finished(),frame==end,"{species} {mode} frame {frame}");
                    bus.frame_tick();
                }
            }
        }
    }
    #[test]
    fn script_task_waits_for_link_cleanup_and_next_field_poll() {
        for mode in [CryMode::Encounter,CryMode::Faint,CryMode::Roar1,CryMode::Doubles] {
            let mut bus=SfxBus::new(); bus.enable_external_audio();
            let c=cry("BULBASAUR").unwrap();
            let event=bus.script_cry("BULBASAUR",mode);
            assert_eq!(event.cry_mode,Some(mode.name()));
            assert_eq!(event.pan,0); assert_eq!(event.source,SfxSource::Cry);
            let commands=bus.take_audio_commands();
            assert!(matches!(commands.as_slice(),[AudioCommand::Request(req)] if req.source==SfxSource::ScriptCry));
            let expected=(mode.params().primary_link_frames(c)+1).max(3);
            for _ in 1..expected {bus.frame_tick();assert!(!bus.script_cry_finished());}
            bus.frame_tick(); assert!(bus.script_cry_finished());
        }
        assert_eq!(CryMode::Roar1.params().primary_game_frames(cry("BULBASAUR").unwrap()),15);
    }
    #[test]
    fn script_task_minimum_wait_and_latest_pointer_are_live() {
        let mut bus=SfxBus::new();
        bus.script_cry("MISSINGNO",CryMode::Normal);
        bus.frame_tick();assert!(!bus.script_cry_finished());
        bus.frame_tick();assert!(!bus.script_cry_finished());
        bus.frame_tick();assert!(bus.script_cry_finished());
        let mut bus=SfxBus::new();
        bus.cry("BULBASAUR",CryMode::Doubles,0);
        assert!(bus.script_cry_finished(),"ByMode Doubles creates no ducking task");
        bus.script_cry("BULBASAUR",CryMode::Roar1);
        for _ in 0..10 {bus.frame_tick();}
        bus.script_cry("CHARIZARD",CryMode::Faint);
        let target=bus.frame()+CryMode::Faint.params().primary_link_frames(cry("CHARIZARD").unwrap())+1;
        while bus.frame()<target-1 {bus.frame_tick();assert!(!bus.script_cry_finished());}
        bus.frame_tick();assert!(bus.script_cry_finished());
    }
}

#[cfg(test)]
mod tests_cry_stop {
    use super::*;
    #[test]
    fn conditional_and_unconditional_cry_cleanup_preserve_music_se_and_duck_task() {
        let mut bus=SfxBus::new();bus.enable_external_audio();bus.bgm(sfx::MUS_PALLET);bus.play(sfx::SE_SELECT);bus.cry("CHARIZARD",firered_data::cries::CryMode::Normal,0);bus.take_audio_commands();
        let music=bus.players[0];let se=bus.players[1];let task=bus.cry_task_counter;
        let event=bus.request(SfxRequest::stop_cry_and_clear(true));assert!(event.started);assert_eq!(event.volume,0);assert_eq!(event.source,SfxSource::CryPollStopClear);
        assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::StopCryAndClearSongs]));
        assert_eq!(bus.players[0].current,music.current);assert_eq!(bus.players[1].current,se.current);assert_eq!(bus.cry_task_counter,task,"stop does not destroy DuckBGM task");assert_eq!(bus.cry_busy_until(),None);
        let event=bus.request(SfxRequest::stop_cry_and_clear(true));assert!(!event.started);assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::ClearCrySongs]));
        let event=bus.request(SfxRequest::stop_cry_and_clear(false));assert!(!event.started);assert!(matches!(bus.take_audio_commands().as_slice(),[AudioCommand::StopCryAndClearSongs]));
        assert_eq!(bus.current_bgm(),Some(sfx::MUS_PALLET));
        let mut ended=SfxBus::new();ended.enable_external_audio();ended.cry("CHARIZARD",firered_data::cries::CryMode::Normal,0);let end=ended.cry_primary_end;ended.take_audio_commands();
        while ended.frame<end {ended.frame_tick();}
        let event=ended.request(SfxRequest::stop_cry_and_clear(true));assert!(!event.started);assert!(matches!(ended.take_audio_commands().as_slice(),[AudioCommand::ClearCrySongs]));
    }
}

#[cfg(test)]
#[path = "credits_cry_bus_tests.rs"]
mod credits_cry_bus_tests;

#[cfg(test)]
mod tests_owned_external_output {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn owned_sound_emits_one_portable_pcm_start_and_keeps_catalog_instance_private() {
        let catalog = Arc::new(firered_data::studio_audio::PreviewSounds::from_json(
            &serde_json::json!({"AUDIO_EXTERNAL_EFFECT": {
                "name": "Effect", "kind": "sfx", "rate": 8000,
                "samples": [1000, 2000, 3000]
            }}).to_string(),
        ).unwrap());
        let mut bus = SfxBus::new();
        bus.enable_external_audio();
        bus.set_preview_sounds(catalog);
        let id = bus.sound_id("AUDIO_EXTERNAL_EFFECT").unwrap();
        assert!(bus.play(id).started);
        let commands = bus.take_audio_commands();
        assert!(matches!(commands.as_slice(), [AudioCommand::PreviewSound { id: output_id, .. }] if *output_id == id));
        assert!(bus.take_audio_commands().is_empty());
        assert!(firered_data::sfx::lookup(id).is_none());
    }
}
