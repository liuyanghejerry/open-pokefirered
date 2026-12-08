//! GBA Hardware Sappy (`m4a`) DirectSound FIFO + 4-Channel CGB PSG Audio Driver.
//!
//! Drives DirectSound A (Right, DMA1 -> `0x0400_00A0`) & DirectSound B (Left,
//! DMA2 -> `0x0400_00A4`) clocked by Timer 0 (`0xFB1A` = `13,379 Hz`, `224` samples
//! per VBlank) alongside hardware CGB channels 1–4 (`0x0400_0060..0x0400_009E`).

use alloc::boxed::Box;
use firered_app::sfx::{AudioCommand, SfxBus, SfxRequest, SfxSource};
use firered_data::m4a::{
    CgbFrameUpdates, M4aEngine, SAMPLES_PER_VBLANK, SoundBank, TIMER0_RELOAD_13379HZ,
    embedded_soundbank,
};
use firered_data::platform::std_shim::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

// ── GBA Sound & DMA MMIO Registers (16/32-bit volatile only) ─────────────
const REG_SOUND1CNT_L: *mut u16 = 0x0400_0060 as *mut u16;
const REG_SOUND1CNT_H: *mut u16 = 0x0400_0062 as *mut u16;
const REG_SOUND1CNT_X: *mut u16 = 0x0400_0064 as *mut u16;
const REG_SOUND2CNT_L: *mut u16 = 0x0400_0068 as *mut u16;
const REG_SOUND2CNT_H: *mut u16 = 0x0400_006C as *mut u16;
const REG_SOUND3CNT_L: *mut u16 = 0x0400_0070 as *mut u16;
const REG_SOUND3CNT_H: *mut u16 = 0x0400_0072 as *mut u16;
const REG_SOUND3CNT_X: *mut u16 = 0x0400_0074 as *mut u16;
const REG_SOUND4CNT_L: *mut u16 = 0x0400_0078 as *mut u16;
const REG_SOUND4CNT_H: *mut u16 = 0x0400_007C as *mut u16;
const REG_SOUNDCNT_L: *mut u16 = 0x0400_0080 as *mut u16;
const REG_SOUNDCNT_H: *mut u16 = 0x0400_0082 as *mut u16;
const REG_SOUNDCNT_X: *mut u16 = 0x0400_0084 as *mut u16;
const REG_SOUNDBIAS: *mut u16 = 0x0400_0088 as *mut u16;
const REG_WAVE_RAM0: *mut u16 = 0x0400_0090 as *mut u16;

const REG_FIFO_A: u32 = 0x0400_00A0;
const REG_FIFO_B: u32 = 0x0400_00A4;

const REG_DMA1SAD: *mut u32 = 0x0400_00BC as *mut u32;
const REG_DMA1DAD: *mut u32 = 0x0400_00C0 as *mut u32;
const REG_DMA1CNT: *mut u32 = 0x0400_00C4 as *mut u32;

const REG_DMA2SAD: *mut u32 = 0x0400_00C8 as *mut u32;
const REG_DMA2DAD: *mut u32 = 0x0400_00CC as *mut u32;
const REG_DMA2CNT: *mut u32 = 0x0400_00D0 as *mut u32;

const REG_TM0CNT_L: *mut u16 = 0x0400_0100 as *mut u16;
const REG_TM0CNT_H: *mut u16 = 0x0400_0102 as *mut u16;

/// DMA Enable | Start Special (Sound FIFO) | 32-bit | Repeat | Dest Fixed | Count=4
const DMA_SOUND_FIFO_ENABLE: u32 = 0xB640_0004;

/// CGB 100% (`0x0002`) | DS A 100% (`0x0004`) | DS B 100% (`0x0008`)
/// | DS A Right (`0x0100`, Timer 0) | DS B Left (`0x2000`, Timer 0)
const SOUNDCNT_H_STEADY: u16 = 0x210E;
const SOUNDCNT_H_RESET_FIFOS: u16 = SOUNDCNT_H_STEADY | 0x8800;

/// 8-VBlank (`8 * 224 = 1,792` samples = `112` exact 16-byte FIFO bursts) circular DMA ring buffer,
/// matching Nintendo's retail `m4aSoundVSync` ring architecture so DirectSound DMA1/DMA2 play
/// continuously at 59.73 Hz (`13,379 Hz`) even across multi-VBlank Mode 3 scene transitions!
const RING_VBLANKS: usize = 8;

static FLASH_PAUSED: AtomicBool = AtomicBool::new(false);
static VBLANK_IRQ_INSTALLED: AtomicBool = AtomicBool::new(false);
static VBLANK_COUNTER: AtomicU32 = AtomicU32::new(0);
static RING_RIGHT_ADDR: AtomicUsize = AtomicUsize::new(0);
static RING_LEFT_ADDR: AtomicUsize = AtomicUsize::new(0);
static NEED_DMA_SYNC: AtomicBool = AtomicBool::new(true);

#[inline]
pub fn vblank_count() -> u32 {
    VBLANK_COUNTER.load(Ordering::Relaxed)
}

/// Lightweight allocation-free hardware VBlank ISR (`< 30` CPU cycles):
/// Counts every real GBA VBlank (`59.7275 Hz`) and wraps `DMA1`/`DMA2` back to byte `0`
/// of the `1,792`-byte stereo ring buffer every 8 VBlanks (`(vbl & 7) == 0`).
fn on_vblank_irq() {
    let vbl = VBLANK_COUNTER.fetch_add(1, Ordering::Relaxed);
    if FLASH_PAUSED.load(Ordering::Relaxed) {
        return;
    }
    let src_r = RING_RIGHT_ADDR.load(Ordering::Relaxed);
    let src_l = RING_LEFT_ADDR.load(Ordering::Relaxed);
    if src_r == 0 || src_l == 0 {
        return;
    }
    if (vbl & 7) == 0 {
        NEED_DMA_SYNC.store(false, Ordering::Relaxed);
        unsafe {
            core::ptr::write_volatile(REG_DMA1CNT, 0);
            core::ptr::write_volatile(REG_DMA2CNT, 0);
            core::ptr::write_volatile(REG_SOUNDCNT_H, SOUNDCNT_H_RESET_FIFOS);

            core::ptr::write_volatile(REG_DMA1SAD, src_r as u32);
            core::ptr::write_volatile(REG_DMA1DAD, REG_FIFO_A);
            core::ptr::write_volatile(REG_DMA1CNT, DMA_SOUND_FIFO_ENABLE);

            core::ptr::write_volatile(REG_DMA2SAD, src_l as u32);
            core::ptr::write_volatile(REG_DMA2DAD, REG_FIFO_B);
            core::ptr::write_volatile(REG_DMA2CNT, DMA_SOUND_FIFO_ENABLE);
        }
    }
}

pub fn pause_dma_for_flash() {
    FLASH_PAUSED.store(true, Ordering::SeqCst);
    unsafe {
        core::ptr::write_volatile(REG_DMA1CNT, 0);
        core::ptr::write_volatile(REG_DMA2CNT, 0);
        core::ptr::write_volatile(REG_TM0CNT_H, 0);
    }
}

pub fn resume_dma_after_flash() {
    unsafe {
        core::ptr::write_volatile(REG_SOUNDCNT_H, SOUNDCNT_H_RESET_FIFOS);
        core::ptr::write_volatile(REG_TM0CNT_L, TIMER0_RELOAD_13379HZ);
        core::ptr::write_volatile(REG_TM0CNT_H, 0x0080);
    }
    NEED_DMA_SYNC.store(true, Ordering::SeqCst);
    FLASH_PAUSED.store(false, Ordering::SeqCst);
}

#[repr(align(4))]
struct AlignedRingBuffer([[i8; SAMPLES_PER_VBLANK]; RING_VBLANKS]);

pub struct GbaAudioDriver {
    bank: SoundBank<'static>,
    engine: Box<M4aEngine<'static>>,
    ring_right: Box<AlignedRingBuffer>,
    ring_left: Box<AlignedRingBuffer>,
    /// Next hardware VBlank number to synthesize into `ring[write_vbl & 7]`.
    write_vbl: u32,
    synced_once: bool,
    /// Exponential moving average of `M4aEngine::step_frame` cost in Timer 2 `/64` ticks.
    last_step_ticks: u32,
    pending_cgb: CgbFrameUpdates,
    wave_bank_sel: u16,
    mixed_frames: u32,
    non_silent_frames: u32,
}

impl GbaAudioDriver {
    #[inline(never)]
    pub fn new_boxed() -> Box<Self> {
        let bank = embedded_soundbank();
        let engine = M4aEngine::new_boxed(bank);
        let ring_right = Box::new(AlignedRingBuffer([[0; SAMPLES_PER_VBLANK]; RING_VBLANKS]));
        let ring_left = Box::new(AlignedRingBuffer([[0; SAMPLES_PER_VBLANK]; RING_VBLANKS]));
        let drv = Box::new(Self {
            bank,
            engine,
            ring_right,
            ring_left,
            write_vbl: 0,
            synced_once: false,
            last_step_ticks: 1350,
            pending_cgb: CgbFrameUpdates {
                soundcnt_l: 0x0077,
                ch1_sweep: None,
                ch1_duty_len_env: None,
                ch1_freq_ctrl: None,
                ch2_duty_len_env: None,
                ch2_freq_ctrl: None,
                ch3_wave_ram: None,
                ch3_enable: None,
                ch3_len_vol: None,
                ch3_freq_ctrl: None,
                ch4_len_env: None,
                ch4_poly_ctrl: None,
                stereo: true,
                has_pcm: false,
            },
            wave_bank_sel: 0,
            mixed_frames: 0,
            non_silent_frames: 0,
        });
        drv.init_hardware();
        RING_RIGHT_ADDR.store(drv.ring_right.0.as_ptr() as usize, Ordering::SeqCst);
        RING_LEFT_ADDR.store(drv.ring_left.0.as_ptr() as usize, Ordering::SeqCst);
        if !VBLANK_IRQ_INSTALLED.swap(true, Ordering::SeqCst) {
            let handler = unsafe {
                agb::interrupt::add_interrupt_handler(
                    agb::interrupt::Interrupt::VBlank,
                    |_| on_vblank_irq(),
                )
            };
            core::mem::forget(handler);
        }
        drv
    }

    fn init_hardware(&self) {
        unsafe {
            // Master sound power ON:
            core::ptr::write_volatile(REG_SOUNDCNT_X, 0x0080);
            // Preserve factory BIOS bias level bits while selecting standard 9-bit PWM:
            let bias = core::ptr::read_volatile(REG_SOUNDBIAS) & 0x03FF;
            core::ptr::write_volatile(
                REG_SOUNDBIAS,
                if bias == 0 { 0x0200 } else { bias },
            );
            core::ptr::write_volatile(REG_SOUNDCNT_L, 0x0077);
            core::ptr::write_volatile(REG_SOUNDCNT_H, SOUNDCNT_H_RESET_FIFOS);

            // Prime Timer 0 for 13,379 Hz (`65536 - 1254 = 0xFB1A`):
            core::ptr::write_volatile(REG_TM0CNT_H, 0);
            core::ptr::write_volatile(REG_TM0CNT_L, TIMER0_RELOAD_13379HZ);
            core::ptr::write_volatile(REG_TM0CNT_H, 0x0080);
        }
    }

    /// Drain accepted `SfxBus` commands and keep the 8-VBlank hardware DMA ring buffer
    /// filled up to `4` VBlanks ahead of `vblank_count()` (`SoundMain`) using live hardware
    /// `Timer 2/3` VBlank deadlines:
    /// - Never underruns (`ahead == 0` always synthesizes immediately).
    /// - Protects VBlank #1 (`59.73 FPS`, `4,389` ticks) when `ahead >= 1` so borderline `60 FPS`
    ///   frames never spill across `4,389` into `2` VBlanks (`29.86 FPS`).
    /// - Harvests free dead spin-wait time during `2`-VBlank frames (`4,280..8,520` ticks) to
    ///   pre-bank up to `ahead = 4` slots into the 8-VBlank DMA ring without spilling into VBlank #3!
    pub fn pump_to_vblank(&mut self, frame_vbl_start_tick: u32, bus: &mut SfxBus) {
        self.engine.set_stereo(bus.sound_stereo());
        bus.drain_audio_commands(|cmd| {
            self.apply_command(cmd);
        });

        let vbl_now = vblank_count();
        let behind = vbl_now.wrapping_sub(self.write_vbl);
        if !self.synced_once
            || NEED_DMA_SYNC.load(Ordering::Relaxed)
            || (behind > 0 && behind < 0x8000_0000 && behind > 4)
        {
            self.ring_right.0 = [[0; SAMPLES_PER_VBLANK]; RING_VBLANKS];
            self.ring_left.0 = [[0; SAMPLES_PER_VBLANK]; RING_VBLANKS];
            self.write_vbl = vbl_now;
            self.synced_once = true;
        } else if behind > 0 && behind < 0x8000_0000 {
            // Transient multi-VBlank scene/map load: advance write cursor without
            // triggering an audio catch-up snowball on the first gameplay frame.
            while self.write_vbl != vbl_now {
                let slot = (self.write_vbl as usize) & (RING_VBLANKS - 1);
                self.ring_right.0[slot] = [0; SAMPLES_PER_VBLANK];
                self.ring_left.0[slot] = [0; SAMPLES_PER_VBLANK];
                self.write_vbl = self.write_vbl.wrapping_add(1);
            }
        }

        const MAX_STEPS_PER_FRAME: u32 = 2;
        // Leave >=300 ticks before VBlank #1 (`~4,280` ticks after post-ISR `t_vbl0`) and
        // >=520 ticks before VBlank #2 (`~8,670` ticks) so speculative pre-banking NEVER
        // pushes a 1-VBlank (`59.7 FPS`) or 2-VBlank (`29.9 FPS`) frame across the boundary!
        const VBL1_DEADLINE: u32 = 4080;
        const VBL2_DEADLINE: u32 = 7650;

        let mut steps = 0u32;
        while steps < MAX_STEPS_PER_FRAME {
            let vbl_live = vblank_count();
            let live_behind = vbl_live.wrapping_sub(self.write_vbl);
            if live_behind > 0 && live_behind < 0x8000_0000 {
                while self.write_vbl != vbl_live {
                    let slot = (self.write_vbl as usize) & (RING_VBLANKS - 1);
                    self.ring_right.0[slot] = [0; SAMPLES_PER_VBLANK];
                    self.ring_left.0[slot] = [0; SAMPLES_PER_VBLANK];
                    self.write_vbl = self.write_vbl.wrapping_add(1);
                }
            }
            let ahead = self.write_vbl.wrapping_sub(vbl_live);
            let t0 = crate::profile_now32();
            let elapsed = t0.wrapping_sub(frame_vbl_start_tick);
            let goal_ahead = if elapsed >= 4450 && elapsed < VBL2_DEADLINE {
                3
            } else {
                2
            };
            if ahead >= goal_ahead {
                break;
            }
            let est = self.last_step_ticks.saturating_add(120);

            let should_step = if ahead == 0 {
                true
            } else if elapsed < 4250 {
                // Still inside VBlank #1 window: only pre-bank `ahead 1 -> 2` if safely below VBlank #1!
                elapsed.saturating_add(est) < VBL1_DEADLINE
            } else if elapsed >= 4450 && elapsed < VBL2_DEADLINE {
                // Inside VBlank #2 dead spin-wait window: pre-bank up to `3` slots without crossing VBlank #2!
                elapsed.saturating_add(est) < VBL2_DEADLINE
            } else {
                false
            };
            if !should_step {
                break;
            }

            let slot = (self.write_vbl as usize) & (RING_VBLANKS - 1);
            let cgb = self.engine.step_frame(
                &mut self.ring_right.0[slot],
                &mut self.ring_left.0[slot],
            );
            let t1 = crate::profile_now32();
            let step_dt = t1.wrapping_sub(t0);
            self.last_step_ticks = if step_dt < self.last_step_ticks {
                ((self.last_step_ticks + step_dt) >> 1).clamp(250, 2200)
            } else {
                ((self.last_step_ticks * 3 + step_dt) >> 2).clamp(250, 2200)
            };

            let has_pcm = cgb.has_pcm || (cgb.soundcnt_l >> 8) != 0;
            self.pending_cgb = cgb;
            self.commit_cgb_registers();
            self.mixed_frames = self.mixed_frames.wrapping_add(1);
            if has_pcm {
                self.non_silent_frames = self.non_silent_frames.wrapping_add(1);
            }
            self.write_vbl = self.write_vbl.wrapping_add(1);
            steps += 1;
        }
    }

    fn commit_cgb_registers(&mut self) {
        let u = &self.pending_cgb;
        unsafe {
            if let Some(sw) = u.ch1_sweep {
                core::ptr::write_volatile(REG_SOUND1CNT_L, u16::from(sw));
            }
            if let Some(dle) = u.ch1_duty_len_env {
                core::ptr::write_volatile(REG_SOUND1CNT_H, dle);
            }
            if let Some(fc) = u.ch1_freq_ctrl {
                core::ptr::write_volatile(REG_SOUND1CNT_X, fc);
            }
            if let Some(dle) = u.ch2_duty_len_env {
                core::ptr::write_volatile(REG_SOUND2CNT_L, dle);
            }
            if let Some(fc) = u.ch2_freq_ctrl {
                core::ptr::write_volatile(REG_SOUND2CNT_H, fc);
            }
            if let Some(wave) = u.ch3_wave_ram {
                // GBA Wave RAM has 2 banks; CPU writes go to the bank NOT selected by bit 6!
                let write_bank = self.wave_bank_sel ^ 0x0040;
                // Select old bank (`self.wave_bank_sel`) with channel disabled while writing `write_bank`:
                core::ptr::write_volatile(REG_SOUND3CNT_L, self.wave_bank_sel);
                for i in 0..8 {
                    let hw = u16::from_le_bytes([wave[i * 2], wave[i * 2 + 1]]);
                    core::ptr::write_volatile(REG_WAVE_RAM0.add(i), hw);
                }
                self.wave_bank_sel = write_bank;
                let en = u16::from(u.ch3_enable.unwrap_or(0x80));
                core::ptr::write_volatile(REG_SOUND3CNT_L, self.wave_bank_sel | en);
            } else if let Some(en) = u.ch3_enable {
                core::ptr::write_volatile(REG_SOUND3CNT_L, self.wave_bank_sel | u16::from(en));
            }
            if let Some(lv) = u.ch3_len_vol {
                core::ptr::write_volatile(REG_SOUND3CNT_H, lv);
            }
            if let Some(fc) = u.ch3_freq_ctrl {
                core::ptr::write_volatile(REG_SOUND3CNT_X, fc);
            }
            if let Some(le) = u.ch4_len_env {
                core::ptr::write_volatile(REG_SOUND4CNT_L, le);
            }
            if let Some(pc) = u.ch4_poly_ctrl {
                core::ptr::write_volatile(REG_SOUND4CNT_H, pc);
            }
            core::ptr::write_volatile(REG_SOUNDCNT_L, u.soundcnt_l);
        }
        // Clear one-shot register triggers after committing:
        self.pending_cgb.ch1_sweep = None;
        self.pending_cgb.ch1_duty_len_env = None;
        self.pending_cgb.ch1_freq_ctrl = None;
        self.pending_cgb.ch2_duty_len_env = None;
        self.pending_cgb.ch2_freq_ctrl = None;
        self.pending_cgb.ch3_wave_ram = None;
        self.pending_cgb.ch3_enable = None;
        self.pending_cgb.ch3_len_vol = None;
        self.pending_cgb.ch3_freq_ctrl = None;
        self.pending_cgb.ch4_len_env = None;
        self.pending_cgb.ch4_poly_ctrl = None;
    }

    pub fn non_silent_frames(&self) -> u32 {
        self.non_silent_frames
    }

    #[allow(dead_code)]
    pub fn is_bgm_playing(&self) -> bool {
        self.engine.is_player_playing(0)
    }

    fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::Request(req) => self.apply_request(req),
            AudioCommand::Fade { speed, up } => {
                if up {
                    self.engine.fade_in(0, u16::from(speed));
                } else {
                    self.engine.fade_out(0, u16::from(speed), false);
                }
            }
            AudioCommand::Pause => self.engine.stop_player(0),
            AudioCommand::Resume => self.engine.continue_player(0),
            AudioCommand::StopAll => self.engine.stop_all(),
            AudioCommand::PolledFanfare => {}
            AudioCommand::ClearCrySongs => self.engine.clear_cry_songs(),
            AudioCommand::StopCryAndClearSongs => self.engine.stop_cry_and_clear_songs(),
            AudioCommand::StopPlayer(p) => self.engine.stop_player(usize::from(p)),
            AudioCommand::BgmVolume(vol) => self.engine.volume_control(0, 0xFFFF, vol),
            AudioCommand::SuspendTasks(_)
            | AudioCommand::PreviewMusic { .. }
            | AudioCommand::PreviewSound { .. }
            | AudioCommand::PreviewCry { .. } => {}
        }
    }

    fn apply_request(&mut self, req: SfxRequest) {
        match req.source {
            SfxSource::PlayBgm => {
                if req.id == 0 {
                    self.engine.stop_player(0);
                } else {
                    self.engine.start_or_change_song(req.id);
                }
            }
            SfxSource::PlayFanfare => {
                self.engine.start_song(req.id);
            }
            SfxSource::PlaySe
            | SfxSource::PannedSe
            | SfxSource::MoveAnim
            | SfxSource::BallAnim
            | SfxSource::Battle
            | SfxSource::LoopSe => {
                if self.engine.start_song(req.id) {
                    if let Some(pan) = req.pan {
                        if let Some((_, ms, _)) = self.bank.song_entry(req.id) {
                            let p_idx = usize::from(ms);
                            self.engine.imm_init_player(p_idx);
                            self.engine.panpot_control(p_idx, 0xFFFF, pan);
                        }
                    }
                }
            }
            SfxSource::LoopSeStop => {
                self.engine.stop_song(req.id);
            }
            SfxSource::StopSePlayers => {
                self.engine.stop_player(1);
                self.engine.stop_player(2);
            }
            SfxSource::SePanpot => {
                if let Some(pan) = req.pan {
                    self.engine.panpot_control(1, 0xFFFF, pan);
                    self.engine.panpot_control(2, 0xFFFF, pan);
                }
            }
            SfxSource::Cry
            | SfxSource::CryNoDuckingRs
            | SfxSource::CryReleaseDouble
            | SfxSource::ScriptCry => {
                let params = req.cry_params();
                let pan = req.pan.unwrap_or(0);
                self.engine.play_cry_with_params(req.id, pan, params, 10);
            }
            SfxSource::CryStopClear => {
                self.engine.stop_cry_and_clear_songs();
            }
            SfxSource::CryPollStopClear => {
                if self.engine.is_cry_playing() {
                    self.engine.clear_cry_songs();
                } else {
                    self.engine.stop_cry_and_clear_songs();
                }
            }
            SfxSource::BgmPause => self.engine.stop_player(0),
            SfxSource::BgmResume => self.engine.continue_player(0),
        }
    }
}
