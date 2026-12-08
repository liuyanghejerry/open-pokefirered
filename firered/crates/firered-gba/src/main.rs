#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(optimize_attribute)]

extern crate alloc;

#[alloc_error_handler]
fn gba_alloc_error(layout: core::alloc::Layout) -> ! {
    let sp: usize;
    unsafe { core::arch::asm!("mov {}, sp", out(reg) sp) };
    let mut pcs = [0u32; 16];
    let mut count = 0usize;
    let mut p = sp & !3;
    while p < 0x0300_7F00 && count < pcs.len() {
        let w = unsafe { (p as *const u32).read_volatile() };
        if (0x0800_0000..0x0A00_0000).contains(&w) && (w & 1) == 1 {
            let pc = w & !1;
            if count == 0 || pcs[count - 1] != pc {
                pcs[count] = pc;
                count += 1;
            }
        }
        p += 4;
    }
    agb::println!(
        "[OOM] size={} align={} free_ewram={}B sp=0x{:08x}",
        layout.size(),
        layout.align(),
        heap_probe::max_contiguous_free_ewram(),
        sp
    );
    for (i, &pc) in pcs[..count].iter().enumerate() {
        agb::println!("[OOM-BT] #{}=0x{:08x}", i, pc);
    }
    panic!("OOM size={} align={}", layout.size(), layout.align());
}

mod audio_hw;
#[cfg(feature = "autopilot")]
mod autopilot;
mod flash_save;
mod heap_probe;
mod video_hw;

use agb::input::{Button, ButtonController};
use alloc::boxed::Box;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_app::boot::Root;

/// Route `log` macros to mGBA's debug register (`0x04FF_FA00`).
struct GbaLogger;

impl log::Log for GbaLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        agb::println!("[{}] {}", record.level(), record.args());
    }
    fn flush(&self) {}
}

static LOGGER: GbaLogger = GbaLogger;

static mut RNG_CALL_COUNT: u32 = 0;

getrandom::register_custom_getrandom!(custom_getrandom);

fn custom_getrandom(dest: &mut [u8]) -> Result<(), getrandom::Error> {
    let mut i = 0;
    while i < dest.len() {
        let n = unsafe {
            let c = RNG_CALL_COUNT;
            RNG_CALL_COUNT = c.wrapping_add(1);
            c
        };
        let t = profile_now() as u32;
        let z = (agb::rng::next_i32() as u32)
            ^ n.wrapping_mul(0x9E37_79B9)
            ^ t.rotate_left(13);
        let bytes = z.to_le_bytes();
        let take = core::cmp::min(4, dest.len() - i);
        dest[i..i + take].copy_from_slice(&bytes[..take]);
        i += take;
    }
    Ok(())
}

// ── 32-bit Hardware Timer 2 + Timer 3 Cascade (`16.78 MHz / 64`, `4,389` ticks = `280,896` cycles/frame) ──
const REG_TM2CNT_L: *mut u16 = 0x0400_0108 as *mut u16;
const REG_TM2CNT_H: *mut u16 = 0x0400_010A as *mut u16;
const REG_TM3CNT_L: *mut u16 = 0x0400_010C as *mut u16;
const REG_TM3CNT_H: *mut u16 = 0x0400_010E as *mut u16;
const REG_VCOUNT: *const u16 = 0x0400_0006 as *const u16;

#[inline]
fn profile_timer_start() {
    unsafe {
        core::ptr::write_volatile(REG_TM2CNT_H, 0);
        core::ptr::write_volatile(REG_TM3CNT_H, 0);
        core::ptr::write_volatile(REG_TM2CNT_L, 0);
        core::ptr::write_volatile(REG_TM3CNT_L, 0);
        core::ptr::write_volatile(REG_TM3CNT_H, 0x0084); // Enable + Count-Up Cascade on Timer 2 overflow
        core::ptr::write_volatile(REG_TM2CNT_H, 0x0081); // Enable + CPU/64 prescaler
    }
}

#[inline]
pub fn profile_now() -> u16 {
    unsafe { core::ptr::read_volatile(REG_TM2CNT_L) }
}

#[inline]
pub fn profile_now32() -> u32 {
    unsafe {
        let mut hi1 = core::ptr::read_volatile(REG_TM3CNT_L) as u32;
        let mut lo = core::ptr::read_volatile(REG_TM2CNT_L) as u32;
        let hi2 = core::ptr::read_volatile(REG_TM3CNT_L) as u32;
        if hi1 != hi2 {
            hi1 = hi2;
            lo = core::ptr::read_volatile(REG_TM2CNT_L) as u32;
        }
        (hi1 << 16) | lo
    }
}

#[inline]
fn is_vblank() -> bool {
    unsafe { core::ptr::read_volatile(REG_VCOUNT) >= 160 }
}

#[cfg(feature = "profiling")]
#[derive(Default)]
struct FrameProfiler {
    frames: u32,
    sim_ticks: u32,
    wall_start_tick: Option<u32>,
    update_ticks: u64,
    draw_ticks: u64,
    audio_ticks: u64,
    vblank_commit_ticks: u64,
    active_ticks: u64,
    max_active_ticks: u32,
}

#[cfg(feature = "profiling")]
impl FrameProfiler {
    fn record(&mut self, wall_now: u32, sim_steps: u32, upd: u32, draw: u32, aud: u32, commit: u32) {
        if self.wall_start_tick.is_none() {
            self.wall_start_tick = Some(wall_now.wrapping_sub(upd + draw + aud + commit));
        }
        let active = upd
            .saturating_add(draw)
            .saturating_add(aud)
            .saturating_add(commit);
        self.frames += 1;
        self.sim_ticks += sim_steps;
        self.update_ticks += u64::from(upd);
        self.draw_ticks += u64::from(draw);
        self.audio_ticks += u64::from(aud);
        self.vblank_commit_ticks += u64::from(commit);
        self.active_ticks += u64::from(active);
        self.max_active_ticks = self.max_active_ticks.max(active);
    }

    fn report_and_reset(
        &mut self,
        frame: u32,
        wall_now: u32,
        phase: &str,
        mode: video_hw::VideoMode,
        min_free_heap: usize,
        stack_used: usize,
    ) {
        let n = u64::from(self.frames.max(1));
        let avg_ticks = self.active_ticks / n;
        let avg_cycles = avg_ticks * 64;
        let max_cycles = u64::from(self.max_active_ticks) * 64;
        let wall_ticks = u64::from(
            wall_now.wrapping_sub(self.wall_start_tick.unwrap_or(wall_now)),
        )
        .max(1);
        let wall_cycles = wall_ticks * 64;
        let fps_x10 = (n * 167_772_160) / wall_cycles;
        let sim_hz_x10 = (u64::from(self.sim_ticks.max(1)) * 167_772_160) / wall_cycles;
        let mode_str = match mode {
            video_hw::VideoMode::Mode0Field
            | video_hw::VideoMode::Mode0Title
            | video_hw::VideoMode::Mode0Intro => "mode0",
            video_hw::VideoMode::Mode0Battle => "mode0-btl",
            video_hw::VideoMode::Mode3Bitmap => "mode3",
            video_hw::VideoMode::Uninit => "init",
        };
        agb::println!(
            "[PROF] f={} phase={} video={} fps={}.{} hz={}.{} upd_t={} draw_t={} aud_t={} vbl_t={} avg_cyc={} max_cyc={} min_free_ewram={}B stack_peak={}B",
            frame,
            phase,
            mode_str,
            fps_x10 / 10,
            fps_x10 % 10,
            sim_hz_x10 / 10,
            sim_hz_x10 % 10,
            self.update_ticks / n,
            self.draw_ticks / n,
            self.audio_ticks / n,
            self.vblank_commit_ticks / n,
            avg_cycles,
            max_cycles,
            min_free_heap,
            stack_used
        );
        *self = Self::default();
        self.wall_start_tick = Some(wall_now);
    }
}

// ── Native 32-bit Zero-Waitstate IWRAM Hardware Stack (`__iwram_end .. 0x0300_7F00`, ~30.4 KiB) ──
const IWRAM_STACK_TOP: usize = 0x0300_7F00;

unsafe extern "C" {
    static __iwram_end: u8;
}

#[cfg(feature = "profiling")]
fn paint_iwram_stack_canary() {
    unsafe {
        let low = (core::ptr::addr_of!(__iwram_end) as usize + 3) & !3;
        let cur_sp: usize;
        core::arch::asm!("mov {}, sp", out(reg) cur_sp);
        let high = cur_sp.saturating_sub(256) & !3;
        let mut p = low as *mut u32;
        while (p as usize) < high {
            p.write_volatile(0xA5A5_A5A5);
            p = p.add(1);
        }
    }
}

#[cfg(feature = "profiling")]
fn stack_peak_bytes() -> usize {
    let low = (core::ptr::addr_of!(__iwram_end) as usize + 3) & !3;
    let total_words = IWRAM_STACK_TOP.saturating_sub(low) / 4;
    let base = low as *const u32;
    let untouched_words = (0..total_words)
        .take_while(|&i| unsafe { base.add(i).read_volatile() == 0xA5A5_A5A5 })
        .count();
    (total_words - untouched_words) * 4
}

#[inline(never)]
fn construct_root() -> Box<Root> {
    Box::new(
        Root::for_map("PalletTown_PlayersHouse_2F", false)
            .expect("PalletTown_PlayersHouse_2F embedded map"),
    )
}

#[agb::entry]
fn main(_gba: agb::Gba) -> ! {
    #[cfg(feature = "profiling")]
    paint_iwram_stack_canary();
    game_main()
}

#[inline(never)]
fn game_main() -> ! {
    // 1. Configure cartridge waitstates + ROM prefetch + Flash 1M `.sav` backend BEFORE booting Root:
    flash_save::install_save_backend();
    profile_timer_start();

    let vblank = agb::interrupt::VBlank::get();
    let mut buttons = ButtonController::new();

    let _ = unsafe { log::set_logger_racy(&LOGGER) };
    unsafe { log::set_max_level_racy(log::LevelFilter::Warn) };

    agb::println!("[BOOT] firered-gba starting...");

    // 2. Pin the single 150 KiB Mode 3 FrameBuffer at the bottom of EWRAM heap BEFORE
    //    constructing `Root`, then seal `agb`'s bump tail with a 16-byte sentinel so
    //    `agb`'s unchecked `is_block_at_end` grow bug can never wrap `0x0204_0000`!
    video_hw::init_shared_mode3_framebuffer();
    heap_probe::seal_agb_bump_tail_and_init_probe();
    #[cfg(feature = "profiling")]
    let free_after_fb = heap_probe::max_contiguous_free_ewram();

    // 3. Allocate permanent hardware audio + video drivers BEFORE `Root` so transient
    //    `BootScreens` / `MainMenu` / `IntroScene` allocations sit at the top of EWRAM
    //    and coalesce cleanly with the bump pointer when dropped!
    let mut audio = audio_hw::GbaAudioDriver::new_boxed();
    #[cfg(feature = "profiling")]
    let free_after_audio = heap_probe::max_contiguous_free_ewram();
    let mut video = video_hw::VideoPresenter::new_boxed();
    #[cfg(feature = "profiling")]
    let free_after_video = heap_probe::max_contiguous_free_ewram();
    let mut root = construct_root();
    root.sound_bus_mut().enable_external_audio();
    let mut input_state = InputState::new();

    #[cfg(feature = "autopilot")]
    let mut autopilot = autopilot::AutopilotDriver::new();

    #[cfg(feature = "profiling")]
    let mut profiler = FrameProfiler::default();
    #[cfg(feature = "profiling")]
    let mut min_free_heap: usize = usize::MAX;

    #[cfg(feature = "profiling")]
    agb::println!(
        "[BOOT] firered-gba ready (after_fb={}B after_aud={}B after_vid={}B free_ewram={}B stack_peak={}B game_sz={}B title_sz={}B battle_sz={}B)",
        free_after_fb,
        free_after_audio,
        free_after_video,
        heap_probe::max_contiguous_free_ewram(),
        stack_peak_bytes(),
        core::mem::size_of::<firered_app::game::FireRedGame>(),
        core::mem::size_of::<firered_app::title::TitleScreen>(),
        core::mem::size_of::<firered_app::battle::Battle>()
    );
    #[cfg(not(feature = "profiling"))]
    agb::println!("[BOOT] firered-gba ready");

    let mut frame: u32 = 0;
    let mut last_vbl: u32 = audio_hw::vblank_count();
    #[cfg(not(feature = "autopilot"))]
    let mut prev_video_mode = video.active_mode();
    #[cfg(not(feature = "autopilot"))]
    let mut prev_sim_steps: u32 = 1;

    loop {
        // Always synchronize to at least the next hardware VBlank (`<= 59.73 FPS`),
        // looping on `audio_hw::vblank_count()` so `agb`'s latched `has_vblanked`
        // flag from a previous multi-VBlank frame can never return mid-scanline.
        while audio_hw::vblank_count() == last_vbl {
            vblank.wait_for_vblank();
        }
        if video.has_mode0_pending() && !is_vblank() {
            let cur_vbl = audio_hw::vblank_count();
            while audio_hw::vblank_count() == cur_vbl {
                vblank.wait_for_vblank();
            }
        }
        let vbl_now = audio_hw::vblank_count();
        let _vbl_delta = vbl_now.wrapping_sub(last_vbl).max(1);
        last_vbl = vbl_now;

        let t_vbl0 = profile_now32();

        video.commit_vblank(&root);

        #[cfg(feature = "profiling")]
        let t_vbl1 = profile_now32();

        // Sample hardware keypad (and optional E2E autopilot):
        input_state.begin_frame();
        input_state.set_from_bitmask(0);
        buttons.update();
        if buttons.is_pressed(Button::A) {
            input_state.press(GbButton::A);
        }
        if buttons.is_pressed(Button::B) {
            input_state.press(GbButton::B);
        }
        if buttons.is_pressed(Button::Start) {
            input_state.press(GbButton::Start);
        }
        if buttons.is_pressed(Button::Select) {
            input_state.press(GbButton::Select);
        }
        if buttons.is_pressed(Button::Up) {
            input_state.press(GbButton::Up);
        }
        if buttons.is_pressed(Button::Down) {
            input_state.press(GbButton::Down);
        }
        if buttons.is_pressed(Button::Left) {
            input_state.press(GbButton::Left);
        }
        if buttons.is_pressed(Button::Right) {
            input_state.press(GbButton::Right);
        }
        if buttons.is_pressed(Button::L) {
            input_state.press(GbButton::L);
        }
        if buttons.is_pressed(Button::R) {
            input_state.press(GbButton::R);
        }

        #[cfg(feature = "autopilot")]
        autopilot.drive(
            &root,
            frame,
            &mut input_state,
            video.mode0_frames,
            video.mode3_frames,
            audio.non_silent_frames(),
        );

        // 1. Gameplay Tick (`CB2` + `RunTasks` + `AnimateSprites`):
        //    On real interactive GBA builds (`not(autopilot)`), catch up at most 2 VBlanks
        //    so `30..60 FPS` runs at 1.0x 59.73 Hz speed, while mode switches or one-time
        //    scene loads (`_vbl_delta > 3`) and consecutive multi-step frames reset to 1 step
        //    to prevent self-sustaining catch-up snowballs.
        #[cfg(feature = "profiling")]
        let t_upd0 = profile_now32();
        #[cfg(not(feature = "autopilot"))]
        let sim_steps = {
            let cur_mode = video.active_mode();
            let mode_switched = cur_mode != prev_video_mode;
            prev_video_mode = cur_mode;
            let steps = if mode_switched || _vbl_delta > 3 || (prev_sim_steps >= 2 && _vbl_delta >= 3) {
                1
            } else {
                _vbl_delta.min(2)
            };
            prev_sim_steps = steps;
            steps
        };
        #[cfg(feature = "autopilot")]
        let sim_steps = 1u32;

        root.tick(&input_state);
        for _ in 1..sim_steps {
            input_state.begin_frame(); // Clear `just_pressed` so button taps never double-fire!
            root.tick(&input_state);
        }
        #[cfg(feature = "profiling")]
        let t_upd1 = profile_now32();

        // 2. Video Staging (Mode 0 PPU screenblocks/OAM or Mode 3 FrameBuffer):
        video.prepare_frame(&mut root);
        #[cfg(feature = "profiling")]
        let t_draw1 = profile_now32();

        // 3. Sappy/m4a Sequencer + 8-VBlank Hardware Ring-Buffer PCM Synthesis (`13,379 Hz`):
        audio.pump_to_vblank(t_vbl0, root.sound_bus_mut());
        #[cfg(feature = "profiling")]
        let t_aud1 = profile_now32();

        #[cfg(feature = "profiling")]
        {
            min_free_heap = min_free_heap.min(heap_probe::max_contiguous_free_ewram());
            profiler.record(
                t_aud1,
                sim_steps,
                t_upd1.wrapping_sub(t_upd0),
                t_draw1.wrapping_sub(t_upd1),
                t_aud1.wrapping_sub(t_draw1),
                t_vbl1.wrapping_sub(t_vbl0),
            );
            if profiler.frames >= 120 {
                let st = root.gba_runtime_status();
                profiler.report_and_reset(
                    frame,
                    t_aud1,
                    st.phase,
                    video.active_mode(),
                    min_free_heap,
                    stack_peak_bytes(),
                );
            }
        }

        frame = frame.wrapping_add(sim_steps);
    }
}
