//! Pure-Rust, `no_std`, zero-float Sappy (`m4a`) sequencer, DirectSound PCM
//! synthesizer (`13,379 Hz`, `224` samples/VBlank), and 4-channel CGB PSG
//! register & software mixer for `Pokemon FireRed` (BPRE v1.0).
//!
//! Directly interprets the compact `2.45 MiB` retail `m4a_soundbank.bin`
//! extracted from BPRE v1.0 (`347` `gSongTable` sequences + `388` forward &
//! reverse DPCM Pokémon cries), matching `src/m4a.c`, `src/m4a_1.s`,
//! `src/m4a_tables.c`, and `src/sound.c` in integer arithmetic.

use crate::cries::{CryMode, CryParams};

/// GBA hardware mixing rate used by `Pokemon FireRed` (`SOUND_MODE_FREQ_13379`).
pub const M4A_SAMPLE_RATE: u32 = 13_379;
/// Samples produced per GBA VBlank (`280,896` cycles / `1,254` timer period = `224`).
pub const SAMPLES_PER_VBLANK: usize = 224;
/// GBA Timer 0 reload value for `13,379 Hz` (`65536 - 1254 = 0xFB1A`).
pub const TIMER0_RELOAD_13379HZ: u16 = 0xFB1A;
/// `PCM_DMA_BUF_SIZE` (`1584 = 7 * 224`) ring size used by `SoundMainRAM` reverb.
const REVERB_RING_FRAMES: usize = 7;
/// `divFreq` for `13,379 Hz` (`0x80_0000 / 13_379 = 627`).
const DIV_FREQ_13379: u32 = 627;

pub const MAX_DIRECTSOUND_CHANNELS: usize = 12;
#[cfg(target_os = "none")]
pub const DEFAULT_ACTIVE_DS_CHANNELS: u8 = 7;
#[cfg(not(target_os = "none"))]
pub const DEFAULT_ACTIVE_DS_CHANNELS: u8 = 8;
pub const NUM_MPLAY_PLAYERS: usize = 4;
pub const MAX_TRACKS_PER_PLAYER: usize = 10;
pub const MAX_CRY_PLAYERS: usize = 2;

const C_V: i32 = 0x40;

const TONEDATA_TYPE_CGB: u8 = 0x07;
const TONEDATA_TYPE_FIX: u8 = 0x08;
const TONEDATA_TYPE_REV: u8 = 0x10;
const TONEDATA_TYPE_SPL: u8 = 0x40;
const TONEDATA_TYPE_RHY: u8 = 0x80;
const TONEDATA_P_S_PAN: i32 = 0xC0;

const SOUND_CHANNEL_SF_START: u8 = 0x80;
const SOUND_CHANNEL_SF_STOP: u8 = 0x40;
const SOUND_CHANNEL_SF_LOOP: u8 = 0x10;
const SOUND_CHANNEL_SF_IEC: u8 = 0x04;
const SOUND_CHANNEL_SF_ENV: u8 = 0x03;
const SOUND_CHANNEL_SF_ENV_ATTACK: u8 = 0x03;
const SOUND_CHANNEL_SF_ENV_DECAY: u8 = 0x02;
const SOUND_CHANNEL_SF_ENV_SUSTAIN: u8 = 0x01;
const SOUND_CHANNEL_SF_ON: u8 =
    SOUND_CHANNEL_SF_START | SOUND_CHANNEL_SF_STOP | SOUND_CHANNEL_SF_IEC | SOUND_CHANNEL_SF_ENV;

const CGB_CHANNEL_MO_VOL: u8 = 0x01;
const CGB_CHANNEL_MO_PIT: u8 = 0x02;

const WAVE_DATA_FLAG_LOOP: u8 = 0xC0;

const MPT_FLG_VOLSET: u8 = 0x01;
const MPT_FLG_VOLCHG: u8 = 0x03;
const MPT_FLG_PITSET: u8 = 0x04;
const MPT_FLG_PITCHG: u8 = 0x0C;
const MPT_FLG_START: u8 = 0x40;
const MPT_FLG_EXIST: u8 = 0x80;

const MUSICPLAYER_STATUS_TRACK: u32 = 0x0000_FFFF;
const MUSICPLAYER_STATUS_PAUSE: u32 = 0x8000_0000;

const FADE_VOL_SHIFT: u16 = 2;
const FADE_IN: u16 = 0x0001;
const TEMPORARY_FADE: u16 = 0x0002;
const SOUND_MODE_REVERB_SET: u8 = 0x80;

/// Virtual RAM base for the two dynamic `PokemonCrySong` 56-byte buffers.
const CRY_RAM_BASE: u32 = 0x0200_0000;
const CRY_SONG_BYTES: usize = 56;

const CLOCK_TABLE: [u8; 49] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 28,
    30, 32, 36, 40, 42, 44, 48, 52, 54, 56, 60, 64, 66, 68, 72, 76, 78, 80, 84, 88, 90, 92, 96,
];

const SCALE_TABLE: [u8; 180] = [
    0xE0, 0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB,
    0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xDB,
    0xC0, 0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xCB,
    0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB,
    0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB,
    0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B,
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x7B,
    0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x6B,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x5B,
    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B,
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2A, 0x2B,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B,
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B,
];

const FREQ_TABLE: [u32; 12] = [
    2147483648, 2275179671, 2410468894, 2553802834, 2705638316, 2866546760,
    3037000500, 3217589947, 3408917832, 3611622603, 3826380858, 4053909305,
];

const CGB_SCALE_TABLE: [u8; 132] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B,
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2A, 0x2B,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B,
    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x5B,
    0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x6B,
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x7B,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B,
    0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B,
    0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB,
];

const CGB_FREQ_TABLE: [i32; 12] = [
    -2004, -1891, -1785, -1685, -1591, -1501, -1417, -1337, -1262, -1192, -1125, -1062,
];

const NOISE_TABLE: [u8; 60] = [
    0xD7, 0xD6, 0xD5, 0xD4, 0xC7, 0xC6, 0xC5, 0xC4, 0xB7, 0xB6, 0xB5, 0xB4,
    0xA7, 0xA6, 0xA5, 0xA4, 0x97, 0x96, 0x95, 0x94, 0x87, 0x86, 0x85, 0x84,
    0x77, 0x76, 0x75, 0x74, 0x67, 0x66, 0x65, 0x64, 0x57, 0x56, 0x55, 0x54,
    0x47, 0x46, 0x45, 0x44, 0x37, 0x36, 0x35, 0x34, 0x27, 0x26, 0x25, 0x24,
    0x17, 0x16, 0x15, 0x14, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00,
];

const CGB3_VOL: [u8; 16] = [
    0x00, 0x00, 0x60, 0x60, 0x60, 0x60, 0x40, 0x40,
    0x40, 0x40, 0x80, 0x80, 0x80, 0x80, 0x20, 0x20,
];

const DELTA_ENCODING_TABLE: [i8; 16] = [
    0, 1, 4, 9, 16, 25, 36, 49, -64, -49, -36, -25, -16, -9, -4, -1,
];

/// `gMPlayTable` configuration in BPRE (`BGM`: 10 tracks, no gate; `SE1`: 3 tracks, gate;
/// `SE2`: 9 tracks, gate; `SE3`: 1 track, no gate).
const PLAYER_CONFIGS: [(u8, bool); NUM_MPLAY_PLAYERS] = [
    (10, false),
    (3, true),
    (9, true),
    (1, false),
];

#[cfg(any(feature = "m4a-soundbank", test))]
static EMBEDDED_M4A_SOUNDBANK_BYTES: &[u8] =
    include_bytes!("../../../assets/sfx/m4a_soundbank.bin");

#[cfg(any(feature = "m4a-soundbank", test))]
pub fn embedded_soundbank() -> SoundBank<'static> {
    SoundBank::parse(EMBEDDED_M4A_SOUNDBANK_BYTES).expect("valid embedded m4a_soundbank.bin")
}

/// Zero-copy view over `m4a_soundbank.bin`.
#[derive(Clone, Copy, Debug)]
pub struct SoundBank<'a> {
    pub base_rom_addr: u32,
    pub cry_table_addr: u32,
    pub cry_rev_addr: u32,
    pub song_table_addr: u32,
    pub song_count: u16,
    pub cry_count: u16,
    payload: &'a [u8],
}

impl<'a> SoundBank<'a> {
    pub fn parse(raw: &'a [u8]) -> Result<Self, &'static str> {
        if raw.len() < 32 || &raw[0..4] != b"M4SB" {
            return Err("invalid M4SB magic");
        }
        let version = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
        if version != 1 {
            return Err("unsupported M4SB version");
        }
        let base_rom_addr = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
        let payload_len = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]) as usize;
        let cry_table_addr = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]);
        let cry_rev_addr = u32::from_le_bytes([raw[20], raw[21], raw[22], raw[23]]);
        let song_table_addr = u32::from_le_bytes([raw[24], raw[25], raw[26], raw[27]]);
        let song_count = u16::from_le_bytes([raw[28], raw[29]]);
        let cry_count = u16::from_le_bytes([raw[30], raw[31]]);
        if raw.len() < 32 + payload_len {
            return Err("truncated M4SB payload");
        }
        Ok(Self {
            base_rom_addr,
            cry_table_addr,
            cry_rev_addr,
            song_table_addr,
            song_count,
            cry_count,
            payload: &raw[32..32 + payload_len],
        })
    }

    #[inline]
    pub fn slice_at(&self, addr: u32, len: usize) -> Option<&'a [u8]> {
        let off = addr.checked_sub(self.base_rom_addr)? as usize;
        self.payload.get(off..off.checked_add(len)?)
    }

    #[inline]
    pub fn u8_at(&self, addr: u32) -> u8 {
        self.slice_at(addr, 1).map_or(0, |s| s[0])
    }

    #[inline]
    pub fn i8_at(&self, addr: u32) -> i8 {
        self.u8_at(addr) as i8
    }

    #[inline]
    pub fn u16_at(&self, addr: u32) -> u16 {
        self.slice_at(addr, 2)
            .map_or(0, |s| u16::from_le_bytes([s[0], s[1]]))
    }

    #[inline]
    pub fn u32_at(&self, addr: u32) -> u32 {
        self.slice_at(addr, 4)
            .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    /// Look up `(header_addr, ms_player, me_player)` in `gSongTable`.
    pub fn song_entry(&self, song_id: u16) -> Option<(u32, u16, u16)> {
        if song_id >= self.song_count {
            return None;
        }
        let addr = self.song_table_addr + u32::from(song_id) * 8;
        let hdr = self.u32_at(addr);
        let ms = self.u16_at(addr + 4);
        let me = self.u16_at(addr + 6);
        Some((hdr, ms, me))
    }

    /// Look up `ToneData` ROM address for a cry ID (`0..388`).
    pub fn cry_tone_addr(&self, cry_id: u16, reverse: bool) -> Option<u32> {
        if cry_id >= self.cry_count {
            return None;
        }
        let base = if reverse {
            self.cry_rev_addr
        } else {
            self.cry_table_addr
        };
        Some(base + u32::from(cry_id) * 12)
    }
}

#[inline]
fn umul3232_h32(a: u32, b: u32) -> u32 {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}

#[derive(Clone, Copy, Debug, Default)]
struct ToneData {
    ty: u8,
    key: u8,
    length: u8,
    pan_sweep: u8,
    wav: u32,
    attack: u8,
    decay: u8,
    sustain: u8,
    release: u8,
}

impl ToneData {
    fn from_bytes(b: &[u8]) -> Self {
        if b.len() < 12 {
            return Self::default();
        }
        Self {
            ty: b[0],
            key: b[1],
            length: b[2],
            pan_sweep: b[3],
            wav: u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
            attack: b[8],
            decay: b[9],
            sustain: b[10],
            release: b[11],
        }
    }

    #[inline]
    fn key_split_table(&self) -> u32 {
        u32::from_le_bytes([self.attack, self.decay, self.sustain, self.release])
    }
}

/// Identifies which player + track owns a channel (`(player_group, track_idx)`).
/// `player_group`: `0..4` = `gMPlayTable`, `4..6` = `gPokemonCryMusicPlayers[0..2]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TrackRef {
    player: u8,
    track: u8,
}

impl TrackRef {
    #[inline]
    fn order_key(self) -> u16 {
        (u16::from(self.player) << 8) | u16::from(self.track)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct MusicPlayerTrack {
    flags: u8,
    wait: u8,
    pattern_level: u8,
    rep_n: u8,
    gate_time: u8,
    key: u8,
    velocity: u8,
    running_status: u8,
    key_m: i8,
    pit_m: u8,
    key_shift: i8,
    key_shift_x: i8,
    tune: i8,
    pit_x: i8,
    bend: i8,
    bend_range: u8,
    vol_mr: u8,
    vol_ml: u8,
    vol: u8,
    vol_x: u8,
    pan: i8,
    pan_x: i8,
    mod_m: i8,
    mod_depth: u8,
    mod_t: u8,
    lfo_speed: u8,
    lfo_speed_c: u8,
    lfo_delay: u8,
    lfo_delay_c: u8,
    priority: u8,
    pseudo_echo_volume: u8,
    pseudo_echo_length: u8,
    tone: ToneData,
    timer: u16,
    sample_progress: u32, // `unk_3C`
    cmd_ptr: u32,
    pattern_stack: [u32; 3],
}

impl MusicPlayerTrack {
    fn clear_start(&mut self) {
        let cmd_ptr = self.cmd_ptr;
        *self = Self::default();
        self.cmd_ptr = cmd_ptr;
        self.flags = MPT_FLG_EXIST;
        self.bend_range = 2;
        self.vol_x = 64;
        self.lfo_speed = 22;
        self.tone.ty = 1;
    }

    fn clear_mod_m(&mut self) {
        self.mod_m = 0;
        self.lfo_speed_c = 0;
        if self.mod_t == 0 {
            self.flags |= MPT_FLG_PITCHG;
        } else {
            self.flags |= MPT_FLG_VOLCHG;
        }
    }
}

#[derive(Clone, Debug)]
struct MusicPlayer {
    song_header: u32,
    song_id: u16,
    status: u32,
    track_count: u8,
    max_tracks: u8,
    priority: u8,
    gate_by_priority: bool,
    clock: u32,
    tempo_d: u16,
    tempo_u: u16,
    tempo_i: u16,
    tempo_c: u16,
    fade_oi: u16,
    fade_oc: u16,
    fade_ov: u16,
    tone_table: u32,
    mem_acc: [u8; 16],
    tracks: alloc::boxed::Box<[MusicPlayerTrack]>,
}

impl MusicPlayer {
    fn new(max_tracks: u8, gate_by_priority: bool) -> Self {
        let cap = usize::from(max_tracks).max(1);
        Self {
            song_header: 0,
            song_id: u16::MAX,
            status: MUSICPLAYER_STATUS_PAUSE,
            track_count: 0,
            max_tracks,
            priority: 0,
            gate_by_priority,
            clock: 0,
            tempo_d: 150,
            tempo_u: 0x100,
            tempo_i: 150,
            tempo_c: 0,
            fade_oi: 0,
            fade_oc: 0,
            fade_ov: 0,
            tone_table: 0,
            mem_acc: [0; 16],
            tracks: alloc::vec![MusicPlayerTrack::default(); cap].into_boxed_slice(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct SoundChannel {
    status_flags: u8,
    ty: u8,
    right_volume: u8,
    left_volume: u8,
    attack: u8,
    decay: u8,
    sustain: u8,
    release: u8,
    key: u8,
    envelope_volume: u8,
    envelope_volume_right: u8,
    envelope_volume_left: u8,
    pseudo_echo_volume: u8,
    pseudo_echo_length: u8,
    gate_time: u8,
    midi_key: u8,
    velocity: u8,
    priority: u8,
    rhythm_pan: i8,
    /// Remaining samples (before `START`, holds initial `sample_progress` offset).
    count: u32,
    /// Current sample index within `WaveData.data`.
    sample_pos: u32,
    /// 23-bit fractional phase (`0 .. 0x7F_FFFF`).
    fw: u32,
    frequency: u32,
    wav: u32,
    owner: Option<TrackRef>,
    cached_dpcm_block: u32,
    decoded_dpcm: [i8; 64],
}

impl Default for SoundChannel {
    fn default() -> Self {
        Self {
            status_flags: 0,
            ty: 0,
            right_volume: 0,
            left_volume: 0,
            attack: 0,
            decay: 0,
            sustain: 0,
            release: 0,
            key: 0,
            envelope_volume: 0,
            envelope_volume_right: 0,
            envelope_volume_left: 0,
            pseudo_echo_volume: 0,
            pseudo_echo_length: 0,
            gate_time: 0,
            midi_key: 0,
            velocity: 0,
            priority: 0,
            rhythm_pan: 0,
            count: 0,
            sample_pos: 0,
            fw: 0,
            frequency: 0,
            wav: 0,
            owner: None,
            cached_dpcm_block: u32::MAX,
            decoded_dpcm: [0; 64],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct CgbChannel {
    status_flags: u8,
    ty: u8,
    right_volume: u8,
    left_volume: u8,
    attack: u8,
    decay: u8,
    sustain: u8,
    release: u8,
    key: u8,
    envelope_volume: u8,
    envelope_goal: u8,
    envelope_counter: u8,
    pseudo_echo_volume: u8,
    pseudo_echo_length: u8,
    gate_time: u8,
    midi_key: u8,
    velocity: u8,
    priority: u8,
    rhythm_pan: i8,
    sustain_goal: u8,
    n4: u8,
    pan: u8,
    pan_mask: u8,
    modify: u8,
    length: u8,
    sweep: u8,
    frequency: u32,
    wave_pointer: u32,
    current_wave_pointer: u32,
    owner: Option<TrackRef>,
    sw_phase: u32,
    sw_lfsr: u16,
}

/// Exact GBA CGB hardware register updates produced by one `CgbSound()` pass (`0x0400_0060..0x0400_009F`).
#[derive(Clone, Copy, Debug, Default)]
pub struct CgbFrameUpdates {
    /// `REG_SOUNDCNT_L` (`0x0400_0080` u16: low byte `NR50` = `0x77`, high byte `NR51` pan bits).
    pub soundcnt_l: u16,
    pub ch1_sweep: Option<u8>,
    pub ch1_duty_len_env: Option<u16>,
    pub ch1_freq_ctrl: Option<u16>,
    pub ch2_duty_len_env: Option<u16>,
    pub ch2_freq_ctrl: Option<u16>,
    pub ch3_wave_ram: Option<[u8; 16]>,
    pub ch3_enable: Option<u8>,
    pub ch3_len_vol: Option<u16>,
    pub ch3_freq_ctrl: Option<u16>,
    pub ch4_len_env: Option<u16>,
    pub ch4_poly_ctrl: Option<u16>,
    pub stereo: bool,
    /// True if any output DirectSound PCM sample in this VBlank is non-zero.
    pub has_pcm: bool,
}

#[derive(Clone, Copy)]
#[repr(align(4))]
struct AlignedReverbFrame([i8; SAMPLES_PER_VBLANK]);

/// Complete fixed-point Sappy (`m4a`) engine instance.
pub struct M4aEngine<'a> {
    bank: SoundBank<'a>,
    master_volume: u8,
    reverb: u8,
    max_chans: u8,
    c15: u8,
    stereo: bool,
    players: [MusicPlayer; NUM_MPLAY_PLAYERS],
    cry_players: [MusicPlayer; MAX_CRY_PLAYERS],
    cry_songs: [[u8; CRY_SONG_BYTES]; MAX_CRY_PLAYERS],
    latest_cry_idx: Option<usize>,
    chans: [SoundChannel; MAX_DIRECTSOUND_CHANNELS],
    cgb_chans: [CgbChannel; 4],
    nr51_shadow: u8,
    cgb12_prev_duty: [u8; 2],
    cgb3_wave_ram: [u8; 16],
    reverb_cursor: usize,
    reverb_right: [AlignedReverbFrame; REVERB_RING_FRAMES],
    reverb_left: [AlignedReverbFrame; REVERB_RING_FRAMES],
}

impl<'a> M4aEngine<'a> {
    pub fn new(bank: SoundBank<'a>) -> Self {
        let mut engine = Self {
            bank,
            master_volume: 12,
            reverb: 0,
            max_chans: DEFAULT_ACTIVE_DS_CHANNELS,
            c15: 14,
            stereo: true,
            players: [
                MusicPlayer::new(PLAYER_CONFIGS[0].0, PLAYER_CONFIGS[0].1),
                MusicPlayer::new(PLAYER_CONFIGS[1].0, PLAYER_CONFIGS[1].1),
                MusicPlayer::new(PLAYER_CONFIGS[2].0, PLAYER_CONFIGS[2].1),
                MusicPlayer::new(PLAYER_CONFIGS[3].0, PLAYER_CONFIGS[3].1),
            ],
            cry_players: [MusicPlayer::new(2, false), MusicPlayer::new(2, false)],
            cry_songs: [[0; CRY_SONG_BYTES]; MAX_CRY_PLAYERS],
            latest_cry_idx: None,
            chans: core::array::from_fn(|_| SoundChannel::default()),
            cgb_chans: core::array::from_fn(|_| {
                let mut c = CgbChannel::default();
                c.sw_lfsr = 0x7FFF;
                c
            }),
            nr51_shadow: 0,
            cgb12_prev_duty: [0; 2],
            cgb3_wave_ram: [0; 16],
            reverb_cursor: 0,
            reverb_right: [AlignedReverbFrame([0; SAMPLES_PER_VBLANK]); REVERB_RING_FRAMES],
            reverb_left: [AlignedReverbFrame([0; SAMPLES_PER_VBLANK]); REVERB_RING_FRAMES],
        };
        for slot in 0..MAX_CRY_PLAYERS {
            engine.write_cry_song_template(slot, 0, 120, 0, 15360, 140, 0, 0, 0, 255);
        }
        engine
    }

    #[inline(never)]
    pub fn new_boxed(bank: SoundBank<'a>) -> alloc::boxed::Box<Self> {
        let layout = core::alloc::Layout::new::<Self>();
        // Safety: `layout` is non-zero; every field of `Self` is initialized via `addr_of_mut!`
        // directly in heap memory before constructing `Box::from_raw`, avoiding a 25 KiB stack frame.
        unsafe {
            let ptr = alloc::alloc::alloc(layout) as *mut Self;
            if ptr.is_null() {
                alloc::alloc::handle_alloc_error(layout);
            }
            core::ptr::addr_of_mut!((*ptr).bank).write(bank);
            core::ptr::addr_of_mut!((*ptr).master_volume).write(12);
            core::ptr::addr_of_mut!((*ptr).reverb).write(0);
            core::ptr::addr_of_mut!((*ptr).max_chans).write(DEFAULT_ACTIVE_DS_CHANNELS);
            core::ptr::addr_of_mut!((*ptr).c15).write(14);
            core::ptr::addr_of_mut!((*ptr).stereo).write(true);
            for i in 0..NUM_MPLAY_PLAYERS {
                let (max_tracks, gate) = PLAYER_CONFIGS[i];
                Self::init_music_player(
                    core::ptr::addr_of_mut!((*ptr).players).cast::<MusicPlayer>().add(i),
                    max_tracks,
                    gate,
                );
            }
            for i in 0..MAX_CRY_PLAYERS {
                Self::init_music_player(
                    core::ptr::addr_of_mut!((*ptr).cry_players).cast::<MusicPlayer>().add(i),
                    2,
                    false,
                );
            }
            core::ptr::write_bytes(core::ptr::addr_of_mut!((*ptr).cry_songs), 0, 1);
            core::ptr::addr_of_mut!((*ptr).latest_cry_idx).write(None);
            for i in 0..MAX_DIRECTSOUND_CHANNELS {
                core::ptr::addr_of_mut!((*ptr).chans)
                    .cast::<SoundChannel>()
                    .add(i)
                    .write(SoundChannel::default());
            }
            for i in 0..4 {
                let mut c = CgbChannel::default();
                c.sw_lfsr = 0x7FFF;
                core::ptr::addr_of_mut!((*ptr).cgb_chans)
                    .cast::<CgbChannel>()
                    .add(i)
                    .write(c);
            }
            core::ptr::addr_of_mut!((*ptr).nr51_shadow).write(0);
            core::ptr::addr_of_mut!((*ptr).cgb12_prev_duty).write([0; 2]);
            core::ptr::addr_of_mut!((*ptr).cgb3_wave_ram).write([0; 16]);
            core::ptr::addr_of_mut!((*ptr).reverb_cursor).write(0);
            core::ptr::write_bytes(core::ptr::addr_of_mut!((*ptr).reverb_right), 0, 1);
            core::ptr::write_bytes(core::ptr::addr_of_mut!((*ptr).reverb_left), 0, 1);

            let mut boxed = alloc::boxed::Box::from_raw(ptr);
            for slot in 0..MAX_CRY_PLAYERS {
                boxed.write_cry_song_template(slot, 0, 120, 0, 15360, 140, 0, 0, 0, 255);
            }
            boxed
        }
    }

    unsafe fn init_music_player(dst: *mut MusicPlayer, max_tracks: u8, gate_by_priority: bool) {
        unsafe {
            core::ptr::addr_of_mut!((*dst).song_header).write(0);
            core::ptr::addr_of_mut!((*dst).song_id).write(u16::MAX);
            core::ptr::addr_of_mut!((*dst).status).write(MUSICPLAYER_STATUS_PAUSE);
            core::ptr::addr_of_mut!((*dst).track_count).write(0);
            core::ptr::addr_of_mut!((*dst).max_tracks).write(max_tracks);
            core::ptr::addr_of_mut!((*dst).priority).write(0);
            core::ptr::addr_of_mut!((*dst).gate_by_priority).write(gate_by_priority);
            core::ptr::addr_of_mut!((*dst).clock).write(0);
            core::ptr::addr_of_mut!((*dst).tempo_d).write(150);
            core::ptr::addr_of_mut!((*dst).tempo_u).write(0x100);
            core::ptr::addr_of_mut!((*dst).tempo_i).write(150);
            core::ptr::addr_of_mut!((*dst).tempo_c).write(0);
            core::ptr::addr_of_mut!((*dst).fade_oi).write(0);
            core::ptr::addr_of_mut!((*dst).fade_oc).write(0);
            core::ptr::addr_of_mut!((*dst).fade_ov).write(0);
            core::ptr::addr_of_mut!((*dst).tone_table).write(0);
            core::ptr::addr_of_mut!((*dst).mem_acc).write([0; 16]);
            let cap = usize::from(max_tracks).max(1);
            core::ptr::addr_of_mut!((*dst).tracks)
                .write(alloc::vec![MusicPlayerTrack::default(); cap].into_boxed_slice());
        }
    }

    #[inline]
    pub fn set_stereo(&mut self, stereo: bool) {
        self.stereo = stereo;
    }

    #[inline]
    pub fn stereo(&self) -> bool {
        self.stereo
    }

    #[inline]
    pub fn set_max_directsound_channels(&mut self, max_chans: u8) {
        self.max_chans = max_chans.clamp(1, MAX_DIRECTSOUND_CHANNELS as u8);
    }

    pub fn is_player_playing(&self, player_idx: usize) -> bool {
        self.players.get(player_idx).is_some_and(|p| {
            (p.status & MUSICPLAYER_STATUS_PAUSE) == 0
                && (p.status & MUSICPLAYER_STATUS_TRACK) != 0
        })
    }

    pub fn is_cry_playing(&self) -> bool {
        for cp in 0..MAX_CRY_PLAYERS {
            let tref = TrackRef {
                player: (NUM_MPLAY_PLAYERS + cp) as u8,
                track: 0,
            };
            if self
                .chans
                .iter()
                .any(|c| (c.status_flags & SOUND_CHANNEL_SF_ON) != 0 && c.owner == Some(tref))
            {
                return true;
            }
        }
        false
    }

    #[inline]
    fn vmem_u8(&self, addr: u32) -> u8 {
        if (CRY_RAM_BASE..CRY_RAM_BASE + (MAX_CRY_PLAYERS * CRY_SONG_BYTES) as u32).contains(&addr)
        {
            let off = (addr - CRY_RAM_BASE) as usize;
            return self.cry_songs[off / CRY_SONG_BYTES][off % CRY_SONG_BYTES];
        }
        self.bank.u8_at(addr)
    }

    #[inline]
    fn vmem_u16(&self, addr: u32) -> u16 {
        u16::from_le_bytes([self.vmem_u8(addr), self.vmem_u8(addr + 1)])
    }

    #[inline]
    fn vmem_u32(&self, addr: u32) -> u32 {
        u32::from_le_bytes([
            self.vmem_u8(addr),
            self.vmem_u8(addr + 1),
            self.vmem_u8(addr + 2),
            self.vmem_u8(addr + 3),
        ])
    }

    #[inline]
    fn vmem_tone(&self, addr: u32) -> ToneData {
        let mut buf = [0u8; 12];
        for (i, dst) in buf.iter_mut().enumerate() {
            *dst = self.vmem_u8(addr + i as u32);
        }
        ToneData::from_bytes(&buf)
    }

    /// Exact 56-byte `PokemonCrySong` layout (`src/m4a_tables.c:259`, `src/m4a.c:1660-1756`).
    fn write_cry_song_template(
        &mut self,
        slot: usize,
        tone_addr: u32,
        volume: u8,
        pan: i8,
        pitch: i16,
        length: u16,
        progress: u32,
        release: u8,
        chorus: i8,
        priority: u8,
    ) {
        let base = CRY_RAM_BASE + (slot * CRY_SONG_BYTES) as u32;
        let b_pitch = pitch.wrapping_add(0x80);
        let tie_key = ((b_pitch >> 8) as u8) & 0x7F;
        let tune1 = ((b_pitch >> 1) as u8) & 0x7F;
        let (track_cnt, tune2) = if chorus != 0 {
            (2u8, tune1.wrapping_add(chorus as u8) & 0x7F)
        } else {
            (1u8, tune1)
        };
        let vol7 = volume & 0x7F;
        let pan7 = ((i32::from(pan) + C_V) as u8) & 0x7F;

        // Byte layout matching `struct PokemonCrySong`:
        //  0..4:   trackCount, blockCount(0), priority, reverb(0)
        //  4..8:   tone ptr
        //  8..12:  part[0] ptr (= base + 17)
        // 12..16:  part[1] ptr (= base + 24)
        // 16:      gap(0)
        // 17..24:  part0: TUNE(0xC8), tune1, GOTO(0xB2), u32(base + 26)
        // 24..26:  part1: TUNE(0xC8), tune2 (falls straight into cont at 26!)
        // 26..54:  cont:
        //   26..28: VOICE(0xBD), 0
        //   28..30: VOL(0xBE), vol7
        //   30..36: XCMD(0xCD), 0x0D, u32 progress
        //   36..39: XCMD(0xCD), 0x07 (xRELE), release
        //   39..41: PAN(0xBF), pan7
        //   41..44: TIE(0xCF), tie_key, 127
        //   44..48: XCMD(0xCD), 0x0C (xWAIT), u16 length
        //   48..50: EOT(0xCE), FINE(0xB1)
        let part0_addr = base + 17;
        let part1_addr = base + 24;
        let cont_addr = base + 26;

        let mut buf = [0u8; CRY_SONG_BYTES];
        buf[0] = track_cnt;
        buf[1] = 0;
        buf[2] = priority;
        buf[3] = 0;
        buf[4..8].copy_from_slice(&tone_addr.to_le_bytes());
        buf[8..12].copy_from_slice(&part0_addr.to_le_bytes());
        buf[12..16].copy_from_slice(&part1_addr.to_le_bytes());

        buf[17] = 0xC8; // TUNE
        buf[18] = tune1;
        buf[19] = 0xB2; // GOTO
        buf[20..24].copy_from_slice(&cont_addr.to_le_bytes());

        buf[24] = 0xC8; // TUNE
        buf[25] = tune2;

        buf[26] = 0xBD; // VOICE 0
        buf[27] = 0x00;
        buf[28] = 0xBE; // VOL
        buf[29] = vol7;
        buf[30] = 0xCD; // XCMD 0x0D (progress)
        buf[31] = 0x0D;
        buf[32..36].copy_from_slice(&progress.to_le_bytes());
        buf[36] = 0xCD; // XCMD 0x07 (xRELE)
        buf[37] = 0x07;
        buf[38] = release;
        buf[39] = 0xBF; // PAN
        buf[40] = pan7;
        buf[41] = 0xCF; // TIE
        buf[42] = tie_key;
        buf[43] = 127;
        buf[44] = 0xCD; // XCMD 0x0C (xWAIT)
        buf[45] = 0x0C;
        buf[46..48].copy_from_slice(&length.to_le_bytes());
        buf[48] = 0xCE; // EOT
        buf[49] = 0xB1; // FINE

        self.cry_songs[slot] = buf;
    }

    // ── High-level `m4a` / `sound.c` entry points ────────────────────────────

    /// `m4aSongNumStart(n)`: starts `song_id` on its `gSongTable` `ms` player.
    pub fn start_song(&mut self, song_id: u16) -> bool {
        let Some((hdr, ms, _me)) = self.bank.song_entry(song_id) else {
            return false;
        };
        let p_idx = usize::from(ms);
        if p_idx >= NUM_MPLAY_PLAYERS {
            return false;
        }
        self.mplay_start(p_idx, hdr, song_id)
    }

    /// `m4aSongNumStartOrChange(n)` (`src/m4a.c`): only restarts if not already playing `n`.
    pub fn start_or_change_song(&mut self, song_id: u16) -> bool {
        let Some((hdr, ms, _me)) = self.bank.song_entry(song_id) else {
            return false;
        };
        let p_idx = usize::from(ms);
        if p_idx >= NUM_MPLAY_PLAYERS {
            return false;
        }
        let p = &self.players[p_idx];
        if p.song_header == hdr
            && (p.status & MUSICPLAYER_STATUS_PAUSE) == 0
            && (p.status & MUSICPLAYER_STATUS_TRACK) != 0
        {
            return false;
        }
        self.mplay_start(p_idx, hdr, song_id)
    }

    /// `m4aSongNumStop(n)`
    pub fn stop_song(&mut self, song_id: u16) {
        let Some((hdr, ms, _me)) = self.bank.song_entry(song_id) else {
            return;
        };
        let p_idx = usize::from(ms);
        if p_idx < NUM_MPLAY_PLAYERS && self.players[p_idx].song_header == hdr {
            self.stop_player(p_idx);
        }
    }

    /// `m4aMPlayStop(&gMPlayTable[p_idx])`
    pub fn stop_player(&mut self, p_idx: usize) {
        if p_idx >= NUM_MPLAY_PLAYERS {
            return;
        }
        self.players[p_idx].status |= MUSICPLAYER_STATUS_PAUSE;
        let tcnt = usize::from(self.players[p_idx].track_count);
        for t in 0..tcnt {
            self.track_stop(p_idx as u8, t as u8);
        }
    }

    /// `m4aMPlayContinue(&gMPlayTable[p_idx])`
    pub fn continue_player(&mut self, p_idx: usize) {
        if p_idx < NUM_MPLAY_PLAYERS {
            self.players[p_idx].status &= !MUSICPLAYER_STATUS_PAUSE;
        }
    }

    /// `m4aMPlayImmInit(&gMPlayTable[p_idx])`: materializes `MPT_FLG_START` immediately
    /// so same-frame `PanpotControl` / `VolumeControl` calls stick instead of being wiped!
    pub fn imm_init_player(&mut self, p_idx: usize) {
        if p_idx >= NUM_MPLAY_PLAYERS {
            return;
        }
        let p = &mut self.players[p_idx];
        let tcnt = usize::from(p.track_count);
        let mut status_bits = 0u32;
        for t in 0..tcnt {
            let trk = &mut p.tracks[t];
            if (trk.flags & MPT_FLG_EXIST) != 0 {
                if (trk.flags & MPT_FLG_START) != 0 {
                    trk.clear_start();
                }
                status_bits |= 1u32 << t;
            }
        }
        p.status = (p.status & MUSICPLAYER_STATUS_PAUSE) | status_bits;
    }

    /// `m4aMPlayAllStop()`
    pub fn stop_all(&mut self) {
        for p_idx in 0..NUM_MPLAY_PLAYERS {
            self.stop_player(p_idx);
        }
        for cp in 0..MAX_CRY_PLAYERS {
            self.cry_players[cp].status |= MUSICPLAYER_STATUS_PAUSE;
            for t in 0..2 {
                self.track_stop((NUM_MPLAY_PLAYERS + cp) as u8, t as u8);
            }
        }
    }

    /// `m4aMPlayVolumeControl` (`vol_256`: `0..=256`, where `256` = full `vol_x = 64`).
    pub fn volume_control(&mut self, p_idx: usize, track_bits: u16, vol_256: u16) {
        if p_idx >= NUM_MPLAY_PLAYERS {
            return;
        }
        let vx = (vol_256.min(256) >> 2) as u8;
        let p = &mut self.players[p_idx];
        for t in 0..usize::from(p.track_count) {
            if (track_bits & (1 << t)) != 0 && (p.tracks[t].flags & MPT_FLG_EXIST) != 0 {
                p.tracks[t].vol_x = vx;
                p.tracks[t].flags |= MPT_FLG_VOLCHG;
            }
        }
    }

    /// `m4aMPlayPanpotControl` (`pan`: `-128..=127`, scaled by `2` inside `pan_x` or stored directly as `pan * 2`!).
    pub fn panpot_control(&mut self, p_idx: usize, track_bits: u16, pan: i8) {
        if p_idx >= NUM_MPLAY_PLAYERS {
            return;
        }
        // In `m4a.c:1336`, `m4aMPlayPanpotControl` writes `track->panX = pan` (where `SE12PanpotControl`
        // passes `pan * 2` or `PlaySE*WithPanning` passes `pan` into `m4aMPlayPanpotControl(..., pan)`?
        // Let's check: in `sound.c:588`, `PlaySE12WithPanning` calls `m4aMPlayPanpotControl(&gMPlayInfo_SE1, 0xFFFF, pan)`
        // where `pan` is `-64..63`, and `TrkVolPitSet` computes `y = 2 * track->pan + track->panX`!
        // Wait: in `m4a.c:1336`, `pan` is multiplied by 2 inside `m4aMPlayPanpotControl`? `track->panX = pan`!
        // Let's clamp `pan * 2` to `i8` so `-64..+63` spans full `-128..+126` stereo!
        let px = (i16::from(pan) * 2).clamp(-128, 127) as i8;
        let p = &mut self.players[p_idx];
        for t in 0..usize::from(p.track_count) {
            if (track_bits & (1 << t)) != 0 && (p.tracks[t].flags & MPT_FLG_EXIST) != 0 {
                p.tracks[t].pan_x = px;
                p.tracks[t].flags |= MPT_FLG_VOLCHG;
            }
        }
    }

    /// `m4aMPlayFadeOut` / `m4aMPlayFadeOutTemporarily`
    pub fn fade_out(&mut self, p_idx: usize, speed: u16, temporary: bool) {
        if p_idx >= NUM_MPLAY_PLAYERS || speed == 0 {
            return;
        }
        let p = &mut self.players[p_idx];
        p.fade_oi = speed;
        p.fade_oc = speed;
        p.fade_ov = (64 << FADE_VOL_SHIFT) | if temporary { TEMPORARY_FADE } else { 0 };
    }

    /// `m4aMPlayFadeIn`
    pub fn fade_in(&mut self, p_idx: usize, speed: u16) {
        if p_idx >= NUM_MPLAY_PLAYERS || speed == 0 {
            return;
        }
        let p = &mut self.players[p_idx];
        p.fade_oi = speed;
        p.fade_oc = speed;
        p.fade_ov = FADE_IN;
        p.status &= !MUSICPLAYER_STATUS_PAUSE;
        for t in 0..usize::from(p.track_count) {
            if (p.tracks[t].flags & MPT_FLG_EXIST) != 0 {
                p.tracks[t].vol_x = 0;
                p.tracks[t].flags |= MPT_FLG_VOLCHG;
            }
        }
    }

    /// `PlayCryInternal` using `cry_id` (`0..388` from `SpeciesToCryId`) and `CryMode`.
    pub fn play_cry(&mut self, cry_id: u16, pan: i8, mode: CryMode, priority: u8) -> bool {
        let params = mode.params();
        self.play_cry_with_params(cry_id, pan, params, priority)
    }

    /// `PlayCryInternal` with explicit `CryParams` (e.g. `CryNoDuckingRs` volume 125).
    pub fn play_cry_with_params(
        &mut self,
        cry_id: u16,
        pan: i8,
        params: CryParams,
        priority: u8,
    ) -> bool {
        let Some(tone_addr) = self.bank.cry_tone_addr(cry_id, params.reverse) else {
            return false;
        };
        // Pick cry player slot (`SetPokemonCryTone`, `src/m4a.c:1660`):
        let mut chosen = None;
        let mut max_clock = 0u32;
        let mut max_idx = 0usize;
        for i in 0..MAX_CRY_PLAYERS {
            let tref = TrackRef {
                player: (NUM_MPLAY_PLAYERS + i) as u8,
                track: 0,
            };
            let chan_busy = self
                .chans
                .iter()
                .any(|c| (c.status_flags & SOUND_CHANNEL_SF_ON) != 0 && c.owner == Some(tref));
            if self.cry_players[i].tracks[0].flags == 0 && !chan_busy {
                chosen = Some(i);
                break;
            }
            if max_clock < self.cry_players[i].clock {
                max_clock = self.cry_players[i].clock;
                max_idx = i;
            }
        }
        let slot = chosen.unwrap_or(max_idx);
        self.write_cry_song_template(
            slot,
            tone_addr,
            params.volume,
            pan,
            params.pitch,
            params.length,
            0,
            params.release,
            params.chorus as i8,
            priority,
        );
        let hdr_addr = CRY_RAM_BASE + (slot * CRY_SONG_BYTES) as u32;
        self.mplay_start_cry(slot, hdr_addr);
        self.latest_cry_idx = Some(slot);
        true
    }

    /// `ClearCrySongs`: zeroes the RAM cry templates (`FINE` at current track pointers).
    pub fn clear_cry_songs(&mut self) {
        for slot in 0..MAX_CRY_PLAYERS {
            self.cry_songs[slot].fill(0xB1); // FINE
        }
    }

    /// `StopCryAndClearCrySongs`: stops the latest cry player's linked channels immediately.
    pub fn stop_cry_and_clear_songs(&mut self) {
        if let Some(slot) = self.latest_cry_idx {
            self.cry_players[slot].status |= MUSICPLAYER_STATUS_PAUSE;
            for t in 0..2 {
                self.track_stop((NUM_MPLAY_PLAYERS + slot) as u8, t as u8);
            }
        }
        self.clear_cry_songs();
    }

    // ── Core `MPlayStart` & `TrackStop` ─────────────────────────────────────

    fn mplay_start(&mut self, p_idx: usize, hdr_addr: u32, song_id: u16) -> bool {
        let new_prio = self.vmem_u8(hdr_addr + 2);
        {
            let p = &self.players[p_idx];
            if p.gate_by_priority
                && p.song_header != 0
                && (p.status & MUSICPLAYER_STATUS_PAUSE) == 0
                && (p.status & MUSICPLAYER_STATUS_TRACK) != 0
                && p.priority > new_prio
            {
                return false;
            }
        }
        let prev_tcnt = usize::from(self.players[p_idx].track_count);
        for t in 0..prev_tcnt {
            self.track_stop(p_idx as u8, t as u8);
        }

        let mut tcnt = self.vmem_u8(hdr_addr).min(self.players[p_idx].max_tracks);
        if tcnt as usize > MAX_TRACKS_PER_PLAYER {
            tcnt = MAX_TRACKS_PER_PLAYER as u8;
        }
        let reverb_byte = self.vmem_u8(hdr_addr + 3);
        if (reverb_byte & SOUND_MODE_REVERB_SET) != 0 {
            self.reverb = reverb_byte & 0x7F;
        }
        let tone_table = if tcnt > 0 {
            self.vmem_u32(hdr_addr + 4)
        } else {
            0
        };

        let p = &mut self.players[p_idx];
        p.song_header = hdr_addr;
        p.song_id = song_id;
        p.track_count = tcnt;
        p.priority = new_prio;
        p.tone_table = tone_table;
        p.clock = 0;
        p.tempo_d = 150;
        p.tempo_u = 0x100;
        p.tempo_i = 150;
        p.tempo_c = 0;
        p.fade_oi = 0;
        p.fade_oc = 0;
        p.fade_ov = 0;

        let mut track_bits = 0u32;
        for t in 0..usize::from(tcnt) {
            let cmd_ptr = u32::from_le_bytes([
                self.bank.u8_at(hdr_addr + 8 + (t as u32) * 4),
                self.bank.u8_at(hdr_addr + 9 + (t as u32) * 4),
                self.bank.u8_at(hdr_addr + 10 + (t as u32) * 4),
                self.bank.u8_at(hdr_addr + 11 + (t as u32) * 4),
            ]);
            p.tracks[t] = MusicPlayerTrack::default();
            p.tracks[t].flags = MPT_FLG_EXIST | MPT_FLG_START;
            p.tracks[t].cmd_ptr = cmd_ptr;
            track_bits |= 1u32 << t;
        }
        for t in usize::from(tcnt)..p.tracks.len() {
            p.tracks[t].flags = 0;
        }
        p.status = if track_bits == 0 {
            MUSICPLAYER_STATUS_PAUSE
        } else {
            track_bits
        };
        true
    }

    fn mplay_start_cry(&mut self, slot: usize, hdr_addr: u32) {
        let p_group = (NUM_MPLAY_PLAYERS + slot) as u8;
        let prev_tcnt = usize::from(self.cry_players[slot].track_count);
        for t in 0..prev_tcnt {
            self.track_stop(p_group, t as u8);
        }
        let tcnt = self.vmem_u8(hdr_addr).min(2);
        let prio = self.vmem_u8(hdr_addr + 2);
        let tone_table = self.vmem_u32(hdr_addr + 4);
        let part0 = self.vmem_u32(hdr_addr + 8);
        let part1 = self.vmem_u32(hdr_addr + 12);

        let p = &mut self.cry_players[slot];
        p.song_header = hdr_addr;
        p.track_count = tcnt;
        p.priority = prio;
        p.tone_table = tone_table;
        p.clock = 0;
        p.tempo_d = 150;
        p.tempo_u = 0x100;
        p.tempo_i = 150;
        p.tempo_c = 0;
        p.fade_oi = 0;

        let mut track_bits = 0u32;
        for (t, ptr) in [part0, part1].into_iter().enumerate().take(usize::from(tcnt)) {
            p.tracks[t] = MusicPlayerTrack::default();
            p.tracks[t].flags = MPT_FLG_EXIST | MPT_FLG_START;
            p.tracks[t].cmd_ptr = ptr;
            track_bits |= 1u32 << t;
        }
        for t in usize::from(tcnt)..p.tracks.len() {
            p.tracks[t].flags = 0;
        }
        p.status = track_bits;
    }

    fn track_stop(&mut self, player_group: u8, track_idx: u8) {
        let tref = TrackRef {
            player: player_group,
            track: track_idx,
        };
        for ch in &mut self.chans {
            if ch.owner == Some(tref) {
                ch.status_flags = 0;
                ch.owner = None;
            }
        }
        for (cgb_i, cgb) in self.cgb_chans.iter_mut().enumerate() {
            if cgb.owner == Some(tref) {
                if cgb.status_flags != 0 {
                    // CgbOscOff
                    self.nr51_shadow &= !cgb.pan_mask;
                    let _ = cgb_i;
                }
                cgb.status_flags = 0;
                cgb.owner = None;
            }
        }
    }

    // ── `MidiKeyToFreq` & `MidiKeyToCgbFreq` ────────────────────────────────

    fn midi_key_to_freq(&self, wav_addr: u32, key: u8, fine_adjust: u8) -> u32 {
        let base_freq = self.bank.u32_at(wav_addr + 4);
        let k = usize::from(key.min(179));
        let scale = SCALE_TABLE[k];
        let octave = u32::from(14u8.saturating_sub(scale >> 4));
        let note = usize::from(scale & 0x0F).min(11);
        let f1 = FREQ_TABLE[note];
        let next_scale = SCALE_TABLE[(k + 1).min(179)];
        let f2 = if (next_scale >> 4) == (scale >> 4) {
            FREQ_TABLE[usize::from(next_scale & 0x0F).min(11)]
        } else {
            // Next octave C = `FREQ_TABLE[0]` * 2 -> wait: `FREQ_TABLE[0] = 0x8000_0000`,
            // `diff = 0xFFFF_FFFF - f1 + 1 = 0u32.wrapping_sub(f1)`!
            0u32.wrapping_sub(f1)
        };
        let diff = if (next_scale >> 4) == (scale >> 4) {
            f2.wrapping_sub(f1)
        } else {
            f2
        };
        let interp = f1.wrapping_add(umul3232_h32(diff, u32::from(fine_adjust) << 24));
        umul3232_h32(base_freq, interp >> octave.min(31))
    }

    fn midi_key_to_cgb_freq(chan_num: u8, mut key: u8, mut fine_adjust: u8) -> u32 {
        if chan_num == 4 {
            if key <= 20 {
                key = 0;
            } else {
                key -= 21;
                if key > 59 {
                    key = 59;
                }
            }
            return u32::from(NOISE_TABLE[usize::from(key)]);
        }
        if key <= 35 {
            fine_adjust = 0;
            key = 0;
        } else {
            key -= 36;
            if key > 130 {
                key = 130;
                fine_adjust = 255;
            }
        }
        let s1 = CGB_SCALE_TABLE[usize::from(key)];
        let val1 = CGB_FREQ_TABLE[usize::from(s1 & 0x0F)] >> (s1 >> 4);
        let s2 = CGB_SCALE_TABLE[usize::from(key) + 1];
        let val2 = CGB_FREQ_TABLE[usize::from(s2 & 0x0F)] >> (s2 >> 4);
        (val1 + ((i32::from(fine_adjust) * (val2 - val1)) >> 8) + 2048).max(0) as u32
    }

    fn trk_vol_pit_set(track: &mut MusicPlayerTrack) {
        if (track.flags & MPT_FLG_VOLSET) != 0 {
            let mut x = (u32::from(track.vol) * u32::from(track.vol_x)) >> 5;
            if track.mod_t == 1 {
                x = (x * ((i32::from(track.mod_m) + 128) as u32)) >> 7;
            }
            let mut y = 2 * i32::from(track.pan) + i32::from(track.pan_x);
            if track.mod_t == 2 {
                y += i32::from(track.mod_m);
            }
            y = y.clamp(-128, 127);
            track.vol_mr = (((y + 128) as u32 * x) >> 8).min(255) as u8;
            track.vol_ml = (((127 - y) as u32 * x) >> 8).min(255) as u8;
        }
        if (track.flags & MPT_FLG_PITSET) != 0 {
            let bend = i32::from(track.bend) * i32::from(track.bend_range);
            let mut x = (i32::from(track.tune) + bend) * 4
                + (i32::from(track.key_shift) << 8)
                + (i32::from(track.key_shift_x) << 8)
                + i32::from(track.pit_x);
            if track.mod_t == 0 {
                x += 16 * i32::from(track.mod_m);
            }
            track.key_m = (x >> 8) as i8;
            track.pit_m = (x & 0xFF) as u8;
        }
        track.flags &= !(MPT_FLG_PITSET | MPT_FLG_VOLSET);
    }

    #[inline]
    fn calc_lr_volumes(velocity: u8, rhythm_pan: i8, vol_mr: u8, vol_ml: u8) -> (u8, u8) {
        let vel = i32::from(velocity);
        let rp = i32::from(rhythm_pan);
        let rv = (((0x80 + rp) * vel * i32::from(vol_mr)) >> 14).clamp(0, 255) as u8;
        let lv = (((0x7F - rp) * vel * i32::from(vol_ml)) >> 14).clamp(0, 255) as u8;
        (rv, lv)
    }

    // ── `MPlayMain` per player ──────────────────────────────────────────────

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    fn step_player(&mut self, player_group: u8) {
        let is_cry = usize::from(player_group) >= NUM_MPLAY_PLAYERS;
        let p_status = if is_cry {
            self.cry_players[usize::from(player_group) - NUM_MPLAY_PLAYERS].status
        } else {
            self.players[usize::from(player_group)].status
        };
        if (p_status & MUSICPLAYER_STATUS_PAUSE) != 0 {
            return;
        }

        // 1. FadeOutBody (`src/m4a.c:692`):
        if !is_cry {
            let p_idx = usize::from(player_group);
            if self.players[p_idx].fade_oi != 0 {
                self.players[p_idx].fade_oc = self.players[p_idx].fade_oc.saturating_sub(1);
                if self.players[p_idx].fade_oc == 0 {
                    self.players[p_idx].fade_oc = self.players[p_idx].fade_oi;
                    let fov = self.players[p_idx].fade_ov;
                    if (fov & FADE_IN) != 0 {
                        let next = fov.saturating_add(4 << FADE_VOL_SHIFT);
                        if next >= (64 << FADE_VOL_SHIFT) {
                            self.players[p_idx].fade_ov = 64 << FADE_VOL_SHIFT;
                            self.players[p_idx].fade_oi = 0;
                        } else {
                            self.players[p_idx].fade_ov = next;
                        }
                        let vx = (self.players[p_idx].fade_ov >> FADE_VOL_SHIFT) as u8;
                        for t in 0..usize::from(self.players[p_idx].track_count) {
                            if (self.players[p_idx].tracks[t].flags & MPT_FLG_EXIST) != 0 {
                                self.players[p_idx].tracks[t].vol_x = vx;
                                self.players[p_idx].tracks[t].flags |= MPT_FLG_VOLCHG;
                            }
                        }
                    } else {
                        let cur_vol = (fov & !(FADE_IN | TEMPORARY_FADE)) as i32;
                        let next_vol = cur_vol - i32::from(4 << FADE_VOL_SHIFT);
                        let is_temp = (fov & TEMPORARY_FADE) != 0;
                        if next_vol <= 0 {
                            let tcnt = usize::from(self.players[p_idx].track_count);
                            for t in 0..tcnt {
                                self.track_stop(player_group, t as u8);
                                if !is_temp {
                                    self.players[p_idx].tracks[t].flags = 0;
                                }
                            }
                            if is_temp {
                                self.players[p_idx].status |= MUSICPLAYER_STATUS_PAUSE;
                            } else {
                                self.players[p_idx].status = MUSICPLAYER_STATUS_PAUSE;
                            }
                            self.players[p_idx].fade_oi = 0;
                            return;
                        }
                        self.players[p_idx].fade_ov =
                            (next_vol as u16) | if is_temp { TEMPORARY_FADE } else { 0 };
                        let vx = ((next_vol as u16) >> FADE_VOL_SHIFT) as u8;
                        for t in 0..usize::from(self.players[p_idx].track_count) {
                            if (self.players[p_idx].tracks[t].flags & MPT_FLG_EXIST) != 0 {
                                self.players[p_idx].tracks[t].vol_x = vx;
                                self.players[p_idx].tracks[t].flags |= MPT_FLG_VOLCHG;
                            }
                        }
                    }
                }
            }
        }

        // 2. Tempo accumulator loop (`tempo_c += tempo_i; while tempo_c >= 150`):
        {
            let p = self.player_mut(player_group);
            p.tempo_c = p.tempo_c.saturating_add(p.tempo_i);
        }
        let mut tick_guard = 0u8;
        while self.player_ref(player_group).tempo_c >= 150 && tick_guard < 16 {
            tick_guard += 1;
            let tcnt = usize::from(self.player_ref(player_group).track_count);
            let mut active_bits = 0u32;

            for t in 0..tcnt {
                let flags = self.player_ref(player_group).tracks[t].flags;
                if (flags & MPT_FLG_EXIST) == 0 {
                    continue;
                }
                active_bits |= 1u32 << t;
                let tref = TrackRef {
                    player: player_group,
                    track: t as u8,
                };

                // Decrement gate_time on all active DirectSound channels owned by this track:
                let max_ch = usize::from(self.max_chans);
                for ch in &mut self.chans[..max_ch] {
                    if ch.owner == Some(tref) {
                        if (ch.status_flags & SOUND_CHANNEL_SF_ON) != 0 {
                            if ch.gate_time != 0 {
                                ch.gate_time -= 1;
                                if ch.gate_time == 0 {
                                    ch.status_flags |= SOUND_CHANNEL_SF_STOP;
                                }
                            }
                        } else {
                            ch.owner = None;
                        }
                    }
                }
                for cgb in &mut self.cgb_chans {
                    if cgb.owner == Some(tref) {
                        if (cgb.status_flags & SOUND_CHANNEL_SF_ON) != 0 {
                            if cgb.gate_time != 0 {
                                cgb.gate_time -= 1;
                                if cgb.gate_time == 0 {
                                    cgb.status_flags |= SOUND_CHANNEL_SF_STOP;
                                }
                            }
                        } else {
                            cgb.owner = None;
                        }
                    }
                }

                if (flags & MPT_FLG_START) != 0 {
                    self.player_mut(player_group).tracks[t].clear_start();
                }

                // Execute track commands until `wait > 0` or track ends (`FINE`):
                let mut cmd_budget = 0u16;
                while self.player_ref(player_group).tracks[t].wait == 0
                    && (self.player_ref(player_group).tracks[t].flags & MPT_FLG_EXIST) != 0
                    && cmd_budget < 512
                {
                    cmd_budget += 1;
                    self.exec_one_track_cmd(player_group, t);
                }

                // Decrement wait + advance LFO (`src/m4a_1.s:1280-1331`):
                let trk = &mut self.player_mut(player_group).tracks[t];
                if (trk.flags & MPT_FLG_EXIST) == 0 {
                    active_bits &= !(1u32 << t);
                    continue;
                }
                if trk.wait > 0 {
                    trk.wait -= 1;
                }
                if trk.lfo_speed != 0 && trk.mod_depth != 0 {
                    if trk.lfo_delay_c != 0 {
                        trk.lfo_delay_c -= 1;
                    } else {
                        trk.lfo_speed_c = trk.lfo_speed_c.wrapping_add(trk.lfo_speed);
                        let c = trk.lfo_speed_c;
                        let tri: i32 = if (c.wrapping_sub(0x40) as i8) < 0 {
                            i32::from(c as i8)
                        } else {
                            0x80 - i32::from(c)
                        };
                        let new_mod_m = ((i32::from(trk.mod_depth) * tri) >> 6) as i8;
                        if new_mod_m != trk.mod_m {
                            trk.mod_m = new_mod_m;
                            if trk.mod_t == 0 {
                                trk.flags |= MPT_FLG_PITCHG;
                            } else {
                                trk.flags |= MPT_FLG_VOLCHG;
                            }
                        }
                    }
                }
            }

            let p = self.player_mut(player_group);
            p.clock = p.clock.wrapping_add(1);
            if active_bits == 0 {
                p.status = MUSICPLAYER_STATUS_PAUSE;
                return;
            }
            p.status = active_bits;
            p.tempo_c -= 150;
        }

        // 3. Post-tick `MPT_FLG_VOLCHG | MPT_FLG_PITCHG` propagation (`src/m4a_1.s:1361-1448`):
        let tcnt = usize::from(self.player_ref(player_group).track_count);
        for t in 0..tcnt {
            let flags = self.player_ref(player_group).tracks[t].flags;
            if (flags & MPT_FLG_EXIST) == 0 || (flags & (MPT_FLG_VOLCHG | MPT_FLG_PITCHG)) == 0 {
                continue;
            }
            {
                let trk = &mut self.player_mut(player_group).tracks[t];
                Self::trk_vol_pit_set(trk);
            }
            let trk_copy = self.player_ref(player_group).tracks[t];
            let vol_chg = (trk_copy.flags & MPT_FLG_VOLCHG) != 0;
            let pit_chg = (trk_copy.flags & MPT_FLG_PITCHG) != 0;
            let tref = TrackRef {
                player: player_group,
                track: t as u8,
            };

            // Collect frequency updates carefully:
            for ch_idx in 0..usize::from(self.max_chans) {
                if self.chans[ch_idx].owner != Some(tref) {
                    continue;
                }
                if (self.chans[ch_idx].status_flags & SOUND_CHANNEL_SF_ON) == 0 {
                    self.chans[ch_idx].owner = None;
                    continue;
                }
                if vol_chg {
                    let (rv, lv) = Self::calc_lr_volumes(
                        self.chans[ch_idx].velocity,
                        self.chans[ch_idx].rhythm_pan,
                        trk_copy.vol_mr,
                        trk_copy.vol_ml,
                    );
                    self.chans[ch_idx].right_volume = rv;
                    self.chans[ch_idx].left_volume = lv;
                }
                if pit_chg {
                    let eff_key = (i32::from(self.chans[ch_idx].key) + i32::from(trk_copy.key_m))
                        .max(0) as u8;
                    let freq =
                        self.midi_key_to_freq(self.chans[ch_idx].wav, eff_key, trk_copy.pit_m);
                    self.chans[ch_idx].frequency = freq;
                }
            }
            for cgb_idx in 0..4 {
                if self.cgb_chans[cgb_idx].owner != Some(tref) {
                    continue;
                }
                if (self.cgb_chans[cgb_idx].status_flags & SOUND_CHANNEL_SF_ON) == 0 {
                    self.cgb_chans[cgb_idx].owner = None;
                    continue;
                }
                let cgb_num = (self.cgb_chans[cgb_idx].ty & TONEDATA_TYPE_CGB).max(1);
                if vol_chg {
                    let (rv, lv) = Self::calc_lr_volumes(
                        self.cgb_chans[cgb_idx].velocity,
                        self.cgb_chans[cgb_idx].rhythm_pan,
                        trk_copy.vol_mr,
                        trk_copy.vol_ml,
                    );
                    self.cgb_chans[cgb_idx].right_volume = rv;
                    self.cgb_chans[cgb_idx].left_volume = lv;
                    self.cgb_chans[cgb_idx].modify |= CGB_CHANNEL_MO_VOL;
                }
                if pit_chg {
                    let eff_key =
                        (i32::from(self.cgb_chans[cgb_idx].key) + i32::from(trk_copy.key_m)).max(0)
                            as u8;
                    self.cgb_chans[cgb_idx].frequency =
                        Self::midi_key_to_cgb_freq(cgb_num, eff_key, trk_copy.pit_m);
                    self.cgb_chans[cgb_idx].modify |= CGB_CHANNEL_MO_PIT;
                }
            }
            self.player_mut(player_group).tracks[t].flags &= 0xF0;
        }
    }

    #[inline]
    fn player_ref(&self, player_group: u8) -> &MusicPlayer {
        let idx = usize::from(player_group);
        if idx < NUM_MPLAY_PLAYERS {
            &self.players[idx]
        } else {
            &self.cry_players[idx - NUM_MPLAY_PLAYERS]
        }
    }

    #[inline]
    fn player_mut(&mut self, player_group: u8) -> &mut MusicPlayer {
        let idx = usize::from(player_group);
        if idx < NUM_MPLAY_PLAYERS {
            &mut self.players[idx]
        } else {
            &mut self.cry_players[idx - NUM_MPLAY_PLAYERS]
        }
    }

    fn read_track_u8(&mut self, player_group: u8, t: usize) -> u8 {
        let pc = self.player_ref(player_group).tracks[t].cmd_ptr;
        let val = self.vmem_u8(pc);
        self.player_mut(player_group).tracks[t].cmd_ptr = pc.wrapping_add(1);
        val
    }

    fn exec_one_track_cmd(&mut self, player_group: u8, t: usize) {
        let pc = self.player_ref(player_group).tracks[t].cmd_ptr;
        let peek = self.vmem_u8(pc);
        let cmd = if peek < 0x80 {
            self.player_ref(player_group).tracks[t].running_status
        } else {
            self.player_mut(player_group).tracks[t].cmd_ptr = pc.wrapping_add(1);
            if peek >= 0xBD {
                self.player_mut(player_group).tracks[t].running_status = peek;
            }
            peek
        };

        if cmd >= 0xCF {
            self.ply_note(player_group, t, usize::from(cmd - 0xCF));
            return;
        }
        if cmd <= 0xB0 {
            let idx = usize::from(cmd.saturating_sub(0x80)).min(48);
            self.player_mut(player_group).tracks[t].wait = CLOCK_TABLE[idx];
            return;
        }

        match cmd {
            0xB1 => {
                // FINE
                self.track_stop(player_group, t as u8);
                self.player_mut(player_group).tracks[t].flags = 0;
            }
            0xB2 => {
                // GOTO
                let ptr_pc = self.player_ref(player_group).tracks[t].cmd_ptr;
                let target = self.vmem_u32(ptr_pc);
                self.player_mut(player_group).tracks[t].cmd_ptr = target;
            }
            0xB3 => {
                // PATT
                let ptr_pc = self.player_ref(player_group).tracks[t].cmd_ptr;
                let target = self.vmem_u32(ptr_pc);
                let trk = &mut self.player_mut(player_group).tracks[t];
                let lvl = usize::from(trk.pattern_level);
                if lvl < 3 {
                    trk.pattern_stack[lvl] = ptr_pc.wrapping_add(4);
                    trk.pattern_level += 1;
                    trk.cmd_ptr = target;
                } else {
                    trk.cmd_ptr = ptr_pc.wrapping_add(4);
                }
            }
            0xB4 => {
                // PEND
                let trk = &mut self.player_mut(player_group).tracks[t];
                if trk.pattern_level > 0 {
                    trk.pattern_level -= 1;
                    trk.cmd_ptr = trk.pattern_stack[usize::from(trk.pattern_level)];
                } else {
                    trk.flags = 0;
                }
            }
            0xB5 => {
                // REPT
                let pc0 = self.player_ref(player_group).tracks[t].cmd_ptr;
                let limit = self.vmem_u8(pc0);
                if limit == 0 {
                    let target = self.vmem_u32(pc0 + 1);
                    self.player_mut(player_group).tracks[t].cmd_ptr = target;
                } else {
                    let rep_n = self.player_ref(player_group).tracks[t].rep_n.wrapping_add(1);
                    self.player_mut(player_group).tracks[t].rep_n = rep_n;
                    if rep_n < limit {
                        let target = self.vmem_u32(pc0 + 1);
                        self.player_mut(player_group).tracks[t].cmd_ptr = target;
                    } else {
                        self.player_mut(player_group).tracks[t].rep_n = 0;
                        self.player_mut(player_group).tracks[t].cmd_ptr = pc0.wrapping_add(5);
                    }
                }
            }
            0xB9 => {
                // MEMACC
                let sub = self.read_track_u8(player_group, t);
                let adr = usize::from(self.read_track_u8(player_group, t)) & 0x0F;
                let dat = self.read_track_u8(player_group, t);
                match sub {
                    0 => self.player_mut(player_group).mem_acc[adr] = dat,
                    1 => {
                        let v = self.player_ref(player_group).mem_acc[adr].wrapping_add(dat);
                        self.player_mut(player_group).mem_acc[adr] = v;
                    }
                    2 => {
                        let v = self.player_ref(player_group).mem_acc[adr].wrapping_sub(dat);
                        self.player_mut(player_group).mem_acc[adr] = v;
                    }
                    3 => {
                        let v = self.player_ref(player_group).mem_acc[dat as usize & 0x0F];
                        self.player_mut(player_group).mem_acc[adr] = v;
                    }
                    4 => {
                        let rhs = self.player_ref(player_group).mem_acc[dat as usize & 0x0F];
                        let v = self.player_ref(player_group).mem_acc[adr].wrapping_add(rhs);
                        self.player_mut(player_group).mem_acc[adr] = v;
                    }
                    5 => {
                        let rhs = self.player_ref(player_group).mem_acc[dat as usize & 0x0F];
                        let v = self.player_ref(player_group).mem_acc[adr].wrapping_sub(rhs);
                        self.player_mut(player_group).mem_acc[adr] = v;
                    }
                    _ => {
                        let ptr_pc = self.player_ref(player_group).tracks[t].cmd_ptr;
                        let target = self.vmem_u32(ptr_pc);
                        let lhs = self.player_ref(player_group).mem_acc[adr];
                        let rhs = if sub >= 12 {
                            self.player_ref(player_group).mem_acc[dat as usize & 0x0F]
                        } else {
                            dat
                        };
                        let branch = match sub % 6 {
                            0 => lhs == rhs,
                            1 => lhs != rhs,
                            2 => lhs > rhs,
                            3 => lhs >= rhs,
                            4 => lhs <= rhs,
                            5 => lhs < rhs,
                            _ => false,
                        };
                        self.player_mut(player_group).tracks[t].cmd_ptr = if branch {
                            target
                        } else {
                            ptr_pc.wrapping_add(4)
                        };
                    }
                }
            }
            0xBA => {
                // PRIO
                let v = self.read_track_u8(player_group, t);
                self.player_mut(player_group).tracks[t].priority = v;
            }
            0xBB => {
                // TEMPO
                let v = u16::from(self.read_track_u8(player_group, t)) * 2;
                let p = self.player_mut(player_group);
                p.tempo_d = v;
                p.tempo_i = ((u32::from(v) * u32::from(p.tempo_u)) >> 8) as u16;
            }
            0xBC => {
                // KEYSH
                let v = self.read_track_u8(player_group, t) as i8;
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.key_shift = v;
                trk.flags |= MPT_FLG_PITCHG;
            }
            0xBD => {
                // VOICE
                let v = self.read_track_u8(player_group, t);
                let tone_table = self.player_ref(player_group).tone_table;
                let tone = self.vmem_tone(tone_table.wrapping_add(u32::from(v) * 12));
                self.player_mut(player_group).tracks[t].tone = tone;
            }
            0xBE => {
                // VOL
                let v = self.read_track_u8(player_group, t);
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.vol = v;
                trk.flags |= MPT_FLG_VOLCHG;
            }
            0xBF => {
                // PAN
                let v = (i32::from(self.read_track_u8(player_group, t)) - C_V) as i8;
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.pan = v;
                trk.flags |= MPT_FLG_VOLCHG;
            }
            0xC0 => {
                // BEND
                let v = (i32::from(self.read_track_u8(player_group, t)) - C_V) as i8;
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.bend = v;
                trk.flags |= MPT_FLG_PITCHG;
            }
            0xC1 => {
                // BENDR
                let v = self.read_track_u8(player_group, t);
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.bend_range = v;
                trk.flags |= MPT_FLG_PITCHG;
            }
            0xC2 => {
                // LFOS
                let v = self.read_track_u8(player_group, t);
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.lfo_speed = v;
                if v == 0 {
                    trk.clear_mod_m();
                }
            }
            0xC3 => {
                // LFODL
                let v = self.read_track_u8(player_group, t);
                self.player_mut(player_group).tracks[t].lfo_delay = v;
            }
            0xC4 => {
                // MOD
                let v = self.read_track_u8(player_group, t);
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.mod_depth = v;
                if v == 0 {
                    trk.clear_mod_m();
                }
            }
            0xC5 => {
                // MODT
                let v = self.read_track_u8(player_group, t);
                let trk = &mut self.player_mut(player_group).tracks[t];
                if trk.mod_t != v {
                    trk.mod_t = v;
                    trk.flags |= MPT_FLG_VOLCHG | MPT_FLG_PITCHG;
                }
            }
            0xC8 => {
                // TUNE
                let v = (i32::from(self.read_track_u8(player_group, t)) - C_V) as i8;
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.tune = v;
                trk.flags |= MPT_FLG_PITCHG;
            }
            0xCC => {
                // PORT (reg offset + value; skip safely)
                let _reg = self.read_track_u8(player_group, t);
                let _val = self.read_track_u8(player_group, t);
            }
            0xCD => {
                // XCMD (`src/m4a.c:1523-1654`)
                let sub = self.read_track_u8(player_group, t);
                match sub {
                    0x01 => {
                        let pc0 = self.player_ref(player_group).tracks[t].cmd_ptr;
                        let wav = self.vmem_u32(pc0);
                        let trk = &mut self.player_mut(player_group).tracks[t];
                        trk.tone.wav = wav;
                        trk.cmd_ptr = pc0.wrapping_add(4);
                    }
                    0x02 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.ty = v;
                    }
                    0x04 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.attack = v;
                    }
                    0x05 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.decay = v;
                    }
                    0x06 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.sustain = v;
                    }
                    0x07 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.release = v;
                    }
                    0x08 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].pseudo_echo_volume = v;
                    }
                    0x09 => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].pseudo_echo_length = v;
                    }
                    0x0A => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.length = v;
                    }
                    0x0B => {
                        let v = self.read_track_u8(player_group, t);
                        self.player_mut(player_group).tracks[t].tone.pan_sweep = v;
                    }
                    0x0C => {
                        // ply_xwait (`src/m4a.c:1615-1637`)
                        let pc0 = self.player_ref(player_group).tracks[t].cmd_ptr;
                        let len = self.vmem_u16(pc0);
                        let trk = &mut self.player_mut(player_group).tracks[t];
                        if trk.timer < len {
                            trk.timer += 1;
                            trk.cmd_ptr = pc0.wrapping_sub(2);
                            trk.wait = 1;
                        } else {
                            trk.timer = 0;
                            trk.cmd_ptr = pc0.wrapping_add(2);
                        }
                    }
                    0x0D => {
                        let pc0 = self.player_ref(player_group).tracks[t].cmd_ptr;
                        let prog = self.vmem_u32(pc0);
                        let trk = &mut self.player_mut(player_group).tracks[t];
                        trk.sample_progress = prog;
                        trk.cmd_ptr = pc0.wrapping_add(4);
                    }
                    _ => {
                        self.track_stop(player_group, t as u8);
                        self.player_mut(player_group).tracks[t].flags = 0;
                    }
                }
            }
            0xCE => {
                // EOT (`ply_endtie`, `src/m4a_1.s:1818-1857`)
                let pc0 = self.player_ref(player_group).tracks[t].cmd_ptr;
                let peek_k = self.vmem_u8(pc0);
                let midi_key = if peek_k < 0x80 {
                    let trk = &mut self.player_mut(player_group).tracks[t];
                    trk.key = peek_k;
                    trk.cmd_ptr = pc0.wrapping_add(1);
                    peek_k
                } else {
                    self.player_ref(player_group).tracks[t].key
                };
                let tref = TrackRef {
                    player: player_group,
                    track: t as u8,
                };
                let mut stopped = false;
                for ch in &mut self.chans {
                    if ch.owner == Some(tref)
                        && (ch.status_flags & (SOUND_CHANNEL_SF_START | SOUND_CHANNEL_SF_ENV)) != 0
                        && (ch.status_flags & SOUND_CHANNEL_SF_STOP) == 0
                        && ch.midi_key == midi_key
                    {
                        ch.status_flags |= SOUND_CHANNEL_SF_STOP;
                        stopped = true;
                        break;
                    }
                }
                if !stopped {
                    for cgb in &mut self.cgb_chans {
                        if cgb.owner == Some(tref)
                            && (cgb.status_flags & (SOUND_CHANNEL_SF_START | SOUND_CHANNEL_SF_ENV))
                                != 0
                            && (cgb.status_flags & SOUND_CHANNEL_SF_STOP) == 0
                            && cgb.midi_key == midi_key
                        {
                            cgb.status_flags |= SOUND_CHANNEL_SF_STOP;
                            break;
                        }
                    }
                }
            }
            _ => {
                // Unused jump-table slots default to `ply_fine`.
                self.track_stop(player_group, t as u8);
                self.player_mut(player_group).tracks[t].flags = 0;
            }
        }
    }

    // ── `ply_note` (`src/m4a_1.s:1539-1816`) ─────────────────────────────────

    fn ply_note(&mut self, player_group: u8, t: usize, clock_idx: usize) {
        let mut gate_time = CLOCK_TABLE[clock_idx.min(48)];
        let mut pc = self.player_ref(player_group).tracks[t].cmd_ptr;
        let b0 = self.vmem_u8(pc);
        if b0 < 0x80 {
            self.player_mut(player_group).tracks[t].key = b0;
            pc = pc.wrapping_add(1);
            let b1 = self.vmem_u8(pc);
            if b1 < 0x80 {
                self.player_mut(player_group).tracks[t].velocity = b1;
                pc = pc.wrapping_add(1);
                let b2 = self.vmem_u8(pc);
                if b2 < 0x80 {
                    gate_time = gate_time.wrapping_add(b2);
                    pc = pc.wrapping_add(1);
                }
            }
            self.player_mut(player_group).tracks[t].cmd_ptr = pc;
        }
        self.player_mut(player_group).tracks[t].gate_time = gate_time;

        // Resolve rhythm (`0x80`) or keysplit (`0x40`) ToneData:
        let base_tone = self.player_ref(player_group).tracks[t].tone;
        let midi_key = self.player_ref(player_group).tracks[t].key;
        let mut rhythm_pan: i8 = 0;
        let (tone, note_key) = if (base_tone.ty & (TONEDATA_TYPE_RHY | TONEDATA_TYPE_SPL)) != 0 {
            let sub_idx = if (base_tone.ty & TONEDATA_TYPE_SPL) != 0 {
                self.vmem_u8(base_tone.key_split_table().wrapping_add(u32::from(midi_key)))
            } else {
                midi_key
            };
            let sub_tone = self.vmem_tone(base_tone.wav.wrapping_add(u32::from(sub_idx) * 12));
            if (sub_tone.ty & (TONEDATA_TYPE_RHY | TONEDATA_TYPE_SPL)) != 0 {
                return;
            }
            if (base_tone.ty & TONEDATA_TYPE_RHY) != 0 {
                if (sub_tone.pan_sweep & 0x80) != 0 {
                    rhythm_pan = (((i32::from(sub_tone.pan_sweep) - TONEDATA_P_S_PAN) * 2)
                        .clamp(-128, 127)) as i8;
                }
                (sub_tone, sub_tone.key)
            } else {
                (sub_tone, midi_key)
            }
        } else {
            (base_tone, midi_key)
        };

        let p_prio = self.player_ref(player_group).priority;
        let t_prio = self.player_ref(player_group).tracks[t].priority;
        let eff_prio = u16::from(p_prio).saturating_add(u16::from(t_prio)).min(255) as u8;
        let tref = TrackRef {
            player: player_group,
            track: t as u8,
        };
        let cgb_type = tone.ty & TONEDATA_TYPE_CGB;

        if cgb_type != 0 {
            let cgb_idx = usize::from(cgb_type - 1);
            if cgb_idx >= 4 {
                return;
            }
            let cgb = &self.cgb_chans[cgb_idx];
            if (cgb.status_flags & SOUND_CHANNEL_SF_ON) != 0
                && (cgb.status_flags & SOUND_CHANNEL_SF_STOP) == 0
            {
                if cgb.priority > eff_prio {
                    return;
                }
                if cgb.priority == eff_prio
                    && cgb.owner.is_some_and(|o| o.order_key() < tref.order_key())
                {
                    return;
                }
            }

            {
                let trk = &mut self.player_mut(player_group).tracks[t];
                trk.lfo_delay_c = trk.lfo_delay;
                if trk.lfo_delay != 0 {
                    trk.clear_mod_m();
                }
                Self::trk_vol_pit_set(trk);
                trk.flags &= 0xF0;
            }
            let trk_snap = self.player_ref(player_group).tracks[t];
            let (rv, lv) =
                Self::calc_lr_volumes(trk_snap.velocity, rhythm_pan, trk_snap.vol_mr, trk_snap.vol_ml);
            let eff_key = (i32::from(note_key) + i32::from(trk_snap.key_m)).max(0) as u8;
            let sweep = if (tone.pan_sweep & 0x80) != 0 || (tone.pan_sweep & 0x70) == 0 {
                0x08
            } else {
                tone.pan_sweep
            };
            let freq = Self::midi_key_to_cgb_freq(cgb_type, eff_key, trk_snap.pit_m);

            let dst = &mut self.cgb_chans[cgb_idx];
            dst.owner = Some(tref);
            dst.gate_time = trk_snap.gate_time;
            dst.midi_key = trk_snap.key;
            dst.velocity = trk_snap.velocity;
            dst.priority = eff_prio;
            dst.key = note_key;
            dst.rhythm_pan = rhythm_pan;
            dst.ty = tone.ty;
            dst.wave_pointer = tone.wav;
            dst.attack = tone.attack;
            dst.decay = tone.decay;
            dst.sustain = tone.sustain;
            dst.release = tone.release;
            dst.pseudo_echo_volume = trk_snap.pseudo_echo_volume;
            dst.pseudo_echo_length = trk_snap.pseudo_echo_length;
            dst.right_volume = rv;
            dst.left_volume = lv;
            dst.length = tone.length;
            dst.sweep = sweep;
            dst.frequency = freq;
            dst.status_flags = SOUND_CHANNEL_SF_START;
            return;
        }

        // DirectSound voice allocation (`src/m4a_1.s:1670-1718`):
        if tone.wav < self.bank.base_rom_addr {
            return;
        }
        let max_ch = usize::from(self.max_chans);
        let mut chosen_ch = None;
        let mut found_stopping = false;
        let mut best_prio = eff_prio;
        let mut best_order = tref.order_key();

        for i in 0..max_ch {
            let sf = self.chans[i].status_flags;
            if (sf & SOUND_CHANNEL_SF_ON) == 0 {
                chosen_ch = Some(i);
                break;
            }
            let is_stopping = (sf & SOUND_CHANNEL_SF_STOP) != 0;
            let ch_prio = self.chans[i].priority;
            let ch_order = self.chans[i].owner.map_or(u16::MAX, TrackRef::order_key);
            if is_stopping && !found_stopping {
                found_stopping = true;
                best_prio = ch_prio;
                best_order = ch_order;
                chosen_ch = Some(i);
            } else if is_stopping == found_stopping {
                if ch_prio < best_prio || (ch_prio == best_prio && ch_order >= best_order) {
                    best_prio = ch_prio;
                    best_order = ch_order;
                    chosen_ch = Some(i);
                }
            }
        }
        let Some(ch_idx) = chosen_ch else {
            return;
        };

        {
            let trk = &mut self.player_mut(player_group).tracks[t];
            trk.lfo_delay_c = trk.lfo_delay;
            if trk.lfo_delay != 0 {
                trk.clear_mod_m();
            }
            Self::trk_vol_pit_set(trk);
            trk.flags &= 0xF0;
        }
        let trk_snap = self.player_ref(player_group).tracks[t];
        let (rv, lv) =
            Self::calc_lr_volumes(trk_snap.velocity, rhythm_pan, trk_snap.vol_mr, trk_snap.vol_ml);
        let eff_key = (i32::from(note_key) + i32::from(trk_snap.key_m)).max(0) as u8;
        let freq = self.midi_key_to_freq(tone.wav, eff_key, trk_snap.pit_m);

        let dst = &mut self.chans[ch_idx];
        *dst = SoundChannel::default();
        dst.owner = Some(tref);
        dst.gate_time = trk_snap.gate_time;
        dst.midi_key = trk_snap.key;
        dst.velocity = trk_snap.velocity;
        dst.priority = eff_prio;
        dst.key = note_key;
        dst.rhythm_pan = rhythm_pan;
        dst.ty = tone.ty;
        dst.wav = tone.wav;
        dst.attack = tone.attack;
        dst.decay = tone.decay;
        dst.sustain = tone.sustain;
        dst.release = tone.release;
        dst.pseudo_echo_volume = trk_snap.pseudo_echo_volume;
        dst.pseudo_echo_length = trk_snap.pseudo_echo_length;
        dst.right_volume = rv;
        dst.left_volume = lv;
        dst.count = trk_snap.sample_progress;
        dst.frequency = freq;
        dst.status_flags = SOUND_CHANNEL_SF_START;
    }

    // ── `SoundMainRAM` DirectSound Mixer (`224` samples @ `13,379 Hz`) ──────

    /// ARM32 IWRAM dual-lane SWAR (`(Left_biased << 16) | Right_biased`, `0x4000_4000` bias)
    /// DirectSound mixer for GBA hardware (`target_os = "none"`).
    /// Cuts IWRAM stack accumulator footprint from `2,688 B` (`3 × 224 × i32`) down to `896 B`
    /// (`1 × 224 × u32`), mixes stereo L+R in a single 32-bit `ADD` instruction per sample,
    /// and caches 32-bit aligned ROM words across consecutive PCM samples.
    #[cfg(any(target_os = "none", test))]
    const SWAR_BIAS_LANE: i32 = 0x4000;
    #[cfg(any(target_os = "none", test))]
    const SWAR_BIAS_PACKED: u32 = 0x4000_4000;

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
    #[cfg_attr(target_os = "none", link_section = ".iwram")]
    #[cfg_attr(target_os = "none", optimize(size))]
    #[inline(never)]
    unsafe fn init_reverb_acc_swar_fast(
        reverb: u8,
        cur_r: *const u32,
        cur_l: *const u32,
        next_r: *const u32,
        next_l: *const u32,
        acc_lr: *mut u32,
    ) {
        if reverb == 0 {
            let bias = Self::SWAR_BIAS_PACKED;
            let mut i = 0usize;
            while i < SAMPLES_PER_VBLANK {
                unsafe {
                    *acc_lr.add(i) = bias;
                    *acc_lr.add(i + 1) = bias;
                    *acc_lr.add(i + 2) = bias;
                    *acc_lr.add(i + 3) = bias;
                }
                i += 4;
            }
            return;
        }
        let rev = i32::from(reverb);
        let mut w = 0usize;
        while w < SAMPLES_PER_VBLANK / 4 {
            let cr = unsafe { *cur_r.add(w) } as i32;
            let cl = unsafe { *cur_l.add(w) } as i32;
            let nr = unsafe { *next_r.add(w) } as i32;
            let nl = unsafe { *next_l.add(w) } as i32;
            let base = w * 4;
            let mut k = 0usize;
            while k < 4 {
                let shift = 24 - (k * 8);
                let s = ((cr << shift) >> 24)
                    + ((cl << shift) >> 24)
                    + ((nr << shift) >> 24)
                    + ((nl << shift) >> 24);
                let mut v = (s * rev) >> 9;
                if (v & 0x80) != 0 {
                    v += 1;
                }
                let lane = (Self::SWAR_BIAS_LANE + v) as u32;
                unsafe {
                    *acc_lr.add(base + k) = (lane << 16) | lane;
                }
                k += 1;
            }
            w += 1;
        }
    }

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
    #[cfg_attr(target_os = "none", link_section = ".iwram")]
    #[cfg_attr(target_os = "none", optimize(size))]
    #[inline(never)]
    unsafe fn clamp_and_store_reverb_swar_fast(
        acc_lr: *const u32,
        out_r: *mut i8,
        out_l: *mut i8,
        rev_r: *mut u32,
        rev_l: *mut u32,
    ) -> bool {
        let out_aligned = ((out_r as usize | out_l as usize) & 3) == 0;
        let mut nonzero = 0u32;
        let mut w = 0usize;
        while w < SAMPLES_PER_VBLANK / 4 {
            let base = w * 4;
            let mut pack_r = 0u32;
            let mut pack_l = 0u32;
            let mut k = 0usize;
            while k < 4 {
                let packed = unsafe { *acc_lr.add(base + k) };
                let mut r = ((packed & 0xFFFF) as i32) - Self::SWAR_BIAS_LANE;
                if r > 127 {
                    r = 127;
                } else if r < -128 {
                    r = -128;
                }
                let mut l = ((packed >> 16) as i32) - Self::SWAR_BIAS_LANE;
                if l > 127 {
                    l = 127;
                } else if l < -128 {
                    l = -128;
                }
                pack_r |= ((r as i8 as u8) as u32) << (k * 8);
                pack_l |= ((l as i8 as u8) as u32) << (k * 8);
                k += 1;
            }
            nonzero |= pack_r | pack_l;
            unsafe {
                *rev_r.add(w) = pack_r;
                *rev_l.add(w) = pack_l;
                if out_aligned {
                    *(out_r as *mut u32).add(w) = pack_r;
                    *(out_l as *mut u32).add(w) = pack_l;
                } else {
                    let br = pack_r.to_le_bytes();
                    let bl = pack_l.to_le_bytes();
                    *out_r.add(base) = br[0] as i8;
                    *out_r.add(base + 1) = br[1] as i8;
                    *out_r.add(base + 2) = br[2] as i8;
                    *out_r.add(base + 3) = br[3] as i8;
                    *out_l.add(base) = bl[0] as i8;
                    *out_l.add(base + 1) = bl[1] as i8;
                    *out_l.add(base + 2) = bl[2] as i8;
                    *out_l.add(base + 3) = bl[3] as i8;
                }
            }
            w += 1;
        }
        nonzero != 0
    }

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
    #[cfg_attr(target_os = "none", link_section = ".iwram")]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn mix_pcm_voice_uncompressed_swar_fast(
        ptr: *const u8,
        wav_size: u32,
        wav_loop_start: u32,
        loops: bool,
        loop_len: u32,
        step: u32,
        ev_r: i32,
        ev_l: i32,
        pos_io: &mut u32,
        fw_io: &mut u32,
        count_io: &mut u32,
        acc_lr: *mut u32,
    ) -> bool {
        let mut pos = *pos_io;
        let mut fw = *fw_io;
        let mut count = *count_io;
        let last_idx = wav_size.saturating_sub(1);

        let total_fw = u64::from(fw) + u64::from(step) * (SAMPLES_PER_VBLANK as u64);
        let total_adv = (total_fw >> 23) as u32;

        if ev_r == 0 && ev_l == 0 && total_adv < count {
            *pos_io = pos + total_adv;
            *fw_io = (total_fw as u32) & 0x007F_FFFF;
            *count_io = count - total_adv;
            return true;
        }

        #[inline(always)]
        fn pack_delta(s0: i32, ev_r: i32, ev_l: i32) -> u32 {
            let vr = (s0 * ev_r) >> 8;
            let vl = (s0 * ev_l) >> 8;
            ((vl << 16) + vr) as u32
        }

        // Fixed-rate (`step == 1 << 23`, `fw == 0`) 32-bit ROM burst fast-path:
        if step == (1u32 << 23) && fw == 0 && count > SAMPLES_PER_VBLANK as u32 {
            let mut i = 0usize;
            let mut p = unsafe { ptr.add(pos as usize) };
            while i < SAMPLES_PER_VBLANK && ((p as usize) & 3) != 0 {
                let s0 = i32::from(unsafe { *p as i8 });
                unsafe {
                    *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(pack_delta(s0, ev_r, ev_l));
                    p = p.add(1);
                }
                i += 1;
            }
            while i + 4 <= SAMPLES_PER_VBLANK {
                let w = unsafe { *(p as *const u32) } as i32;
                let d0 = pack_delta((w << 24) >> 24, ev_r, ev_l);
                let d1 = pack_delta((w << 16) >> 24, ev_r, ev_l);
                let d2 = pack_delta((w << 8) >> 24, ev_r, ev_l);
                let d3 = pack_delta(w >> 24, ev_r, ev_l);
                unsafe {
                    *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(d0);
                    *acc_lr.add(i + 1) = (*acc_lr.add(i + 1)).wrapping_add(d1);
                    *acc_lr.add(i + 2) = (*acc_lr.add(i + 2)).wrapping_add(d2);
                    *acc_lr.add(i + 3) = (*acc_lr.add(i + 3)).wrapping_add(d3);
                    p = p.add(4);
                }
                i += 4;
            }
            while i < SAMPLES_PER_VBLANK {
                let s0 = i32::from(unsafe { *p as i8 });
                unsafe {
                    *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(pack_delta(s0, ev_r, ev_l));
                    p = p.add(1);
                }
                i += 1;
            }
            *pos_io = pos + SAMPLES_PER_VBLANK as u32;
            *fw_io = 0;
            *count_io = count - SAMPLES_PER_VBLANK as u32;
            return true;
        }

        // Branchless pitched interior fast-path using 32-bit aligned ROM word caching:
        if total_adv.saturating_add(1) < count && pos.saturating_add(total_adv) < last_idx {
            let mut p_addr = unsafe { ptr.add(pos as usize) } as usize;
            let mut aligned_addr = p_addr & !3usize;
            let mut rom_word = unsafe { *(aligned_addr as *const u32) };
            let s0 = ((rom_word >> ((p_addr & 3) * 8)) as u8 as i8) as i32;
            let mut delta_lr = pack_delta(s0, ev_r, ev_l);
            let mut i = 0usize;
            while i < SAMPLES_PER_VBLANK {
                unsafe {
                    *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(delta_lr);
                }
                let fw_next = fw.wrapping_add(step);
                let adv = fw_next >> 23;
                fw = fw_next & 0x007F_FFFF;
                if adv != 0 {
                    p_addr = p_addr.wrapping_add(adv as usize);
                    let next_aligned = p_addr & !3usize;
                    if next_aligned != aligned_addr {
                        aligned_addr = next_aligned;
                        rom_word = unsafe { *(aligned_addr as *const u32) };
                    }
                    let sn = ((rom_word >> ((p_addr & 3) * 8)) as u8 as i8) as i32;
                    delta_lr = pack_delta(sn, ev_r, ev_l);
                }
                i += 1;
            }
            *pos_io = pos + total_adv;
            *fw_io = fw;
            *count_io = count - total_adv;
            return true;
        }

        let mut s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
        let mut delta_lr = pack_delta(s0, ev_r, ev_l);
        let mut i = 0usize;
        while i < SAMPLES_PER_VBLANK {
            unsafe {
                *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(delta_lr);
            }
            let fw_next = fw.wrapping_add(step);
            let adv = fw_next >> 23;
            fw = fw_next & 0x007F_FFFF;
            if adv > 0 {
                if adv < count {
                    count -= adv;
                    pos += adv;
                } else if loops {
                    let mut over = adv - count;
                    while over >= loop_len {
                        over -= loop_len;
                    }
                    pos = wav_loop_start + over;
                    count = wav_size - pos;
                } else {
                    *pos_io = pos;
                    *fw_io = fw;
                    *count_io = 0;
                    return false;
                }
                s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
                delta_lr = pack_delta(s0, ev_r, ev_l);
            }
            i += 1;
        }
        *pos_io = pos;
        *fw_io = fw;
        *count_io = count;
        true
    }

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
    #[cfg_attr(target_os = "none", link_section = ".iwram")]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn mix_pcm_voice_dpcm_swar_fast(
        raw_blocks: *const u8,
        num_blocks: u32,
        wav_size: u32,
        wav_loop_start: u32,
        loops: bool,
        is_rev: bool,
        loop_len: u32,
        step: u32,
        ev_r: i32,
        ev_l: i32,
        pos_io: &mut u32,
        fw_io: &mut u32,
        count_io: &mut u32,
        cached_block_io: &mut u32,
        decoded_ptr: *mut i8,
        acc_lr: *mut u32,
    ) -> bool {
        let mut pos = *pos_io;
        let mut fw = *fw_io;
        let mut count = *count_io;
        let cached_blk = *cached_block_io;
        let last_idx = wav_size.saturating_sub(1);

        if !is_rev && ev_r == 0 && ev_l == 0 {
            let total_fw = u64::from(fw) + u64::from(step) * (SAMPLES_PER_VBLANK as u64);
            let total_adv = (total_fw >> 23) as u32;
            if total_adv < count {
                *pos_io = pos + total_adv;
                *fw_io = (total_fw as u32) & 0x007F_FFFF;
                *count_io = count - total_adv;
                return true;
            }
        }

        #[inline(always)]
        fn pack_delta(s0: i32, ev_r: i32, ev_l: i32) -> u32 {
            let vr = (s0 * ev_r) >> 8;
            let vl = (s0 * ev_l) >> 8;
            ((vl << 16) + vr) as u32
        }

        let mut blk_iwram = [[0i8; 64]; 2];
        let mut blk_tags = [u32::MAX; 2];
        let mut blk_hand = 0usize;
        let mut last_slot = 0usize;
        let mut last_dirty = false;
        if (pos >> 6) == cached_blk && cached_blk < num_blocks {
            unsafe {
                core::ptr::copy_nonoverlapping(decoded_ptr, blk_iwram[0].as_mut_ptr(), 64);
            }
            blk_tags[0] = cached_blk;
            blk_hand = 1;
        }

        let max_adv = (step >> 23) + 1;
        let mut i = 0usize;
        while i < SAMPLES_PER_VBLANK {
            let blk0 = pos >> 6;
            let slot = if blk_tags[0] == blk0 {
                0usize
            } else if blk_tags[1] == blk0 {
                1usize
            } else {
                let s = blk_hand & 1;
                blk_hand = s ^ 1;
                blk_tags[s] = blk0;
                unsafe {
                    Self::decode_dpcm_block_a32(
                        raw_blocks,
                        num_blocks,
                        blk0,
                        blk_iwram[s].as_mut_ptr(),
                    );
                }
                last_dirty = true;
                s
            };
            if last_slot != slot {
                last_dirty = true;
                last_slot = slot;
            }
            let blk_ptr = blk_iwram[slot].as_ptr();
            let mut in_blk = (pos & 63) as usize;
            if !is_rev && in_blk < 64 && pos < last_idx && count > max_adv {
                let s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                let mut delta_lr = pack_delta(s0, ev_r, ev_l);
                loop {
                    unsafe {
                        *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(delta_lr);
                    }
                    let fw_next = fw.wrapping_add(step);
                    let adv = fw_next >> 23;
                    fw = fw_next & 0x007F_FFFF;
                    i += 1;
                    if adv != 0 {
                        pos += adv;
                        count -= adv;
                        in_blk += adv as usize;
                        if i >= SAMPLES_PER_VBLANK
                            || in_blk >= 64
                            || pos >= last_idx
                            || count <= max_adv
                        {
                            break;
                        }
                        let sn = i32::from(unsafe { *blk_ptr.add(in_blk) });
                        delta_lr = pack_delta(sn, ev_r, ev_l);
                    } else if i >= SAMPLES_PER_VBLANK {
                        break;
                    }
                }
                if i >= SAMPLES_PER_VBLANK {
                    break;
                }
                if (pos >> 6) != blk0 {
                    continue;
                }
            }

            let s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
            unsafe {
                *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(pack_delta(s0, ev_r, ev_l));
            }
            let fw_next = fw.wrapping_add(step);
            let adv = fw_next >> 23;
            fw = fw_next & 0x007F_FFFF;
            if adv > 0 {
                if adv < count {
                    count -= adv;
                    if is_rev {
                        pos = pos.saturating_sub(adv);
                    } else {
                        pos += adv;
                    }
                } else if loops {
                    let mut over = adv - count;
                    while over >= loop_len {
                        over -= loop_len;
                    }
                    pos = wav_loop_start + over;
                    count = wav_size - pos;
                } else {
                    if last_dirty {
                        unsafe {
                            core::ptr::copy_nonoverlapping(
                                blk_iwram[last_slot].as_ptr(),
                                decoded_ptr,
                                64,
                            );
                        }
                    }
                    *pos_io = pos;
                    *fw_io = fw;
                    *count_io = 0;
                    *cached_block_io = blk_tags[last_slot];
                    return false;
                }
            }
            i += 1;
        }

        if last_dirty {
            unsafe {
                core::ptr::copy_nonoverlapping(blk_iwram[last_slot].as_ptr(), decoded_ptr, 64);
            }
        }
        *pos_io = pos;
        *fw_io = fw;
        *count_io = count;
        *cached_block_io = blk_tags[last_slot];
        true
    }

    #[cfg(not(target_os = "none"))]
    unsafe fn init_reverb_acc_fast(
        reverb: u8,
        cur_r: *const u32,
        cur_l: *const u32,
        next_r: *const u32,
        next_l: *const u32,
        acc_m: *mut i32,
    ) {
        let n_words = core::hint::black_box(SAMPLES_PER_VBLANK / 4);
        if reverb == 0 {
            let mut w = 0usize;
            while w < n_words {
                let base = w * 4;
                unsafe {
                    *acc_m.add(base) = 0;
                    *acc_m.add(base + 1) = 0;
                    *acc_m.add(base + 2) = 0;
                    *acc_m.add(base + 3) = 0;
                }
                w += 1;
            }
            return;
        }
        let rev = i32::from(reverb);
        let mut w = 0usize;
        while w < n_words {
            let cr = unsafe { *cur_r.add(w) } as i32;
            let cl = unsafe { *cur_l.add(w) } as i32;
            let nr = unsafe { *next_r.add(w) } as i32;
            let nl = unsafe { *next_l.add(w) } as i32;
            let base = w * 4;
            let mut k = 0usize;
            while k < 4 {
                let shift = 24 - (k * 8);
                let s = ((cr << shift) >> 24)
                    + ((cl << shift) >> 24)
                    + ((nr << shift) >> 24)
                    + ((nl << shift) >> 24);
                let mut v = (s * rev) >> 9;
                if (v & 0x80) != 0 {
                    v += 1;
                }
                unsafe {
                    *acc_m.add(base + k) = v;
                }
                k += 1;
            }
            w += 1;
        }
    }

    #[cfg(not(target_os = "none"))]
    unsafe fn zero_stereo_acc_fast(acc_r: *mut i32, acc_l: *mut i32) {
        let n_samples = core::hint::black_box(SAMPLES_PER_VBLANK);
        let mut i = 0usize;
        while i < n_samples {
            unsafe {
                *acc_r.add(i) = 0;
                *acc_r.add(i + 1) = 0;
                *acc_r.add(i + 2) = 0;
                *acc_r.add(i + 3) = 0;
                *acc_l.add(i) = 0;
                *acc_l.add(i + 1) = 0;
                *acc_l.add(i + 2) = 0;
                *acc_l.add(i + 3) = 0;
            }
            i += 4;
        }
    }

    /// Host fast-path to fold `acc_mono` + optional stereo `(acc_r, acc_l)`, clamp `224`
    /// samples to `-128..=127`, write `out_right`/`out_left` + reverb ring, and report non-silence.
    #[cfg(not(target_os = "none"))]
    unsafe fn clamp_and_store_reverb_fast(
        acc_m: *const i32,
        acc_r: *const i32,
        acc_l: *const i32,
        has_stereo: bool,
        out_r: *mut i8,
        out_l: *mut i8,
        rev_r: *mut u32,
        rev_l: *mut u32,
    ) -> bool {
        let n_words = core::hint::black_box(SAMPLES_PER_VBLANK / 4);
        let out_aligned = ((out_r as usize | out_l as usize) & 3) == 0;
        let mut nonzero = 0u32;
        if !has_stereo {
            let mut w = 0usize;
            while w < n_words {
                let base = w * 4;
                let mut pack = 0u32;
                let mut k = 0usize;
                while k < 4 {
                    let mut m = unsafe { *acc_m.add(base + k) };
                    if m > 127 {
                        m = 127;
                    } else if m < -128 {
                        m = -128;
                    }
                    pack |= ((m as i8 as u8) as u32) << (k * 8);
                    k += 1;
                }
                nonzero |= pack;
                unsafe {
                    *rev_r.add(w) = pack;
                    *rev_l.add(w) = pack;
                    if out_aligned {
                        *(out_r as *mut u32).add(w) = pack;
                        *(out_l as *mut u32).add(w) = pack;
                    } else {
                        let bytes = pack.to_le_bytes();
                        *out_r.add(base) = bytes[0] as i8;
                        *out_r.add(base + 1) = bytes[1] as i8;
                        *out_r.add(base + 2) = bytes[2] as i8;
                        *out_r.add(base + 3) = bytes[3] as i8;
                        *out_l.add(base) = bytes[0] as i8;
                        *out_l.add(base + 1) = bytes[1] as i8;
                        *out_l.add(base + 2) = bytes[2] as i8;
                        *out_l.add(base + 3) = bytes[3] as i8;
                    }
                }
                w += 1;
            }
            return nonzero != 0;
        }
        let mut w = 0usize;
        while w < n_words {
            let base = w * 4;
            let mut pack_r = 0u32;
            let mut pack_l = 0u32;
            let mut k = 0usize;
            while k < 4 {
                let m = unsafe { *acc_m.add(base + k) };
                let mut r = m + unsafe { *acc_r.add(base + k) };
                if r > 127 {
                    r = 127;
                } else if r < -128 {
                    r = -128;
                }
                let mut l = m + unsafe { *acc_l.add(base + k) };
                if l > 127 {
                    l = 127;
                } else if l < -128 {
                    l = -128;
                }
                pack_r |= ((r as i8 as u8) as u32) << (k * 8);
                pack_l |= ((l as i8 as u8) as u32) << (k * 8);
                k += 1;
            }
            nonzero |= pack_r | pack_l;
            unsafe {
                *rev_r.add(w) = pack_r;
                *rev_l.add(w) = pack_l;
                if out_aligned {
                    *(out_r as *mut u32).add(w) = pack_r;
                    *(out_l as *mut u32).add(w) = pack_l;
                } else {
                    let br = pack_r.to_le_bytes();
                    let bl = pack_l.to_le_bytes();
                    *out_r.add(base) = br[0] as i8;
                    *out_r.add(base + 1) = br[1] as i8;
                    *out_r.add(base + 2) = br[2] as i8;
                    *out_r.add(base + 3) = br[3] as i8;
                    *out_l.add(base) = bl[0] as i8;
                    *out_l.add(base + 1) = bl[1] as i8;
                    *out_l.add(base + 2) = bl[2] as i8;
                    *out_l.add(base + 3) = bl[3] as i8;
                }
            }
            w += 1;
        }
        nonzero != 0
    }

    #[cfg(not(target_os = "none"))]
    #[allow(clippy::too_many_arguments)]
    fn mix_pcm_voice_uncompressed_fast(
        ptr: *const u8,
        wav_size: u32,
        wav_loop_start: u32,
        loops: bool,
        loop_len: u32,
        step: u32,
        ev_r: i32,
        ev_l: i32,
        pos_io: &mut u32,
        fw_io: &mut u32,
        count_io: &mut u32,
        acc_r: *mut i32,
        acc_l: *mut i32,
    ) -> bool {
        let n_samples = core::hint::black_box(SAMPLES_PER_VBLANK);
        let mut pos = *pos_io;
        let mut fw = *fw_io;
        let mut count = *count_io;
        let last_idx = wav_size.saturating_sub(1);
        let mono = acc_l.is_null();

        let total_fw = u64::from(fw) + u64::from(step) * (SAMPLES_PER_VBLANK as u64);
        let total_adv = (total_fw >> 23) as u32;

        // Silent envelope fast-skip (exact phase & count advance in O(1), zero ROM reads):
        if ev_r == 0 && ev_l == 0 && total_adv < count {
            *pos_io = pos + total_adv;
            *fw_io = (total_fw as u32) & 0x007F_FFFF;
            *count_io = count - total_adv;
            return true;
        }

        // Fixed-rate (`step == 1 << 23`, `fw == 0`) fast-path: zero interpolation math!
        if step == (1u32 << 23) && fw == 0 {
            if count > SAMPLES_PER_VBLANK as u32 {
                let mut i = 0usize;
                let mut p = unsafe { ptr.add(pos as usize) };
                while i < n_samples && ((p as usize) & 3) != 0 {
                    let s0 = i32::from(unsafe { *p as i8 });
                    unsafe {
                        *acc_r.add(i) += (s0 * ev_r) >> 8;
                        if !mono {
                            *acc_l.add(i) += (s0 * ev_l) >> 8;
                        }
                        p = p.add(1);
                    }
                    i += 1;
                }
                while i + 4 <= n_samples {
                    let w = unsafe { *(p as *const u32) } as i32;
                    let s0 = (w << 24) >> 24;
                    let s1 = (w << 16) >> 24;
                    let s2 = (w << 8) >> 24;
                    let s3 = w >> 24;
                    unsafe {
                        *acc_r.add(i) += (s0 * ev_r) >> 8;
                        *acc_r.add(i + 1) += (s1 * ev_r) >> 8;
                        *acc_r.add(i + 2) += (s2 * ev_r) >> 8;
                        *acc_r.add(i + 3) += (s3 * ev_r) >> 8;
                        if !mono {
                            *acc_l.add(i) += (s0 * ev_l) >> 8;
                            *acc_l.add(i + 1) += (s1 * ev_l) >> 8;
                            *acc_l.add(i + 2) += (s2 * ev_l) >> 8;
                            *acc_l.add(i + 3) += (s3 * ev_l) >> 8;
                        }
                        p = p.add(4);
                    }
                    i += 4;
                }
                while i < n_samples {
                    let s0 = i32::from(unsafe { *p as i8 });
                    unsafe {
                        *acc_r.add(i) += (s0 * ev_r) >> 8;
                        if !mono {
                            *acc_l.add(i) += (s0 * ev_l) >> 8;
                        }
                        p = p.add(1);
                    }
                    i += 1;
                }
                *pos_io = pos + SAMPLES_PER_VBLANK as u32;
                *fw_io = 0;
                *count_io = count - SAMPLES_PER_VBLANK as u32;
                return true;
            }

            let mut i = 0usize;
            while i < n_samples {
                let s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
                unsafe {
                    *acc_r.add(i) += (s0 * ev_r) >> 8;
                    if !mono {
                        *acc_l.add(i) += (s0 * ev_l) >> 8;
                    }
                }
                if count > 1 {
                    count -= 1;
                    pos += 1;
                } else if loops {
                    pos = wav_loop_start;
                    count = wav_size - pos;
                } else {
                    *pos_io = pos;
                    *fw_io = 0;
                    *count_io = 0;
                    return false;
                }
                i += 1;
            }
            *pos_io = pos;
            *fw_io = 0;
            *count_io = count;
            return true;
        }

        // Branchless pitched interior fast-path (no loop wrap or end within 224 samples):
        if total_adv.saturating_add(1) < count && pos.saturating_add(total_adv) < last_idx {
            let mut p = unsafe { ptr.add(pos as usize) };
            #[cfg(target_os = "none")]
            {
                let mut s0 = i32::from(unsafe { *p as i8 });
                let mut val_r = (s0 * ev_r) >> 8;
                let mut val_l = if mono { 0 } else { (s0 * ev_l) >> 8 };
                let mut i = 0usize;
                if mono {
                    while i < n_samples {
                        unsafe {
                            *acc_r.add(i) += val_r;
                        }
                        let fw_next = fw.wrapping_add(step);
                        let adv = fw_next >> 23;
                        fw = fw_next & 0x007F_FFFF;
                        if adv != 0 {
                            p = unsafe { p.add(adv as usize) };
                            s0 = i32::from(unsafe { *p as i8 });
                            val_r = (s0 * ev_r) >> 8;
                        }
                        i += 1;
                    }
                } else {
                    while i < n_samples {
                        unsafe {
                            *acc_r.add(i) += val_r;
                            *acc_l.add(i) += val_l;
                        }
                        let fw_next = fw.wrapping_add(step);
                        let adv = fw_next >> 23;
                        fw = fw_next & 0x007F_FFFF;
                        if adv != 0 {
                            p = unsafe { p.add(adv as usize) };
                            s0 = i32::from(unsafe { *p as i8 });
                            val_r = (s0 * ev_r) >> 8;
                            val_l = (s0 * ev_l) >> 8;
                        }
                        i += 1;
                    }
                }
            }
            #[cfg(not(target_os = "none"))]
            {
                let mut s0 = i32::from(unsafe { *p as i8 });
                let mut s1 = i32::from(unsafe { *p.add(1) as i8 });
                let mut delta = s1 - s0;
                let mut i = 0usize;
                if mono {
                    while i < n_samples {
                        let interp = s0 + ((delta * (fw as i32)) >> 23);
                        unsafe {
                            *acc_r.add(i) += (interp * ev_r) >> 8;
                        }
                        let fw_next = fw.wrapping_add(step);
                        let adv = fw_next >> 23;
                        fw = fw_next & 0x007F_FFFF;
                        if adv != 0 {
                            if adv == 1 {
                                s0 = s1;
                                p = unsafe { p.add(1) };
                                s1 = i32::from(unsafe { *p.add(1) as i8 });
                            } else {
                                p = unsafe { p.add(adv as usize) };
                                s0 = i32::from(unsafe { *p as i8 });
                                s1 = i32::from(unsafe { *p.add(1) as i8 });
                            }
                            delta = s1 - s0;
                        }
                        i += 1;
                    }
                } else {
                    while i < n_samples {
                        let interp = s0 + ((delta * (fw as i32)) >> 23);
                        unsafe {
                            *acc_r.add(i) += (interp * ev_r) >> 8;
                            *acc_l.add(i) += (interp * ev_l) >> 8;
                        }
                        let fw_next = fw.wrapping_add(step);
                        let adv = fw_next >> 23;
                        fw = fw_next & 0x007F_FFFF;
                        if adv != 0 {
                            if adv == 1 {
                                s0 = s1;
                                p = unsafe { p.add(1) };
                                s1 = i32::from(unsafe { *p.add(1) as i8 });
                            } else {
                                p = unsafe { p.add(adv as usize) };
                                s0 = i32::from(unsafe { *p as i8 });
                                s1 = i32::from(unsafe { *p.add(1) as i8 });
                            }
                            delta = s1 - s0;
                        }
                        i += 1;
                    }
                }
            }
            *pos_io = pos + total_adv;
            *fw_io = fw;
            *count_io = count - total_adv;
            return true;
        }

        #[cfg(target_os = "none")]
        {
            let mut s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
            let mut val_r = (s0 * ev_r) >> 8;
            let mut val_l = if mono { 0 } else { (s0 * ev_l) >> 8 };
            let mut i = 0usize;
            while i < n_samples {
                unsafe {
                    *acc_r.add(i) += val_r;
                    if !mono {
                        *acc_l.add(i) += val_l;
                    }
                }
                let fw_next = fw.wrapping_add(step);
                let adv = fw_next >> 23;
                fw = fw_next & 0x007F_FFFF;
                if adv > 0 {
                    if adv < count {
                        count -= adv;
                        pos += adv;
                    } else if loops {
                        let mut over = adv - count;
                        if over >= loop_len {
                            over -= loop_len;
                            while over >= loop_len {
                                over -= core::hint::black_box(loop_len);
                            }
                        }
                        pos = wav_loop_start + over;
                        count = wav_size - pos;
                    } else {
                        *pos_io = pos;
                        *fw_io = fw;
                        *count_io = 0;
                        return false;
                    }
                    s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
                    val_r = (s0 * ev_r) >> 8;
                    if !mono {
                        val_l = (s0 * ev_l) >> 8;
                    }
                }
                i += 1;
            }
            *pos_io = pos;
            *fw_io = fw;
            *count_io = count;
            return true;
        }

        #[cfg(not(target_os = "none"))]
        {
            let mut i = 0usize;
            while i < n_samples {
                let s0 = i32::from(unsafe { *ptr.add(pos as usize) as i8 });
                let next_pos = if pos < last_idx {
                    pos + 1
                } else if loops {
                    wav_loop_start
                } else {
                    pos
                };
                let s1 = i32::from(unsafe { *ptr.add(next_pos as usize) as i8 });
                let interp = s0 + (((s1 - s0) * (fw as i32)) >> 23);

                unsafe {
                    *acc_r.add(i) += (interp * ev_r) >> 8;
                    if !mono {
                        *acc_l.add(i) += (interp * ev_l) >> 8;
                    }
                }

                let fw_next = fw.wrapping_add(step);
                let adv = fw_next >> 23;
                fw = fw_next & 0x007F_FFFF;
                if adv > 0 {
                    if adv < count {
                        count -= adv;
                        pos += adv;
                    } else if loops {
                        let mut over = adv - count;
                        if over >= loop_len {
                            over -= loop_len;
                            while over >= loop_len {
                                over -= core::hint::black_box(loop_len);
                            }
                        }
                        pos = wav_loop_start + over;
                        count = wav_size - pos;
                    } else {
                        *pos_io = pos;
                        *fw_io = fw;
                        *count_io = 0;
                        return false;
                    }
                }
                i += 1;
            }
            *pos_io = pos;
            *fw_io = fw;
            *count_io = count;
            true
        }
    }

    /// Decode one 33-byte Sappy DPCM block (`64` samples) in IWRAM A32 using stack-resident LUT.
    #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
    #[cfg_attr(target_os = "none", link_section = ".iwram")]
    #[inline(never)]
    unsafe fn decode_dpcm_block_a32(raw_blocks: *const u8, num_blocks: u32, block_idx: u32, dst: *mut i8) {
        if block_idx >= num_blocks {
            let mut k = 0usize;
            while k < 64 {
                unsafe {
                    *dst.add(k) = 0;
                }
                k += 1;
            }
            return;
        }
        let lut: [i8; 16] = [
            0, 1, 4, 9, 16, 25, 36, 49, -64, -49, -36, -25, -16, -9, -4, -1,
        ];
        let lut_ptr = lut.as_ptr();
        let raw = unsafe { raw_blocks.add((block_idx as usize) * 33) };
        let mut pcm = unsafe { *raw as i8 };
        unsafe {
            *dst = pcm;
            let b1 = *raw.add(1);
            pcm = pcm.wrapping_add(*lut_ptr.add((b1 & 0x0F) as usize));
            *dst.add(1) = pcm;
        }
        let mut bi = 2usize;
        let mut out_i = 2usize;
        while bi < 33 {
            unsafe {
                let b = *raw.add(bi);
                pcm = pcm.wrapping_add(*lut_ptr.add((b >> 4) as usize));
                *dst.add(out_i) = pcm;
                pcm = pcm.wrapping_add(*lut_ptr.add((b & 0x0F) as usize));
                *dst.add(out_i + 1) = pcm;
            }
            bi += 1;
            out_i += 2;
        }
    }

    #[cfg(not(target_os = "none"))]
    #[allow(clippy::too_many_arguments)]
    unsafe fn mix_pcm_voice_dpcm_fast(
        raw_blocks: *const u8,
        num_blocks: u32,
        wav_size: u32,
        wav_loop_start: u32,
        loops: bool,
        is_rev: bool,
        loop_len: u32,
        step: u32,
        ev_r: i32,
        ev_l: i32,
        pos_io: &mut u32,
        fw_io: &mut u32,
        count_io: &mut u32,
        cached_block_io: &mut u32,
        decoded_ptr: *mut i8,
        acc_r: *mut i32,
        acc_l: *mut i32,
    ) -> bool {
        let mut pos = *pos_io;
        let mut fw = *fw_io;
        let mut count = *count_io;
        let mut cached_blk = *cached_block_io;
        let last_idx = wav_size.saturating_sub(1);
        let mono = acc_l.is_null();

        if !is_rev && ev_r == 0 && ev_l == 0 {
            let total_fw = u64::from(fw) + u64::from(step) * (SAMPLES_PER_VBLANK as u64);
            let total_adv = (total_fw >> 23) as u32;
            if total_adv < count {
                *pos_io = pos + total_adv;
                *fw_io = (total_fw as u32) & 0x007F_FFFF;
                *count_io = count - total_adv;
                return true;
            }
        }

        let mut blk_iwram = [0i8; 64];
        let blk_ptr = blk_iwram.as_mut_ptr();
        let mut blk_dirty = false;
        if (pos >> 6) == cached_blk && cached_blk < num_blocks {
            let mut k = 0usize;
            while k < 64 {
                unsafe {
                    *blk_ptr.add(k) = *decoded_ptr.add(k);
                    *blk_ptr.add(k + 1) = *decoded_ptr.add(k + 1);
                    *blk_ptr.add(k + 2) = *decoded_ptr.add(k + 2);
                    *blk_ptr.add(k + 3) = *decoded_ptr.add(k + 3);
                }
                k += 4;
            }
        } else {
            cached_blk = u32::MAX;
        }

        let n_samples = core::hint::black_box(SAMPLES_PER_VBLANK);
        let max_adv = (step >> 23) + 1;
        let mut i = 0usize;
        while i < n_samples {
            let blk0 = pos >> 6;
            if blk0 != cached_blk {
                cached_blk = blk0;
                blk_dirty = true;
                unsafe {
                    Self::decode_dpcm_block_a32(raw_blocks, num_blocks, blk0, blk_ptr);
                }
            }
            let mut in_blk = (pos & 63) as usize;

            // Tight zero-branch forward DPCM inner burst within the IWRAM-resident 64-sample block:
            let blk_limit = if cfg!(target_os = "none") { 64 } else { 63 };
            if !is_rev && in_blk < blk_limit && pos < last_idx && count > max_adv {
                #[cfg(target_os = "none")]
                {
                    let mut s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                    let mut val_r = (s0 * ev_r) >> 8;
                    if mono {
                        loop {
                            unsafe {
                                *acc_r.add(i) += val_r;
                            }
                            let fw_next = fw.wrapping_add(step);
                            let adv = fw_next >> 23;
                            fw = fw_next & 0x007F_FFFF;
                            i += 1;
                            if adv != 0 {
                                pos += adv;
                                count -= adv;
                                in_blk += adv as usize;
                                if i >= n_samples
                                    || in_blk >= 64
                                    || pos >= last_idx
                                    || count <= max_adv
                                {
                                    break;
                                }
                                s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                                val_r = (s0 * ev_r) >> 8;
                            } else if i >= n_samples {
                                break;
                            }
                        }
                    } else {
                        let mut val_l = (s0 * ev_l) >> 8;
                        loop {
                            unsafe {
                                *acc_r.add(i) += val_r;
                                *acc_l.add(i) += val_l;
                            }
                            let fw_next = fw.wrapping_add(step);
                            let adv = fw_next >> 23;
                            fw = fw_next & 0x007F_FFFF;
                            i += 1;
                            if adv != 0 {
                                pos += adv;
                                count -= adv;
                                in_blk += adv as usize;
                                if i >= n_samples
                                    || in_blk >= 64
                                    || pos >= last_idx
                                    || count <= max_adv
                                {
                                    break;
                                }
                                s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                                val_r = (s0 * ev_r) >> 8;
                                val_l = (s0 * ev_l) >> 8;
                            } else if i >= n_samples {
                                break;
                            }
                        }
                    }
                }
                #[cfg(not(target_os = "none"))]
                {
                    let mut s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                    let mut s1 = i32::from(unsafe { *blk_ptr.add(in_blk + 1) });
                    let mut delta = s1 - s0;
                    loop {
                        let interp = s0 + ((delta * (fw as i32)) >> 23);
                        unsafe {
                            *acc_r.add(i) += (interp * ev_r) >> 8;
                            if !mono {
                                *acc_l.add(i) += (interp * ev_l) >> 8;
                            }
                        }
                        let fw_next = fw.wrapping_add(step);
                        let adv = fw_next >> 23;
                        fw = fw_next & 0x007F_FFFF;
                        i += 1;
                        if adv != 0 {
                            pos += adv;
                            count -= adv;
                            in_blk += adv as usize;
                            if i >= n_samples
                                || in_blk >= 63
                                || pos >= last_idx
                                || count <= max_adv
                            {
                                break;
                            }
                            if adv == 1 {
                                s0 = s1;
                                s1 = i32::from(unsafe { *blk_ptr.add(in_blk + 1) });
                            } else {
                                s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });
                                s1 = i32::from(unsafe { *blk_ptr.add(in_blk + 1) });
                            }
                            delta = s1 - s0;
                        } else if i >= n_samples {
                            break;
                        }
                    }
                }
                if i >= n_samples {
                    break;
                }
                if (pos >> 6) != cached_blk {
                    continue;
                }
            }

            let s0 = i32::from(unsafe { *blk_ptr.add(in_blk) });

            #[cfg(target_os = "none")]
            let interp = s0;
            #[cfg(not(target_os = "none"))]
            let interp = {
                // 63/64 forward samples take the zero-branch same-block `s1` load!
                let s1 = if !is_rev && in_blk < 63 && pos < last_idx {
                    i32::from(unsafe { *blk_ptr.add(in_blk + 1) })
                } else {
                    let next_pos = if is_rev {
                        pos.saturating_sub(1)
                    } else if pos < last_idx {
                        pos + 1
                    } else if loops {
                        wav_loop_start
                    } else {
                        pos
                    };
                    let blk1 = next_pos >> 6;
                    if blk1 != cached_blk {
                        cached_blk = blk1;
                        blk_dirty = true;
                        unsafe {
                            Self::decode_dpcm_block_a32(raw_blocks, num_blocks, blk1, blk_ptr);
                        }
                    }
                    i32::from(unsafe { *blk_ptr.add((next_pos & 63) as usize) })
                };
                s0 + (((s1 - s0) * (fw as i32)) >> 23)
            };
            unsafe {
                *acc_r.add(i) += (interp * ev_r) >> 8;
                if !mono {
                    *acc_l.add(i) += (interp * ev_l) >> 8;
                }
            }

            let fw_next = fw.wrapping_add(step);
            let adv = fw_next >> 23;
            fw = fw_next & 0x007F_FFFF;
            if adv > 0 {
                if adv < count {
                    count -= adv;
                    if is_rev {
                        pos = pos.saturating_sub(adv);
                    } else {
                        pos += adv;
                    }
                } else if loops {
                    let mut over = adv - count;
                    if over >= loop_len {
                        over -= loop_len;
                        while over >= loop_len {
                            over -= core::hint::black_box(loop_len);
                        }
                    }
                    pos = wav_loop_start + over;
                    count = wav_size - pos;
                } else {
                    if blk_dirty {
                        let mut k = 0usize;
                        while k < 64 {
                            unsafe {
                                *decoded_ptr.add(k) = *blk_ptr.add(k);
                                *decoded_ptr.add(k + 1) = *blk_ptr.add(k + 1);
                                *decoded_ptr.add(k + 2) = *blk_ptr.add(k + 2);
                                *decoded_ptr.add(k + 3) = *blk_ptr.add(k + 3);
                            }
                            k += 4;
                        }
                    }
                    *pos_io = pos;
                    *fw_io = fw;
                    *count_io = 0;
                    *cached_block_io = cached_blk;
                    return false;
                }
            }
            i += 1;
        }

        if blk_dirty {
            let mut k = 0usize;
            while k < 64 {
                unsafe {
                    *decoded_ptr.add(k) = *blk_ptr.add(k);
                    *decoded_ptr.add(k + 1) = *blk_ptr.add(k + 1);
                    *decoded_ptr.add(k + 2) = *blk_ptr.add(k + 2);
                    *decoded_ptr.add(k + 3) = *blk_ptr.add(k + 3);
                }
                k += 4;
            }
        }
        *pos_io = pos;
        *fw_io = fw;
        *count_io = count;
        *cached_block_io = cached_blk;
        true
    }

    #[inline]
    fn sample_at_wave(bank: &SoundBank<'_>, ch: &mut SoundChannel, wav_type: u16, pos: u32) -> i8 {
        if wav_type == 0 {
            return bank.i8_at(ch.wav.wrapping_add(16).wrapping_add(pos));
        }
        // Compressed DPCM (`64` samples per `33`-byte block, `src/m4a_1.s` `SoundMainRAM_Unk2`):
        let block_idx = pos >> 6;
        if ch.cached_dpcm_block != block_idx {
            ch.cached_dpcm_block = block_idx;
            let block_addr = ch.wav.wrapping_add(16).wrapping_add(block_idx * 33);
            if let Some(raw) = bank.slice_at(block_addr, 33) {
                let mut pcm = raw[0] as i8;
                ch.decoded_dpcm[0] = pcm;
                pcm = pcm.wrapping_add(DELTA_ENCODING_TABLE[usize::from(raw[1] & 0x0F)]);
                ch.decoded_dpcm[1] = pcm;
                let mut out_i = 2usize;
                for &b in &raw[2..33] {
                    pcm = pcm.wrapping_add(DELTA_ENCODING_TABLE[usize::from(b >> 4)]);
                    ch.decoded_dpcm[out_i] = pcm;
                    pcm = pcm.wrapping_add(DELTA_ENCODING_TABLE[usize::from(b & 0x0F)]);
                    ch.decoded_dpcm[out_i + 1] = pcm;
                    out_i += 2;
                }
            } else {
                ch.decoded_dpcm = [0; 64];
            }
        }
        ch.decoded_dpcm[usize::from((pos & 63) as u8)]
    }

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    fn mix_directsound_swar(&mut self, acc_lr: *mut u32) {
        let cur = self.reverb_cursor;
        let next = (cur + 1) % REVERB_RING_FRAMES;
        unsafe {
            Self::init_reverb_acc_swar_fast(
                self.reverb,
                self.reverb_right[cur].0.as_ptr() as *const u32,
                self.reverb_left[cur].0.as_ptr() as *const u32,
                self.reverb_right[next].0.as_ptr() as *const u32,
                self.reverb_left[next].0.as_ptr() as *const u32,
                acc_lr,
            );
        }

        let master_scale = u32::from(self.master_volume) + 1;
        let max_ch = usize::from(self.max_chans);

        for ch_idx in 0..max_ch {
            let ch = &mut self.chans[ch_idx];
            let mut sf = ch.status_flags;
            if (sf & SOUND_CHANNEL_SF_ON) == 0 {
                continue;
            }
            let wav_size = self.bank.u32_at(ch.wav + 12);
            if wav_size == 0 {
                ch.status_flags = 0;
                ch.owner = None;
                continue;
            }
            let wav_flags = self.bank.u8_at(ch.wav + 3);
            let wav_loop_start = self.bank.u32_at(ch.wav + 8).min(wav_size.saturating_sub(1));
            let wav_type = self.bank.u16_at(ch.wav);
            let is_rev = (ch.ty & TONEDATA_TYPE_REV) != 0;

            let mut env: u32;
            if (sf & SOUND_CHANNEL_SF_START) != 0 {
                if (sf & SOUND_CHANNEL_SF_STOP) != 0 {
                    ch.status_flags = 0;
                    ch.owner = None;
                    continue;
                }
                sf = SOUND_CHANNEL_SF_ENV_ATTACK;
                if (wav_flags & WAVE_DATA_FLAG_LOOP) != 0 && !is_rev {
                    sf |= SOUND_CHANNEL_SF_LOOP;
                }
                let init_off = ch.count.min(wav_size.saturating_sub(1));
                ch.sample_pos = if is_rev {
                    wav_size - 1 - init_off
                } else {
                    init_off
                };
                ch.count = wav_size - init_off;
                ch.fw = 0;
                ch.cached_dpcm_block = u32::MAX;
                env = u32::from(ch.attack);
                if env >= 0xFF {
                    env = 0xFF;
                    sf -= 1; // DECAY
                }
            } else {
                env = u32::from(ch.envelope_volume);
                if (sf & SOUND_CHANNEL_SF_IEC) != 0 {
                    if ch.pseudo_echo_length <= 1 {
                        ch.status_flags = 0;
                        ch.owner = None;
                        continue;
                    }
                    ch.pseudo_echo_length -= 1;
                } else if (sf & SOUND_CHANNEL_SF_STOP) != 0 {
                    env = (env * u32::from(ch.release)) >> 8;
                    if env <= u32::from(ch.pseudo_echo_volume) {
                        env = u32::from(ch.pseudo_echo_volume);
                        if env == 0 {
                            ch.status_flags = 0;
                            ch.owner = None;
                            continue;
                        }
                        sf |= SOUND_CHANNEL_SF_IEC;
                    }
                } else {
                    let phase = sf & SOUND_CHANNEL_SF_ENV;
                    if phase == SOUND_CHANNEL_SF_ENV_DECAY {
                        env = (env * u32::from(ch.decay)) >> 8;
                        if env <= u32::from(ch.sustain) {
                            env = u32::from(ch.sustain);
                            if env == 0 {
                                env = u32::from(ch.pseudo_echo_volume);
                                if env == 0 {
                                    ch.status_flags = 0;
                                    ch.owner = None;
                                    continue;
                                }
                                sf |= SOUND_CHANNEL_SF_IEC;
                            } else {
                                sf -= 1; // SUSTAIN
                            }
                        }
                    } else if phase == SOUND_CHANNEL_SF_ENV_ATTACK {
                        env += u32::from(ch.attack);
                        if env >= 0xFF {
                            env = 0xFF;
                            sf -= 1; // DECAY
                        }
                    }
                }
            }

            ch.status_flags = sf;
            ch.envelope_volume = env as u8;
            let scaled_env = (master_scale * env) >> 4;
            let ev_r = ((u32::from(ch.right_volume) * scaled_env) >> 8) as i32;
            let ev_l = ((u32::from(ch.left_volume) * scaled_env) >> 8) as i32;
            ch.envelope_volume_right = ev_r as u8;
            ch.envelope_volume_left = ev_l as u8;

            let step = if (ch.ty & TONEDATA_TYPE_FIX) != 0 && wav_type == 0 && !is_rev {
                1u32 << 23
            } else {
                DIV_FREQ_13379.saturating_mul(ch.frequency)
            };
            let loops = (sf & SOUND_CHANNEL_SF_LOOP) != 0;
            let loop_len = wav_size.saturating_sub(wav_loop_start).max(1);

            if wav_type == 0 && !is_rev {
                if let Some(pcm_slice) =
                    self.bank.slice_at(ch.wav.wrapping_add(16), wav_size as usize)
                {
                    let mut pos = ch.sample_pos.min(wav_size.saturating_sub(1));
                    let mut fw = ch.fw;
                    let mut count = ch.count;
                    let alive = Self::mix_pcm_voice_uncompressed_swar_fast(
                        pcm_slice.as_ptr(),
                        wav_size,
                        wav_loop_start,
                        loops,
                        loop_len,
                        step,
                        ev_r,
                        ev_l,
                        &mut pos,
                        &mut fw,
                        &mut count,
                        acc_lr,
                    );
                    ch.sample_pos = pos;
                    ch.fw = fw;
                    ch.count = count;
                    if !alive {
                        ch.status_flags = 0;
                        ch.owner = None;
                    }
                    continue;
                }
            } else if wav_type != 0 {
                let num_blocks = (wav_size.saturating_add(63)) >> 6;
                if let Some(raw_slice) =
                    self.bank.slice_at(ch.wav.wrapping_add(16), (num_blocks as usize) * 33)
                {
                    let mut pos = ch.sample_pos.min(wav_size.saturating_sub(1));
                    let mut fw = ch.fw;
                    let mut count = ch.count;
                    let mut cached_blk = ch.cached_dpcm_block;
                    let alive = unsafe {
                        Self::mix_pcm_voice_dpcm_swar_fast(
                            raw_slice.as_ptr(),
                            num_blocks,
                            wav_size,
                            wav_loop_start,
                            loops,
                            is_rev,
                            loop_len,
                            step,
                            ev_r,
                            ev_l,
                            &mut pos,
                            &mut fw,
                            &mut count,
                            &mut cached_blk,
                            ch.decoded_dpcm.as_mut_ptr(),
                            acc_lr,
                        )
                    };
                    ch.sample_pos = pos;
                    ch.fw = fw;
                    ch.count = count;
                    ch.cached_dpcm_block = cached_blk;
                    if !alive {
                        ch.status_flags = 0;
                        ch.owner = None;
                    }
                    continue;
                }
            }

            for i in 0..SAMPLES_PER_VBLANK {
                let s0 = i32::from(Self::sample_at_wave(&self.bank, ch, wav_type, ch.sample_pos));
                let vr = (s0 * ev_r) >> 8;
                let vl = (s0 * ev_l) >> 8;
                let delta_lr = ((vl << 16) + vr) as u32;
                unsafe {
                    *acc_lr.add(i) = (*acc_lr.add(i)).wrapping_add(delta_lr);
                }
                let fw_next = ch.fw.wrapping_add(step);
                let adv = fw_next >> 23;
                ch.fw = fw_next & 0x007F_FFFF;
                if adv > 0 {
                    if adv < ch.count {
                        ch.count -= adv;
                        if is_rev {
                            ch.sample_pos = ch.sample_pos.saturating_sub(adv);
                        } else {
                            ch.sample_pos += adv;
                        }
                    } else if loops {
                        let over = (adv - ch.count) % loop_len;
                        ch.sample_pos = wav_loop_start + over;
                        ch.count = wav_size - ch.sample_pos;
                    } else {
                        ch.status_flags = 0;
                        ch.owner = None;
                        break;
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "none"))]
    fn mix_directsound(
        &mut self,
        acc_mono: *mut i32,
        acc_right: *mut i32,
        acc_left: *mut i32,
    ) -> bool {
        let cur = self.reverb_cursor;
        let next = (cur + 1) % REVERB_RING_FRAMES;
        unsafe {
            Self::init_reverb_acc_fast(
                self.reverb,
                self.reverb_right[cur].0.as_ptr() as *const u32,
                self.reverb_left[cur].0.as_ptr() as *const u32,
                self.reverb_right[next].0.as_ptr() as *const u32,
                self.reverb_left[next].0.as_ptr() as *const u32,
                acc_mono,
            );
        }

        let mut has_stereo = false;
        let master_scale = u32::from(self.master_volume) + 1;
        let max_ch = usize::from(self.max_chans);

        for ch_idx in 0..max_ch {
            let ch = &mut self.chans[ch_idx];
            let mut sf = ch.status_flags;
            if (sf & SOUND_CHANNEL_SF_ON) == 0 {
                continue;
            }
            let wav_size = self.bank.u32_at(ch.wav + 12);
            if wav_size == 0 {
                ch.status_flags = 0;
                ch.owner = None;
                continue;
            }
            let wav_flags = self.bank.u8_at(ch.wav + 3);
            let wav_loop_start = self.bank.u32_at(ch.wav + 8).min(wav_size.saturating_sub(1));
            let wav_type = self.bank.u16_at(ch.wav);
            let is_rev = (ch.ty & TONEDATA_TYPE_REV) != 0;

            let mut env: u32;
            if (sf & SOUND_CHANNEL_SF_START) != 0 {
                if (sf & SOUND_CHANNEL_SF_STOP) != 0 {
                    ch.status_flags = 0;
                    ch.owner = None;
                    continue;
                }
                sf = SOUND_CHANNEL_SF_ENV_ATTACK;
                if (wav_flags & WAVE_DATA_FLAG_LOOP) != 0 && !is_rev {
                    sf |= SOUND_CHANNEL_SF_LOOP;
                }
                let init_off = ch.count.min(wav_size.saturating_sub(1));
                ch.sample_pos = if is_rev {
                    wav_size - 1 - init_off
                } else {
                    init_off
                };
                ch.count = wav_size - init_off;
                ch.fw = 0;
                ch.cached_dpcm_block = u32::MAX;
                env = u32::from(ch.attack);
                if env >= 0xFF {
                    env = 0xFF;
                    sf -= 1; // DECAY
                }
            } else {
                env = u32::from(ch.envelope_volume);
                if (sf & SOUND_CHANNEL_SF_IEC) != 0 {
                    if ch.pseudo_echo_length <= 1 {
                        ch.status_flags = 0;
                        ch.owner = None;
                        continue;
                    }
                    ch.pseudo_echo_length -= 1;
                } else if (sf & SOUND_CHANNEL_SF_STOP) != 0 {
                    env = (env * u32::from(ch.release)) >> 8;
                    if env <= u32::from(ch.pseudo_echo_volume) {
                        env = u32::from(ch.pseudo_echo_volume);
                        if env == 0 {
                            ch.status_flags = 0;
                            ch.owner = None;
                            continue;
                        }
                        sf |= SOUND_CHANNEL_SF_IEC;
                    }
                } else {
                    let phase = sf & SOUND_CHANNEL_SF_ENV;
                    if phase == SOUND_CHANNEL_SF_ENV_DECAY {
                        env = (env * u32::from(ch.decay)) >> 8;
                        if env <= u32::from(ch.sustain) {
                            env = u32::from(ch.sustain);
                            if env == 0 {
                                env = u32::from(ch.pseudo_echo_volume);
                                if env == 0 {
                                    ch.status_flags = 0;
                                    ch.owner = None;
                                    continue;
                                }
                                sf |= SOUND_CHANNEL_SF_IEC;
                            } else {
                                sf -= 1; // SUSTAIN
                            }
                        }
                    } else if phase == SOUND_CHANNEL_SF_ENV_ATTACK {
                        env += u32::from(ch.attack);
                        if env >= 0xFF {
                            env = 0xFF;
                            sf -= 1; // DECAY
                        }
                    }
                }
            }

            ch.status_flags = sf;
            ch.envelope_volume = env as u8;
            let scaled_env = (master_scale * env) >> 4;
            let ev_r = ((u32::from(ch.right_volume) * scaled_env) >> 8) as i32;
            let ev_l = ((u32::from(ch.left_volume) * scaled_env) >> 8) as i32;
            ch.envelope_volume_right = ev_r as u8;
            ch.envelope_volume_left = ev_l as u8;

            let is_center = ev_r == ev_l;
            let (dst_r, dst_l): (*mut i32, *mut i32) = if is_center {
                (acc_mono, core::ptr::null_mut())
            } else {
                if !has_stereo {
                    unsafe {
                        Self::zero_stereo_acc_fast(acc_right, acc_left);
                    }
                    has_stereo = true;
                }
                (acc_right, acc_left)
            };

            let step = if (ch.ty & TONEDATA_TYPE_FIX) != 0 && wav_type == 0 && !is_rev {
                1u32 << 23
            } else {
                DIV_FREQ_13379.saturating_mul(ch.frequency)
            };
            let loops = (sf & SOUND_CHANNEL_SF_LOOP) != 0;
            let loop_len = wav_size.saturating_sub(wav_loop_start).max(1);

            if wav_type == 0 && !is_rev {
                if let Some(pcm_slice) =
                    self.bank.slice_at(ch.wav.wrapping_add(16), wav_size as usize)
                {
                    let mut pos = ch.sample_pos.min(wav_size.saturating_sub(1));
                    let mut fw = ch.fw;
                    let mut count = ch.count;
                    let alive = Self::mix_pcm_voice_uncompressed_fast(
                        pcm_slice.as_ptr(),
                        wav_size,
                        wav_loop_start,
                        loops,
                        loop_len,
                        step,
                        ev_r,
                        ev_l,
                        &mut pos,
                        &mut fw,
                        &mut count,
                        dst_r,
                        dst_l,
                    );
                    ch.sample_pos = pos;
                    ch.fw = fw;
                    ch.count = count;
                    if !alive {
                        ch.status_flags = 0;
                        ch.owner = None;
                    }
                    continue;
                }
            } else if wav_type != 0 {
                let num_blocks = (wav_size.saturating_add(63)) >> 6;
                if let Some(raw_slice) =
                    self.bank.slice_at(ch.wav.wrapping_add(16), (num_blocks as usize) * 33)
                {
                    let mut pos = ch.sample_pos.min(wav_size.saturating_sub(1));
                    let mut fw = ch.fw;
                    let mut count = ch.count;
                    let mut cached_blk = ch.cached_dpcm_block;
                    let alive = unsafe {
                        Self::mix_pcm_voice_dpcm_fast(
                            raw_slice.as_ptr(),
                            num_blocks,
                            wav_size,
                            wav_loop_start,
                            loops,
                            is_rev,
                            loop_len,
                            step,
                            ev_r,
                            ev_l,
                            &mut pos,
                            &mut fw,
                            &mut count,
                            &mut cached_blk,
                            ch.decoded_dpcm.as_mut_ptr(),
                            dst_r,
                            dst_l,
                        )
                    };
                    ch.sample_pos = pos;
                    ch.fw = fw;
                    ch.count = count;
                    ch.cached_dpcm_block = cached_blk;
                    if !alive {
                        ch.status_flags = 0;
                        ch.owner = None;
                    }
                    continue;
                }
            }

            for i in 0..SAMPLES_PER_VBLANK {
                let s0 = i32::from(Self::sample_at_wave(&self.bank, ch, wav_type, ch.sample_pos));
                let next_pos = if is_rev {
                    ch.sample_pos.saturating_sub(1)
                } else if ch.sample_pos + 1 < wav_size {
                    ch.sample_pos + 1
                } else if loops {
                    wav_loop_start
                } else {
                    ch.sample_pos
                };
                let s1 = i32::from(Self::sample_at_wave(&self.bank, ch, wav_type, next_pos));
                let interp = s0 + (((s1 - s0) * (ch.fw as i32)) >> 23);

                unsafe {
                    *dst_r.add(i) += (interp * ev_r) >> 8;
                    if !dst_l.is_null() {
                        *dst_l.add(i) += (interp * ev_l) >> 8;
                    }
                }

                let fw_next = ch.fw.wrapping_add(step);
                let adv = fw_next >> 23;
                ch.fw = fw_next & 0x007F_FFFF;
                if adv > 0 {
                    if adv < ch.count {
                        ch.count -= adv;
                        if is_rev {
                            ch.sample_pos = ch.sample_pos.saturating_sub(adv);
                        } else {
                            ch.sample_pos += adv;
                        }
                    } else if loops {
                        let over = (adv - ch.count) % loop_len;
                        ch.sample_pos = wav_loop_start + over;
                        ch.count = wav_size - ch.sample_pos;
                    } else {
                        ch.status_flags = 0;
                        ch.owner = None;
                        break;
                    }
                }
            }
        }
        has_stereo
    }

    // ── `CgbSound` (`src/m4a.c:925-1208`) ───────────────────────────────────

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    fn step_cgb_sound(&mut self) -> CgbFrameUpdates {
        let mut out = CgbFrameUpdates {
            soundcnt_l: 0x0077,
            stereo: self.stereo,
            ..CgbFrameUpdates::default()
        };

        if self.c15 > 0 {
            self.c15 -= 1;
        } else {
            self.c15 = 14;
        }
        let step_env_tick = (self.c15 & 1) == 0; // 8 ticks per 15 frames = 63.7 Hz (~64 Hz!)

        for i in 0..4 {
            let ch = &mut self.cgb_chans[i];
            if (ch.status_flags & SOUND_CHANNEL_SF_ON) == 0 {
                continue;
            }
            let prev_pan_mask = (0x11u8) << i;
            let mut trig = false;
            let mut env_dir_step: u8 = 0x08;

            // Helper equivalent to `CgbModVol` (`src/m4a.c:903-923`):
            let recompute_mod_vol = |ch: &mut CgbChannel, stereo: bool, nr51: &mut u8| {
                let rv = u16::from(ch.right_volume);
                let lv = u16::from(ch.left_volume);
                let pan_bits = if !stereo {
                    0x11u8 << i
                } else if rv >= lv && rv / 2 >= lv {
                    0x01u8 << i
                } else if lv > rv && lv / 2 >= rv {
                    0x10u8 << i
                } else {
                    0x11u8 << i
                };
                ch.pan_mask = prev_pan_mask;
                ch.pan = pan_bits;
                *nr51 = (*nr51 & !prev_pan_mask) | pan_bits;
                ch.envelope_goal = (((lv + rv) / 16).min(15)) as u8;
                ch.sustain_goal =
                    (((u16::from(ch.envelope_goal) * u16::from(ch.sustain) + 15) >> 4).min(15))
                        as u8;
            };

            if (ch.status_flags & SOUND_CHANNEL_SF_START) != 0 {
                if (ch.status_flags & SOUND_CHANNEL_SF_STOP) != 0 {
                    ch.status_flags = 0;
                    ch.owner = None;
                    self.nr51_shadow &= !prev_pan_mask;
                    continue;
                }
                ch.status_flags = SOUND_CHANNEL_SF_ENV_ATTACK;
                ch.modify = CGB_CHANNEL_MO_PIT | CGB_CHANNEL_MO_VOL;
                recompute_mod_vol(ch, self.stereo, &mut self.nr51_shadow);
                ch.current_wave_pointer = 0;
                ch.n4 = if i == 2 {
                    if ch.length != 0 { 0xC0 } else { 0x80 }
                } else if ch.length != 0 {
                    0x40
                } else {
                    0x00
                };
                trig = true;
                if i == 0 {
                    out.ch1_sweep = Some(ch.sweep);
                }
                if ch.attack != 0 {
                    ch.envelope_volume = 0;
                    ch.envelope_counter = ch.attack;
                    env_dir_step = (ch.attack & 0x07) | 0x08;
                } else if ch.decay != 0 {
                    ch.status_flags = SOUND_CHANNEL_SF_ENV_DECAY;
                    ch.envelope_volume = ch.envelope_goal;
                    ch.envelope_counter = ch.decay;
                    env_dir_step = ch.decay & 0x07;
                } else if ch.sustain != 0 {
                    ch.status_flags = SOUND_CHANNEL_SF_ENV_SUSTAIN;
                    ch.envelope_volume = ch.sustain_goal;
                    ch.envelope_counter = 7;
                    env_dir_step = 0x08;
                } else {
                    ch.status_flags = 0;
                    ch.owner = None;
                    self.nr51_shadow &= !prev_pan_mask;
                    continue;
                }
            } else if (ch.status_flags & SOUND_CHANNEL_SF_IEC) != 0 {
                if step_env_tick {
                    if ch.pseudo_echo_length <= 1 {
                        ch.status_flags = 0;
                        ch.owner = None;
                        self.nr51_shadow &= !prev_pan_mask;
                        continue;
                    }
                    ch.pseudo_echo_length -= 1;
                }
            } else if (ch.status_flags & SOUND_CHANNEL_SF_STOP) != 0
                && (ch.status_flags & SOUND_CHANNEL_SF_ENV) != 0
            {
                ch.status_flags &= !SOUND_CHANNEL_SF_ENV;
                recompute_mod_vol(ch, self.stereo, &mut self.nr51_shadow);
                if ch.release != 0 {
                    ch.envelope_counter = ch.release;
                    ch.modify |= CGB_CHANNEL_MO_VOL;
                    env_dir_step = ch.release & 0x07;
                } else {
                    ch.envelope_volume =
                        (((u16::from(ch.envelope_goal) * u16::from(ch.pseudo_echo_volume)) + 0xFF)
                            >> 8) as u8;
                    if ch.envelope_volume != 0 {
                        ch.status_flags |= SOUND_CHANNEL_SF_IEC;
                        ch.modify |= CGB_CHANNEL_MO_VOL;
                        env_dir_step = 0x08;
                    } else {
                        ch.status_flags = 0;
                        ch.owner = None;
                        self.nr51_shadow &= !prev_pan_mask;
                        continue;
                    }
                }
            } else if step_env_tick {
                if ch.envelope_counter > 1 {
                    ch.envelope_counter -= 1;
                } else {
                    recompute_mod_vol(ch, self.stereo, &mut self.nr51_shadow);
                    if i == 2 {
                        ch.modify |= CGB_CHANNEL_MO_VOL;
                    }
                    let phase = ch.status_flags & SOUND_CHANNEL_SF_ENV;
                    if phase == 0 {
                        // Release
                        ch.envelope_volume = ch.envelope_volume.saturating_sub(1);
                        if ch.envelope_volume == 0 {
                            ch.envelope_volume = (((u16::from(ch.envelope_goal)
                                * u16::from(ch.pseudo_echo_volume))
                                + 0xFF)
                                >> 8) as u8;
                            if ch.envelope_volume != 0 {
                                ch.status_flags |= SOUND_CHANNEL_SF_IEC;
                                ch.modify |= CGB_CHANNEL_MO_VOL;
                                env_dir_step = 0x08;
                            } else {
                                ch.status_flags = 0;
                                ch.owner = None;
                                self.nr51_shadow &= !prev_pan_mask;
                                continue;
                            }
                        } else {
                            ch.envelope_counter = ch.release.max(1);
                            env_dir_step = ch.release & 0x07;
                        }
                    } else if phase == SOUND_CHANNEL_SF_ENV_SUSTAIN {
                        ch.envelope_volume = ch.sustain_goal;
                        ch.envelope_counter = 7;
                        env_dir_step = 0x08;
                    } else if phase == SOUND_CHANNEL_SF_ENV_DECAY {
                        ch.envelope_volume = ch.envelope_volume.saturating_sub(1);
                        if ch.envelope_volume <= ch.sustain_goal {
                            if ch.sustain == 0 {
                                ch.status_flags &= !SOUND_CHANNEL_SF_ENV;
                                ch.envelope_volume = (((u16::from(ch.envelope_goal)
                                    * u16::from(ch.pseudo_echo_volume))
                                    + 0xFF)
                                    >> 8) as u8;
                                if ch.envelope_volume != 0 {
                                    ch.status_flags |= SOUND_CHANNEL_SF_IEC;
                                    ch.modify |= CGB_CHANNEL_MO_VOL;
                                    env_dir_step = 0x08;
                                } else {
                                    ch.status_flags = 0;
                                    ch.owner = None;
                                    self.nr51_shadow &= !prev_pan_mask;
                                    continue;
                                }
                            } else {
                                ch.status_flags = (ch.status_flags & !SOUND_CHANNEL_SF_ENV)
                                    | SOUND_CHANNEL_SF_ENV_SUSTAIN;
                                ch.envelope_volume = ch.sustain_goal;
                                ch.envelope_counter = 7;
                                ch.modify |= CGB_CHANNEL_MO_VOL;
                                env_dir_step = 0x08;
                            }
                        } else {
                            ch.envelope_counter = ch.decay.max(1);
                            env_dir_step = ch.decay & 0x07;
                        }
                    } else {
                        // Attack
                        ch.envelope_volume = ch.envelope_volume.saturating_add(1);
                        if ch.envelope_volume >= ch.envelope_goal {
                            if ch.decay != 0 {
                                ch.status_flags = (ch.status_flags & !SOUND_CHANNEL_SF_ENV)
                                    | SOUND_CHANNEL_SF_ENV_DECAY;
                                ch.envelope_volume = ch.envelope_goal;
                                ch.envelope_counter = ch.decay;
                                ch.modify |= CGB_CHANNEL_MO_VOL;
                                env_dir_step = ch.decay & 0x07;
                            } else if ch.sustain != 0 {
                                ch.status_flags = (ch.status_flags & !SOUND_CHANNEL_SF_ENV)
                                    | SOUND_CHANNEL_SF_ENV_SUSTAIN;
                                ch.envelope_volume = ch.sustain_goal;
                                ch.envelope_counter = 7;
                                ch.modify |= CGB_CHANNEL_MO_VOL;
                                env_dir_step = 0x08;
                            } else {
                                ch.status_flags = 0;
                                ch.owner = None;
                                self.nr51_shadow &= !prev_pan_mask;
                                continue;
                            }
                        } else {
                            ch.envelope_counter = ch.attack.max(1);
                            env_dir_step = (ch.attack & 0x07) | 0x08;
                        }
                    }
                }
            }

            if (ch.modify & CGB_CHANNEL_MO_VOL) != 0 {
                recompute_mod_vol(ch, self.stereo, &mut self.nr51_shadow);
            }

            let cur_vol = ch.envelope_volume.min(15);
            let duty_bits = ((ch.wave_pointer as u8) & 0x03) << 6;

            match i {
                0 => {
                    if trig || (ch.modify & CGB_CHANNEL_MO_VOL) != 0 || self.cgb12_prev_duty[0] != duty_bits {
                        self.cgb12_prev_duty[0] = duty_bits;
                        let nr11 = duty_bits | (ch.length & 0x3F);
                        let nr12 = (cur_vol << 4) | env_dir_step;
                        out.ch1_duty_len_env = Some(u16::from(nr11) | (u16::from(nr12) << 8));
                        trig = true;
                    }
                    if trig || (ch.modify & CGB_CHANNEL_MO_PIT) != 0 {
                        let f = (ch.frequency as u16) & 0x07FF;
                        let ctrl = if trig {
                            u16::from(ch.n4 | 0x80) << 8
                        } else {
                            u16::from(ch.n4 & 0x40) << 8
                        };
                        out.ch1_freq_ctrl = Some(f | ctrl);
                    }
                }
                1 => {
                    if trig || (ch.modify & CGB_CHANNEL_MO_VOL) != 0 || self.cgb12_prev_duty[1] != duty_bits {
                        self.cgb12_prev_duty[1] = duty_bits;
                        let nr21 = duty_bits | (ch.length & 0x3F);
                        let nr22 = (cur_vol << 4) | env_dir_step;
                        out.ch2_duty_len_env = Some(u16::from(nr21) | (u16::from(nr22) << 8));
                        trig = true;
                    }
                    if trig || (ch.modify & CGB_CHANNEL_MO_PIT) != 0 {
                        let f = (ch.frequency as u16) & 0x07FF;
                        let ctrl = if trig {
                            u16::from(ch.n4 | 0x80) << 8
                        } else {
                            u16::from(ch.n4 & 0x40) << 8
                        };
                        out.ch2_freq_ctrl = Some(f | ctrl);
                    }
                }
                2 => {
                    if ch.current_wave_pointer != ch.wave_pointer {
                        ch.current_wave_pointer = ch.wave_pointer;
                        if let Some(w) = self.bank.slice_at(ch.wave_pointer, 16) {
                            self.cgb3_wave_ram.copy_from_slice(w);
                            out.ch3_wave_ram = Some(self.cgb3_wave_ram);
                        }
                    }
                    out.ch3_enable = Some(if cur_vol > 0 { 0x80 } else { 0x00 });
                    if trig || (ch.modify & CGB_CHANNEL_MO_VOL) != 0 {
                        let nr31 = ch.length;
                        let nr32 = CGB3_VOL[usize::from(cur_vol)];
                        out.ch3_len_vol = Some(u16::from(nr31) | (u16::from(nr32) << 8));
                    }
                    if trig || (ch.modify & CGB_CHANNEL_MO_PIT) != 0 {
                        let f = (ch.frequency as u16) & 0x07FF;
                        let ctrl = if trig {
                            u16::from(ch.n4 | 0x80) << 8
                        } else {
                            u16::from(ch.n4 & 0x40) << 8
                        };
                        out.ch3_freq_ctrl = Some(f | ctrl);
                    }
                }
                3 => {
                    if trig || (ch.modify & CGB_CHANNEL_MO_VOL) != 0 {
                        let nr41 = ch.length & 0x3F;
                        let nr42 = (cur_vol << 4) | env_dir_step;
                        out.ch4_len_env = Some(u16::from(nr41) | (u16::from(nr42) << 8));
                        trig = true;
                    }
                    if trig || (ch.modify & CGB_CHANNEL_MO_PIT) != 0 {
                        let poly = (ch.frequency as u8) | (((ch.wave_pointer as u8) & 1) << 3);
                        let ctrl = if trig { ch.n4 | 0x80 } else { ch.n4 & 0x40 };
                        out.ch4_poly_ctrl = Some(u16::from(poly) | (u16::from(ctrl) << 8));
                    }
                }
                _ => {}
            }
            ch.n4 &= !0x80;
            ch.modify = 0;
        }

        out.soundcnt_l = 0x0077 | (u16::from(self.nr51_shadow) << 8);
        out
    }

    /// Optional software CGB PSG mixer (used in host unit tests so CGB-only SEs like `SE_SELECT`
    /// and `SE_PIN` also appear in `out_right` / `out_left`!). On GBA hardware, CGB channels are
    /// mixed directly by the GBA's hardware PSG registers (`CgbFrameUpdates`).
    #[cfg(not(target_os = "none"))]
    fn mix_cgb_software(&mut self, acc_right: &mut [i32; SAMPLES_PER_VBLANK], acc_left: &mut [i32; SAMPLES_PER_VBLANK]) {
        const DUTY_PATTERNS: [u8; 4] = [0b0000_0001, 0b1000_0001, 0b1000_0111, 0b0111_1110];
        for i in 0..4 {
            let ch = &mut self.cgb_chans[i];
            if (ch.status_flags & SOUND_CHANNEL_SF_ON) == 0 || ch.envelope_volume == 0 {
                continue;
            }
            let vol = i32::from(ch.envelope_volume.min(15)); // 0..15
            let right_on = (ch.pan & (0x01 << i)) != 0;
            let left_on = (ch.pan & (0x10 << i)) != 0;
            if !right_on && !left_on {
                continue;
            }
            match i {
                0 | 1 => {
                    let period = (2048u32.saturating_sub(ch.frequency & 0x07FF)).max(1);
                    // 8 duty steps per cycle -> step rate = `1,048,576 / period` Hz.
                    // Q16 step per 13,379 Hz sample = `(1,048,576 * 65536 / 13,379) / period = 5,136,419 / period`.
                    let step_q16 = 5_136_419u32 / period;
                    let pat = DUTY_PATTERNS[usize::from((ch.wave_pointer as u8) & 3)];
                    for s in 0..SAMPLES_PER_VBLANK {
                        let step_idx = (ch.sw_phase >> 16) & 7;
                        let high = ((pat >> step_idx) & 1) != 0;
                        let amp = if high { vol * 2 } else { -vol * 2 };
                        if right_on {
                            acc_right[s] += amp;
                        }
                        if left_on {
                            acc_left[s] += amp;
                        }
                        ch.sw_phase = ch.sw_phase.wrapping_add(step_q16);
                    }
                }
                2 => {
                    let period = (2048u32.saturating_sub(ch.frequency & 0x07FF)).max(1);
                    // 32 wave nibbles per cycle -> `2,097,152 / period` Hz -> Q16 step = `10,272,838 / period`.
                    let step_q16 = 10_272_838u32 / period;
                    for s in 0..SAMPLES_PER_VBLANK {
                        let idx = usize::from(((ch.sw_phase >> 16) & 31) as u8);
                        let byte = self.cgb3_wave_ram[idx >> 1];
                        let nib = if (idx & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                        let centered = (i32::from(nib) - 8) * vol / 4;
                        if right_on {
                            acc_right[s] += centered;
                        }
                        if left_on {
                            acc_left[s] += centered;
                        }
                        ch.sw_phase = ch.sw_phase.wrapping_add(step_q16);
                    }
                }
                3 => {
                    let poly = ch.frequency as u8;
                    let r = u32::from(poly & 0x07);
                    let s_shift = u32::from(poly >> 4).min(13);
                    let div = if r == 0 { 8u32 } else { r * 16 };
                    let hz = 4_194_304u32 >> (s_shift + 1);
                    let step_q16 = ((u64::from(hz / div.max(1)) << 16) / u64::from(M4A_SAMPLE_RATE)) as u32;
                    let width7 = (ch.wave_pointer & 1) != 0;
                    for s in 0..SAMPLES_PER_VBLANK {
                        let prev = ch.sw_phase >> 16;
                        ch.sw_phase = ch.sw_phase.wrapping_add(step_q16.max(1));
                        if (ch.sw_phase >> 16) != prev {
                            let bit = (ch.sw_lfsr ^ (ch.sw_lfsr >> 1)) & 1;
                            ch.sw_lfsr = (ch.sw_lfsr >> 1) | (bit << 14);
                            if width7 {
                                ch.sw_lfsr = (ch.sw_lfsr & !0x0040) | (bit << 6);
                            }
                        }
                        let amp = if (ch.sw_lfsr & 1) == 0 { vol * 2 } else { -vol * 2 };
                        if right_on {
                            acc_right[s] += amp;
                        }
                        if left_on {
                            acc_left[s] += amp;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Advance one GBA frame (`59.73 Hz`): steps all 4 music players + 2 cry players,
    /// renders `224` DirectSound samples (`FIFO_A` Right, `FIFO_B` Left), and returns
    /// GBA hardware CGB register updates (`0x0400_0060..0x0400_009F`).
    pub fn step_frame(
        &mut self,
        out_right: &mut [i8; SAMPLES_PER_VBLANK],
        out_left: &mut [i8; SAMPLES_PER_VBLANK],
    ) -> CgbFrameUpdates {
        #[cfg(target_os = "none")]
        {
            self.step_frame_swar_gba(out_right, out_left)
        }
        #[cfg(not(target_os = "none"))]
        {
            self.step_frame_inner(out_right, out_left, false)
        }
    }

    #[cfg(any(target_os = "none", test))]
    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    fn step_frame_swar_gba(
        &mut self,
        out_right: &mut [i8; SAMPLES_PER_VBLANK],
        out_left: &mut [i8; SAMPLES_PER_VBLANK],
    ) -> CgbFrameUpdates {
        let mut acc_lr = core::mem::MaybeUninit::<[u32; SAMPLES_PER_VBLANK]>::uninit();
        let acc_lr_ptr = acc_lr.as_mut_ptr() as *mut u32;

        self.mix_directsound_swar(acc_lr_ptr);

        for p in 0..NUM_MPLAY_PLAYERS {
            self.step_player(p as u8);
        }
        for cp in 0..MAX_CRY_PLAYERS {
            self.step_player((NUM_MPLAY_PLAYERS + cp) as u8);
        }

        let mut cgb_updates = self.step_cgb_sound();
        let cur = self.reverb_cursor;
        cgb_updates.has_pcm = unsafe {
            Self::clamp_and_store_reverb_swar_fast(
                acc_lr_ptr,
                out_right.as_mut_ptr(),
                out_left.as_mut_ptr(),
                self.reverb_right[cur].0.as_mut_ptr() as *mut u32,
                self.reverb_left[cur].0.as_mut_ptr() as *mut u32,
            )
        };
        self.reverb_cursor = (cur + 1) % REVERB_RING_FRAMES;
        cgb_updates
    }

    /// Same as [`Self::step_frame`], additionally folding software-synthesized CGB channels
    /// into `out_right` / `out_left` (for headless/host PCM inspection).
    #[cfg(not(target_os = "none"))]
    pub fn step_frame_with_software_cgb(
        &mut self,
        out_right: &mut [i8; SAMPLES_PER_VBLANK],
        out_left: &mut [i8; SAMPLES_PER_VBLANK],
    ) -> CgbFrameUpdates {
        self.step_frame_inner(out_right, out_left, true)
    }

    #[cfg(not(target_os = "none"))]
    fn step_frame_inner(
        &mut self,
        out_right: &mut [i8; SAMPLES_PER_VBLANK],
        out_left: &mut [i8; SAMPLES_PER_VBLANK],
        include_software_cgb: bool,
    ) -> CgbFrameUpdates {
        let mut acc_m = core::mem::MaybeUninit::<[i32; SAMPLES_PER_VBLANK]>::uninit();
        let mut acc_r = core::mem::MaybeUninit::<[i32; SAMPLES_PER_VBLANK]>::uninit();
        let mut acc_l = core::mem::MaybeUninit::<[i32; SAMPLES_PER_VBLANK]>::uninit();
        let acc_m_ptr = acc_m.as_mut_ptr() as *mut i32;
        let acc_r_ptr = acc_r.as_mut_ptr() as *mut i32;
        let acc_l_ptr = acc_l.as_mut_ptr() as *mut i32;

        // 1. DirectSound mix of currently active notes (`SoundMainRAM`):
        let mut has_stereo = self.mix_directsound(acc_m_ptr, acc_r_ptr, acc_l_ptr);

        // 2. Advance all 4 `gMPlayTable` players + 2 `PokemonCry` players (`MPlayMain`):
        for p in 0..NUM_MPLAY_PLAYERS {
            self.step_player(p as u8);
        }
        for cp in 0..MAX_CRY_PLAYERS {
            self.step_player((NUM_MPLAY_PLAYERS + cp) as u8);
        }

        // 3. Advance CGB 4-channel envelope & register state (`CgbSound`):
        let mut cgb_updates = self.step_cgb_sound();
        if include_software_cgb {
            if !has_stereo {
                unsafe {
                    Self::zero_stereo_acc_fast(acc_r_ptr, acc_l_ptr);
                }
                has_stereo = true;
            }
            let (ar, al) = unsafe { (acc_r.assume_init_mut(), acc_l.assume_init_mut()) };
            self.mix_cgb_software(ar, al);
        }

        // 4. Clamp to signed 8-bit DirectSound FIFO range (`-128..=127`) and update reverb ring:
        let cur = self.reverb_cursor;
        cgb_updates.has_pcm = unsafe {
            Self::clamp_and_store_reverb_fast(
                acc_m_ptr,
                acc_r_ptr,
                acc_l_ptr,
                has_stereo,
                out_right.as_mut_ptr(),
                out_left.as_mut_ptr(),
                self.reverb_right[cur].0.as_mut_ptr() as *mut u32,
                self.reverb_left[cur].0.as_mut_ptr() as *mut u32,
            )
        };
        self.reverb_cursor = (cur + 1) % REVERB_RING_FRAMES;
        cgb_updates
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sfx;

    fn render_peak_and_energy(engine: &mut M4aEngine<'_>, frames: usize) -> (i32, u64) {
        let mut right = [0i8; SAMPLES_PER_VBLANK];
        let mut left = [0i8; SAMPLES_PER_VBLANK];
        let mut peak = 0i32;
        let mut energy = 0u64;
        for _ in 0..frames {
            engine.step_frame_with_software_cgb(&mut right, &mut left);
            for (&r, &l) in right.iter().zip(left.iter()) {
                let ar = i32::from(r).abs();
                let al = i32::from(l).abs();
                peak = peak.max(ar).max(al);
                energy += (ar * ar + al * al) as u64;
            }
        }
        (peak, energy)
    }

    #[test]
    fn soundbank_parses_all_347_songs_and_388_cries() {
        let bank = embedded_soundbank();
        assert_eq!(bank.song_count, 347);
        assert_eq!(bank.cry_count, 388);
        for song_id in 0..bank.song_count {
            let (hdr, ms, me) = bank.song_entry(song_id).unwrap();
            assert!(hdr >= bank.base_rom_addr);
            assert!(ms < 4 && me < 4);
        }
    }

    #[test]
    fn synthesizes_title_pallet_and_wild_battle_bgm_cleanly() {
        for &song_id in &[sfx::MUS_TITLE, sfx::MUS_PALLET, sfx::MUS_VS_WILD] {
            let mut engine = M4aEngine::new(embedded_soundbank());
            assert!(engine.start_song(song_id));
            assert!(engine.is_player_playing(0));
            let (peak, energy) = render_peak_and_energy(&mut engine, 180);
            assert!(
                peak >= 8 && energy > 50_000,
                "song {song_id} should render audible waveform, got peak={peak}, energy={energy}"
            );
        }
    }

    #[test]
    fn synthesizes_cgb_and_directsound_sfx_with_priority_gate() {
        let mut engine = M4aEngine::new(embedded_soundbank());
        assert!(engine.start_song(sfx::SE_SELECT));
        let (peak_sel, energy_sel) = render_peak_and_energy(&mut engine, 20);
        assert!(peak_sel >= 4 && energy_sel > 1_000);

        assert!(engine.start_song(sfx::SE_PIN));
        let (peak_pin, energy_pin) = render_peak_and_energy(&mut engine, 30);
        assert!(peak_pin >= 4 && energy_pin > 1_000);
    }

    #[test]
    fn synthesizes_dpcm_forward_and_reversed_cries_across_generations() {
        for (cry_id, mode) in [
            (0u16, CryMode::Normal),      // BULBASAUR DPCM
            (5u16, CryMode::EchoStart),   // CHARIZARD reversed DPCM + chorus
            (276u16, CryMode::Encounter), // TREECKO Hoenn cry + chorus
        ] {
            let mut engine = M4aEngine::new(embedded_soundbank());
            assert!(engine.play_cry(cry_id, 0, mode, 255));
            let (peak, energy) = render_peak_and_energy(&mut engine, 90);
            assert!(
                peak >= 8 && energy > 10_000,
                "cry {cry_id} ({mode:?}) should render audible DPCM waveform, got peak={peak}, energy={energy}"
            );
        }
    }

    #[test]
    fn swar_dual_lane_mixer_renders_bgm_and_cries_without_lane_overflow() {
        let mut engine = M4aEngine::new(embedded_soundbank());
        assert!(engine.start_song(sfx::MUS_VS_TRAINER));
        assert!(engine.play_cry(5, -48, CryMode::Encounter, 255));
        let mut right = [0i8; SAMPLES_PER_VBLANK];
        let mut left = [0i8; SAMPLES_PER_VBLANK];
        let mut energy_r = 0u64;
        let mut energy_l = 0u64;
        let mut diff_lr = 0u64;
        for _ in 0..180 {
            let cgb = engine.step_frame_swar_gba(&mut right, &mut left);
            let _ = cgb.soundcnt_l;
            for (&r, &l) in right.iter().zip(left.iter()) {
                let ir = i32::from(r);
                let il = i32::from(l);
                energy_r += (ir * ir) as u64;
                energy_l += (il * il) as u64;
                diff_lr += (ir - il).unsigned_abs() as u64;
            }
        }
        assert!(energy_r > 50_000 && energy_l > 50_000);
        assert!(diff_lr > 1_000, "panned stereo voices must keep distinct L/R lanes");
    }
}
