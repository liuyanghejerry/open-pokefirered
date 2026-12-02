//! Comprehensive deterministic performance, heap-allocation, struct-layout, and
//! GBA-budget benchmark suite for `open-pokefirered`.
//!
//! Runs completely headless and silent (no window, no audio device, no mutation
//! of `save.json`). Outputs structured JSON (`--json` or `--output PATH`) for
//! `firered/tools/perf_benchmark.py`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};
use dotzuki_renderer::window::GameLoop;
use firered_app::battle::Battle;
use firered_app::boot::Root;
use firered_app::double_battle::DoubleBattle;
use firered_app::game::FireRedGame;
use firered_app::sfx::SfxBus;
use firered_app::title::TitleScreen;
use firered_data::battle::TypeChart;
use firered_data::save::{PcBox, SaveState};
use firered_data::{Bag, EncounterTables, GameMap, IconDb, ItemDb, MapRegistry, Mon, Pokedex};

/// Real Game Boy Advance hardware limits (ARM7TDMI @ 16.78 MHz, 59.7275 Hz).
const GBA_CPU_HZ: u64 = 16_777_216;
const GBA_CYCLES_PER_FRAME: u64 = 280_896;
const GBA_EWRAM_BYTES: usize = 256 * 1024;
const GBA_EWRAM_HEAP_BUDGET_BYTES: usize = 160 * 1024;
const GBA_IWRAM_BYTES: usize = 32 * 1024;
const GBA_VRAM_BYTES: usize = 96 * 1024;
const GBA_ROM_MAX_BYTES: usize = 32 * 1024 * 1024;
const GBA_FLASH_SAV_BYTES: usize = 128 * 1024;
const FB_RGBA_BYTES: u64 = 240 * 160 * 4;

struct BenchAllocator;

static LIVE_BYTES: AtomicUsize = AtomicUsize::new(0);
static GLOBAL_PEAK_BYTES: AtomicUsize = AtomicUsize::new(0);
static WINDOW_BASE_LIVE: AtomicUsize = AtomicUsize::new(0);
static WINDOW_PEAK_LIVE: AtomicUsize = AtomicUsize::new(0);
static WINDOW_ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static WINDOW_DEALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static WINDOW_REALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static WINDOW_BYTES_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static WINDOW_LARGEST_ALLOC: AtomicUsize = AtomicUsize::new(0);
static WINDOW_EWRAM_VIOLATIONS: AtomicU64 = AtomicU64::new(0);

impl BenchAllocator {
    #[inline]
    fn record_add(size: usize) {
        let prev = LIVE_BYTES.fetch_add(size, Ordering::Relaxed);
        let cur = prev.saturating_add(size);
        GLOBAL_PEAK_BYTES.fetch_max(cur, Ordering::Relaxed);
        WINDOW_PEAK_LIVE.fetch_max(cur, Ordering::Relaxed);
        WINDOW_BYTES_ALLOCATED.fetch_add(size as u64, Ordering::Relaxed);
        WINDOW_LARGEST_ALLOC.fetch_max(size, Ordering::Relaxed);
        let base = WINDOW_BASE_LIVE.load(Ordering::Relaxed);
        if size > GBA_EWRAM_HEAP_BUDGET_BYTES
            || cur.saturating_sub(base) > GBA_EWRAM_HEAP_BUDGET_BYTES
        {
            WINDOW_EWRAM_VIOLATIONS.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[inline]
    fn record_sub(size: usize) {
        let _ = LIVE_BYTES.try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
            Some(v.saturating_sub(size))
        });
    }
}

unsafe impl GlobalAlloc for BenchAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            WINDOW_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            Self::record_add(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            WINDOW_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            Self::record_add(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        WINDOW_DEALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        Self::record_sub(layout.size());
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let out = unsafe { System.realloc(ptr, layout, new_size) };
        if !out.is_null() {
            WINDOW_REALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            if new_size >= layout.size() {
                Self::record_add(new_size - layout.size());
            } else {
                Self::record_sub(layout.size() - new_size);
            }
        }
        out
    }
}

#[global_allocator]
static ALLOC: BenchAllocator = BenchAllocator;

#[derive(Clone, Copy, Debug, Default)]
struct AllocSnapshot {
    base_live_bytes: usize,
    end_live_bytes: usize,
    peak_live_bytes: usize,
    peak_delta_bytes: usize,
    alloc_count: u64,
    dealloc_count: u64,
    realloc_count: u64,
    bytes_allocated: u64,
    largest_alloc_bytes: usize,
    ewram_160k_violations: u64,
}

fn reset_alloc_window() -> usize {
    let cur = LIVE_BYTES.load(Ordering::Relaxed);
    WINDOW_BASE_LIVE.store(cur, Ordering::Relaxed);
    WINDOW_PEAK_LIVE.store(cur, Ordering::Relaxed);
    WINDOW_ALLOC_COUNT.store(0, Ordering::Relaxed);
    WINDOW_DEALLOC_COUNT.store(0, Ordering::Relaxed);
    WINDOW_REALLOC_COUNT.store(0, Ordering::Relaxed);
    WINDOW_BYTES_ALLOCATED.store(0, Ordering::Relaxed);
    WINDOW_LARGEST_ALLOC.store(0, Ordering::Relaxed);
    WINDOW_EWRAM_VIOLATIONS.store(0, Ordering::Relaxed);
    cur
}

fn snapshot_alloc_window() -> AllocSnapshot {
    let base = WINDOW_BASE_LIVE.load(Ordering::Relaxed);
    let end = LIVE_BYTES.load(Ordering::Relaxed);
    let peak = WINDOW_PEAK_LIVE.load(Ordering::Relaxed).max(end);
    AllocSnapshot {
        base_live_bytes: base,
        end_live_bytes: end,
        peak_live_bytes: peak,
        peak_delta_bytes: peak.saturating_sub(base),
        alloc_count: WINDOW_ALLOC_COUNT.load(Ordering::Relaxed),
        dealloc_count: WINDOW_DEALLOC_COUNT.load(Ordering::Relaxed),
        realloc_count: WINDOW_REALLOC_COUNT.load(Ordering::Relaxed),
        bytes_allocated: WINDOW_BYTES_ALLOCATED.load(Ordering::Relaxed),
        largest_alloc_bytes: WINDOW_LARGEST_ALLOC.load(Ordering::Relaxed),
        ewram_160k_violations: WINDOW_EWRAM_VIOLATIONS.load(Ordering::Relaxed),
    }
}

fn read_linux_rss_kib() -> (Option<u64>, Option<u64>) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return (None, None);
    };
    let mut rss = None;
    let mut hwm = None;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            rss = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            hwm = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        }
    }
    (rss, hwm)
}

/// Transparent ARM7TDMI (16.78 MHz, zero data cache, 16-bit EWRAM 2/2/4 waitstates)
/// cycle estimate from host execution time, heap traffic, and framebuffer touches.
fn estimate_arm7_cycles(host_us: f64, bytes_allocated: f64, alloc_count: f64, fb_touches: f64) -> u64 {
    let host_ns = host_us * 1000.0;
    let alu_cycles = host_ns * 2.2;
    let ewram_bus_cycles = ((bytes_allocated + fb_touches) / 4.0) * 6.0;
    let allocator_cycles = alloc_count * 140.0;
    (alu_cycles + ewram_bus_cycles + allocator_cycles).round() as u64
}

fn timing_summary(
    samples_us: &[f64],
    alloc_counts: &[u64],
    alloc_bytes: &[u64],
    fb_bytes_per_iter: f64,
) -> serde_json::Value {
    assert!(!samples_us.is_empty(), "samples_us must not be empty");
    let n = samples_us.len();
    let mut sorted = samples_us.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mean_us = samples_us.iter().sum::<f64>() / n as f64;
    let p50_us = sorted[n / 2];
    let p95_us = sorted[(n * 95 / 100).min(n - 1)];
    let p99_us = sorted[(n * 99 / 100).min(n - 1)];
    let max_us = sorted[n - 1];

    let mean_alloc_count = if alloc_counts.is_empty() {
        0.0
    } else {
        alloc_counts.iter().sum::<u64>() as f64 / alloc_counts.len() as f64
    };
    let mean_alloc_bytes = if alloc_bytes.is_empty() {
        0.0
    } else {
        alloc_bytes.iter().sum::<u64>() as f64 / alloc_bytes.len() as f64
    };

    let est_cycles_mean =
        estimate_arm7_cycles(mean_us, mean_alloc_bytes, mean_alloc_count, fb_bytes_per_iter);
    let est_cycles_p95 =
        estimate_arm7_cycles(p95_us, mean_alloc_bytes, mean_alloc_count, fb_bytes_per_iter);

    serde_json::json!({
        "samples": n,
        "mean_us": (mean_us * 100.0).round() / 100.0,
        "p50_us": (p50_us * 100.0).round() / 100.0,
        "p95_us": (p95_us * 100.0).round() / 100.0,
        "p99_us": (p99_us * 100.0).round() / 100.0,
        "max_us": (max_us * 100.0).round() / 100.0,
        "allocs_per_iter": (mean_alloc_count * 100.0).round() / 100.0,
        "bytes_allocated_per_iter": mean_alloc_bytes.round() as u64,
        "est_arm7_cycles_mean": est_cycles_mean,
        "est_arm7_cycles_p95": est_cycles_p95,
        "est_gba_frame_budget_pct": ((est_cycles_mean as f64 / GBA_CYCLES_PER_FRAME as f64) * 1000.0).round() / 10.0,
    })
}

fn alloc_json(snap: AllocSnapshot) -> serde_json::Value {
    serde_json::json!({
        "base_live_bytes": snap.base_live_bytes,
        "end_live_bytes": snap.end_live_bytes,
        "net_retained_bytes": snap.end_live_bytes.saturating_sub(snap.base_live_bytes),
        "peak_live_bytes": snap.peak_live_bytes,
        "peak_delta_bytes": snap.peak_delta_bytes,
        "alloc_count": snap.alloc_count,
        "dealloc_count": snap.dealloc_count,
        "realloc_count": snap.realloc_count,
        "bytes_allocated_total": snap.bytes_allocated,
        "largest_alloc_bytes": snap.largest_alloc_bytes,
        "ewram_160k_violations": snap.ewram_160k_violations,
    })
}

fn set_buttons(input: &mut InputState, held: &[GbButton]) {
    input.begin_frame();
    for btn in GbButton::ALL {
        let want = held.contains(&btn);
        if want && !input.is_held(btn) {
            input.press(btn);
        } else if !want && input.is_held(btn) {
            input.release(btn);
        }
    }
}

fn audit_struct_sizes() -> serde_json::Value {
    macro_rules! entry {
        ($ty:ty, $label:expr) => {{
            let sz = std::mem::size_of::<$ty>();
            let al = std::mem::align_of::<$ty>();
            serde_json::json!({
                "type": $label,
                "size_bytes": sz,
                "align_bytes": al,
                "pct_of_gba_ewram_256k": ((sz as f64 / GBA_EWRAM_BYTES as f64) * 1000.0).round() / 10.0,
                "fits_gba_iwram_32k_stack": sz <= 8 * 1024,
            })
        }};
    }
    serde_json::json!([
        entry!(FireRedGame, "FireRedGame"),
        entry!(TitleScreen, "TitleScreen"),
        entry!(Root, "boot::Root"),
        entry!(Battle, "Battle (Single)"),
        entry!(DoubleBattle, "DoubleBattle (2v2)"),
        entry!(SfxBus, "SfxBus"),
        entry!(SaveState, "SaveState"),
        entry!(Mon, "Mon"),
        entry!(PcBox, "PcBox"),
        entry!(Bag, "Bag"),
        entry!(Pokedex, "Pokedex"),
        entry!(IconDb, "IconDb"),
        entry!(EncounterTables, "EncounterTables"),
        entry!(MapRegistry, "MapRegistry"),
        entry!(GameMap, "GameMap"),
        entry!(FrameBuffer, "FrameBuffer (header)"),
        entry!(InputState, "InputState"),
    ])
}

fn measure_cold_boot() -> (serde_json::Value, Pokedex, TypeChart, FireRedGame) {
    let (rss_before, _) = read_linux_rss_kib();

    reset_alloc_window();
    let t0 = Instant::now();
    let dex = Pokedex::load();
    black_box(&dex);
    let dex_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let dex_alloc = snapshot_alloc_window();

    reset_alloc_window();
    let t0 = Instant::now();
    let icons = IconDb::load(&dex);
    black_box(&icons);
    let icons_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let icons_alloc = snapshot_alloc_window();
    drop(icons);

    reset_alloc_window();
    let t0 = Instant::now();
    let encounters = EncounterTables::load();
    black_box(&encounters);
    let enc_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let enc_alloc = snapshot_alloc_window();
    drop(encounters);

    reset_alloc_window();
    let t0 = Instant::now();
    let chart = TypeChart::load();
    black_box(&chart);
    let chart_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let chart_alloc = snapshot_alloc_window();

    reset_alloc_window();
    let t0 = Instant::now();
    let registry = MapRegistry::load_all();
    black_box(&registry);
    let reg_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let reg_alloc = snapshot_alloc_window();
    drop(registry);

    reset_alloc_window();
    let t0 = Instant::now();
    let game_for_title = FireRedGame::new("PalletTown").expect("PalletTown loads");
    let game_new_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let game_new_alloc = snapshot_alloc_window();

    reset_alloc_window();
    let t0 = Instant::now();
    let mut root = Root::from_title(game_for_title);
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let input = InputState::new();
    GameLoop::update(&mut root, &input);
    root.draw_frame(&mut fb);
    black_box(&fb);
    let title_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let title_alloc = snapshot_alloc_window();
    drop(root);

    let game = FireRedGame::new("PalletTown").expect("PalletTown loads");
    let (rss_after, hwm_after) = read_linux_rss_kib();

    let json = serde_json::json!({
        "rss_before_kib": rss_before,
        "rss_after_kib": rss_after,
        "vm_hwm_kib": hwm_after,
        "phases": {
            "pokedex_load": { "wall_us": (dex_us * 100.0).round() / 100.0, "alloc": alloc_json(dex_alloc) },
            "icondb_load": { "wall_us": (icons_us * 100.0).round() / 100.0, "alloc": alloc_json(icons_alloc) },
            "encounters_load": { "wall_us": (enc_us * 100.0).round() / 100.0, "alloc": alloc_json(enc_alloc) },
            "typechart_load": { "wall_us": (chart_us * 100.0).round() / 100.0, "alloc": alloc_json(chart_alloc) },
            "map_registry_load_all": { "wall_us": (reg_us * 100.0).round() / 100.0, "alloc": alloc_json(reg_alloc) },
            "firered_game_new": { "wall_us": (game_new_us * 100.0).round() / 100.0, "alloc": alloc_json(game_new_alloc) },
            "title_root_first_frame": { "wall_us": (title_us * 100.0).round() / 100.0, "alloc": alloc_json(title_alloc) },
        }
    });
    (json, dex, chart, game)
}

fn build_rich_save(dex: &Pokedex, base_save: &SaveState, boxed_count: usize) -> SaveState {
    let mut s = base_save.clone();
    s.player_name = "RED".into();
    s.rival_name = "BLUE".into();
    s.trainer_id = 0x1234_5678;
    s.money = 125_000;
    s.coins = 4_500;
    s.berry_powder = 2_500;
    s.map = "PalletTown".into();
    s.x = 6;
    s.y = 8;
    s.facing = 0;

    let party_specs: &[(&str, u8, &[&str], Option<&str>)] = &[
        ("CHARIZARD", 62, &["FLAMETHROWER", "SLASH", "FLY", "DRAGON_CLAW"], Some("CHARCOAL")),
        ("BLASTOISE", 60, &["SURF", "ICE_BEAM", "BITE", "PROTECT"], Some("MYSTIC_WATER")),
        ("VENUSAUR", 60, &["RAZOR_LEAF", "SLUDGE_BOMB", "SLEEP_POWDER", "GROWTH"], Some("MIRACLE_SEED")),
        ("PIKACHU", 58, &["THUNDERBOLT", "QUICK_ATTACK", "THUNDER_WAVE", "DOUBLE_TEAM"], Some("LIGHT_BALL")),
        ("SNORLAX", 57, &["BODY_SLAM", "REST", "SHADOW_BALL", "BRICK_BREAK"], Some("LEFTOVERS")),
        ("ALAKAZAM", 59, &["PSYCHIC", "CALM_MIND", "RECOVER", "REFLECT"], Some("TWISTED_SPOON")),
    ];
    s.party = party_specs
        .iter()
        .enumerate()
        .map(|(idx, (sp, lv, moves, item))| {
            let mut m = Mon::new_with_ivs(dex, sp, *lv, moves, [28, 25, 24, 29, 30, 26]);
            m.ot_id = s.trainer_id;
            m.ot_name = "RED".into();
            m.personality = 0x9000_1000u32.wrapping_add((idx as u32) * 7919);
            m.held_item = item.map(str::to_string);
            m.friendship = 220;
            m
        })
        .collect();

    let items_db = ItemDb::shared();
    let mut bag = Bag::default();
    for (item, qty) in [
        ("MAX_POTION", 25),
        ("FULL_RESTORE", 15),
        ("REVIVE", 10),
        ("MAX_REPEL", 20),
        ("RARE_CANDY", 10),
        ("ULTRA_BALL", 40),
        ("GREAT_BALL", 25),
        ("POKE_BALL", 15),
        ("BERRY_POUCH", 1),
        ("TM_CASE", 1),
        ("BICYCLE", 1),
        ("FAME_CHECKER", 1),
        ("TEACHY_TV", 1),
        ("VS_SEEKER", 1),
        ("ORAN_BERRY", 12),
        ("SITRUS_BERRY", 8),
        ("LUM_BERRY", 5),
        ("TM24", 1),
        ("TM26", 1),
        ("TM35", 1),
        ("HM01", 1),
        ("HM03", 1),
    ] {
        let _ = bag.add_with_items(items_db, item, qty);
    }
    s.bag = bag;

    for flag in [
        "FLAG_SYS_POKEDEX_GET",
        "FLAG_SYS_POKEMON_GET",
        "FLAG_SYS_B_DASH",
        "FLAG_SYS_NOT_SOMEONES_PC",
        "FLAG_GOT_BICYCLE",
        "FLAG_WORLD_MAP_PALLET_TOWN",
        "FLAG_WORLD_MAP_VIRIDIAN_CITY",
    ] {
        if !s.flags.iter().any(|f| f == flag) {
            s.flags.push(flag.into());
        }
    }

    let kanto_pool = [
        "BULBASAUR", "IVYSAUR", "VENUSAUR", "CHARMANDER", "CHARMELEON", "CHARIZARD",
        "SQUIRTLE", "WARTORTLE", "BLASTOISE", "PIKACHU", "RAICHU", "PIDGEOT",
        "NIDOKING", "NIDOQUEEN", "ARCANINE", "ALAKAZAM", "MACHAMP", "GENGAR",
        "GYARADOS", "LAPRAS", "VAPOREON", "JOLTEON", "FLAREON", "SNORLAX", "DRAGONITE",
    ];
    s.dex_seen.clear();
    s.dex_caught.clear();
    for sp in kanto_pool {
        s.dex_seen.push(sp.into());
        s.dex_caught.push(sp.into());
    }

    s.pc_boxes.clear();
    let mut remaining = boxed_count;
    for box_idx in 0..14 {
        let take = remaining.min(30);
        remaining = remaining.saturating_sub(take);
        let mut mons = Vec::with_capacity(take);
        let mut positions = Vec::with_capacity(take);
        for slot in 0..take {
            let sp = kanto_pool[(box_idx * 30 + slot) % kanto_pool.len()];
            let lv = 15 + ((box_idx * 3 + slot) % 50) as u8;
            let mut m = Mon::new_with_ivs(dex, sp, lv, &["TACKLE", "SURF"], [15, 16, 17, 18, 19, 20]);
            m.ot_id = s.trainer_id;
            m.ot_name = "RED".into();
            m.personality = 0xA5A5_0000u32.wrapping_add((box_idx * 30 + slot) as u32 * 131);
            mons.push(m);
            positions.push(slot as u8);
        }
        s.pc_boxes.push(PcBox {
            name: format!("BOX{}", box_idx + 1),
            wallpaper: (box_idx % 16) as u8,
            mons,
            slot_positions: positions,
        });
    }
    s
}

fn run_game_window<F>(
    game: &mut FireRedGame,
    fb: &mut FrameBuffer,
    warmup_frames: usize,
    measured_frames: usize,
    mut schedule: F,
) -> serde_json::Value
where
    F: FnMut(usize) -> &'static [GbButton],
{
    let mut input = InputState::new();
    for f in 0..warmup_frames {
        set_buttons(&mut input, schedule(f));
        game.update(&input);
        game.draw(fb);
    }

    let mut update_us = Vec::with_capacity(measured_frames);
    let mut update_allocs = Vec::with_capacity(measured_frames);
    let mut update_bytes = Vec::with_capacity(measured_frames);
    let mut draw_us = Vec::with_capacity(measured_frames);
    let mut draw_allocs = Vec::with_capacity(measured_frames);
    let mut draw_bytes = Vec::with_capacity(measured_frames);
    let mut total_us = Vec::with_capacity(measured_frames);
    let mut total_allocs = Vec::with_capacity(measured_frames);
    let mut total_bytes = Vec::with_capacity(measured_frames);

    let overall_base = LIVE_BYTES.load(Ordering::Relaxed);
    let mut overall_peak = overall_base;
    let mut ewram_violations_total = 0u64;

    for f in 0..measured_frames {
        set_buttons(&mut input, schedule(warmup_frames + f));

        reset_alloc_window();
        let t_up = Instant::now();
        game.update(&input);
        let u_us = t_up.elapsed().as_secs_f64() * 1_000_000.0;
        let u_snap = snapshot_alloc_window();
        overall_peak = overall_peak.max(u_snap.peak_live_bytes);
        ewram_violations_total += u_snap.ewram_160k_violations;

        reset_alloc_window();
        let t_dr = Instant::now();
        game.draw(fb);
        black_box(&fb.data);
        let d_us = t_dr.elapsed().as_secs_f64() * 1_000_000.0;
        let d_snap = snapshot_alloc_window();
        overall_peak = overall_peak.max(d_snap.peak_live_bytes);
        ewram_violations_total += d_snap.ewram_160k_violations;

        update_us.push(u_us);
        update_allocs.push(u_snap.alloc_count);
        update_bytes.push(u_snap.bytes_allocated);

        draw_us.push(d_us);
        draw_allocs.push(d_snap.alloc_count);
        draw_bytes.push(d_snap.bytes_allocated);

        total_us.push(u_us + d_us);
        total_allocs.push(u_snap.alloc_count + d_snap.alloc_count);
        total_bytes.push(u_snap.bytes_allocated + d_snap.bytes_allocated);
    }

    serde_json::json!({
        "frames": measured_frames,
        "update": timing_summary(&update_us, &update_allocs, &update_bytes, 0.0),
        "draw": timing_summary(&draw_us, &draw_allocs, &draw_bytes, FB_RGBA_BYTES as f64),
        "combined_frame": timing_summary(&total_us, &total_allocs, &total_bytes, FB_RGBA_BYTES as f64),
        "peak_window_delta_bytes": overall_peak.saturating_sub(overall_base),
        "ewram_160k_violations": ewram_violations_total,
    })
}

fn benchmark_single_battle(dex: &Pokedex, chart: &TypeChart, party: Vec<Mon>) -> serde_json::Value {
    let foes = vec![
        Mon::new_with_ivs(dex, "PIDGEOT", 56, &["WING_ATTACK", "QUICK_ATTACK", "FEATHER_DANCE", "WHIRLWIND"], [20; 6]),
        Mon::new_with_ivs(dex, "GYARADOS", 58, &["HYDRO_PUMP", "BITE", "DRAGON_RAGE", "TWISTER"], [20; 6]),
        Mon::new_with_ivs(dex, "ARCANINE", 59, &["EXTREME_SPEED", "FLAMETHROWER", "BITE", "ROAR"], [20; 6]),
    ];
    let mut battle = Box::new(Battle::new_trainer(
        dex,
        party,
        foes,
        "RIVAL BLUE".into(),
        0x5EED_1234,
    ));
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let mut input = InputState::new();

    // Warmup 60 frames of battle opening transition/sendout
    for f in 0..60 {
        let held: &[GbButton] = if f % 12 == 0 { &[GbButton::A] } else { &[] };
        set_buttons(&mut input, held);
        battle.update(dex, chart, &input);
        battle.draw(&mut fb);
    }

    let frames = 360usize;
    let mut update_us = Vec::with_capacity(frames);
    let mut update_allocs = Vec::with_capacity(frames);
    let mut update_bytes = Vec::with_capacity(frames);
    let mut draw_us = Vec::with_capacity(frames);
    let mut draw_allocs = Vec::with_capacity(frames);
    let mut draw_bytes = Vec::with_capacity(frames);
    let mut total_us = Vec::with_capacity(frames);
    let mut total_allocs = Vec::with_capacity(frames);
    let mut total_bytes = Vec::with_capacity(frames);
    let base = LIVE_BYTES.load(Ordering::Relaxed);
    let mut peak = base;

    for f in 0..frames {
        let held: &[GbButton] = if f % 10 == 0 { &[GbButton::A] } else { &[] };
        set_buttons(&mut input, held);

        reset_alloc_window();
        let t0 = Instant::now();
        battle.update(dex, chart, &input);
        let u_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
        let u_snap = snapshot_alloc_window();
        peak = peak.max(u_snap.peak_live_bytes);

        reset_alloc_window();
        let t1 = Instant::now();
        battle.draw(&mut fb);
        black_box(&fb.data);
        let d_us = t1.elapsed().as_secs_f64() * 1_000_000.0;
        let d_snap = snapshot_alloc_window();
        peak = peak.max(d_snap.peak_live_bytes);

        update_us.push(u_us);
        update_allocs.push(u_snap.alloc_count);
        update_bytes.push(u_snap.bytes_allocated);
        draw_us.push(d_us);
        draw_allocs.push(d_snap.alloc_count);
        draw_bytes.push(d_snap.bytes_allocated);
        total_us.push(u_us + d_us);
        total_allocs.push(u_snap.alloc_count + d_snap.alloc_count);
        total_bytes.push(u_snap.bytes_allocated + d_snap.bytes_allocated);
    }

    serde_json::json!({
        "frames": frames,
        "update": timing_summary(&update_us, &update_allocs, &update_bytes, 0.0),
        "draw": timing_summary(&draw_us, &draw_allocs, &draw_bytes, FB_RGBA_BYTES as f64),
        "combined_frame": timing_summary(&total_us, &total_allocs, &total_bytes, FB_RGBA_BYTES as f64),
        "peak_window_delta_bytes": peak.saturating_sub(base),
    })
}

fn benchmark_double_battle(dex: &Pokedex, chart: &TypeChart, party: &[Mon]) -> serde_json::Value {
    let mut lead_surf = party[1].clone();
    lead_surf.moves[0] = ("SURF".into(), 15);
    let mut ally_bolt = party[3].clone();
    ally_bolt.moves[0] = ("THUNDERBOLT".into(), 15);
    let dbl_party = vec![lead_surf, ally_bolt, party[0].clone(), party[2].clone()];
    let foes = vec![
        Mon::new_with_ivs(dex, "GRAVELER", 52, &["ROCK_SLIDE", "MAGNITUDE"], [18; 6]),
        Mon::new_with_ivs(dex, "MAGNETON", 52, &["THUNDERBOLT", "TRI_ATTACK"], [18; 6]),
        Mon::new_with_ivs(dex, "MACHOKE", 52, &["KARATE_CHOP", "REVENGE"], [18; 6]),
        Mon::new_with_ivs(dex, "KADABRA", 52, &["PSYBEAM", "REFLECT"], [18; 6]),
    ];

    let mut dbl = Box::new(DoubleBattle::new_trainer(
        dex,
        &dbl_party,
        "TRAINER_COOL_COUPLE_RAY_TYRA",
        "COOL COUPLE RAY & TYRA",
        24,
        foes,
        0xD00B_7E55,
    ));
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let mut input = InputState::new();

    for f in 0..60 {
        let held: &[GbButton] = if f % 12 == 0 { &[GbButton::A] } else { &[] };
        set_buttons(&mut input, held);
        let _ = dbl.update_ui(dex, chart, &input);
        dbl.draw(&mut fb);
    }

    let frames = 360usize;
    let mut update_us = Vec::with_capacity(frames);
    let mut update_allocs = Vec::with_capacity(frames);
    let mut update_bytes = Vec::with_capacity(frames);
    let mut draw_us = Vec::with_capacity(frames);
    let mut draw_allocs = Vec::with_capacity(frames);
    let mut draw_bytes = Vec::with_capacity(frames);
    let mut total_us = Vec::with_capacity(frames);
    let mut total_allocs = Vec::with_capacity(frames);
    let mut total_bytes = Vec::with_capacity(frames);
    let base = LIVE_BYTES.load(Ordering::Relaxed);
    let mut peak = base;

    for f in 0..frames {
        let held: &[GbButton] = if f % 10 == 0 { &[GbButton::A] } else { &[] };
        set_buttons(&mut input, held);

        reset_alloc_window();
        let t0 = Instant::now();
        let _ = dbl.update_ui(dex, chart, &input);
        let u_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
        let u_snap = snapshot_alloc_window();
        peak = peak.max(u_snap.peak_live_bytes);

        reset_alloc_window();
        let t1 = Instant::now();
        dbl.draw(&mut fb);
        black_box(&fb.data);
        let d_us = t1.elapsed().as_secs_f64() * 1_000_000.0;
        let d_snap = snapshot_alloc_window();
        peak = peak.max(d_snap.peak_live_bytes);

        update_us.push(u_us);
        update_allocs.push(u_snap.alloc_count);
        update_bytes.push(u_snap.bytes_allocated);
        draw_us.push(d_us);
        draw_allocs.push(d_snap.alloc_count);
        draw_bytes.push(d_snap.bytes_allocated);
        total_us.push(u_us + d_us);
        total_allocs.push(u_snap.alloc_count + d_snap.alloc_count);
        total_bytes.push(u_snap.bytes_allocated + d_snap.bytes_allocated);
    }

    serde_json::json!({
        "frames": frames,
        "update": timing_summary(&update_us, &update_allocs, &update_bytes, 0.0),
        "draw": timing_summary(&draw_us, &draw_allocs, &draw_bytes, FB_RGBA_BYTES as f64),
        "combined_frame": timing_summary(&total_us, &total_allocs, &total_bytes, FB_RGBA_BYTES as f64),
        "peak_window_delta_bytes": peak.saturating_sub(base),
    })
}

fn benchmark_saves(early: &SaveState, late: &SaveState) -> serde_json::Value {
    fn bench_pair(save: &SaveState, iters: usize) -> serde_json::Value {
        let mut json_ser_us = Vec::with_capacity(iters);
        let mut json_ser_allocs = Vec::with_capacity(iters);
        let mut json_ser_bytes = Vec::with_capacity(iters);
        let mut json_de_us = Vec::with_capacity(iters);
        let mut json_de_allocs = Vec::with_capacity(iters);
        let mut json_de_bytes = Vec::with_capacity(iters);
        let mut json_payload_len = 0usize;
        let mut json_peak_delta = 0usize;

        for _ in 0..iters {
            reset_alloc_window();
            let t0 = Instant::now();
            let raw = save.to_json();
            black_box(&raw);
            json_ser_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
            let s_snap = snapshot_alloc_window();
            json_ser_allocs.push(s_snap.alloc_count);
            json_ser_bytes.push(s_snap.bytes_allocated);
            json_peak_delta = json_peak_delta.max(s_snap.peak_delta_bytes);
            json_payload_len = raw.len();

            reset_alloc_window();
            let t1 = Instant::now();
            let parsed = SaveState::from_json(&raw).expect("valid JSON save");
            black_box(&parsed);
            json_de_us.push(t1.elapsed().as_secs_f64() * 1_000_000.0);
            let d_snap = snapshot_alloc_window();
            json_de_allocs.push(d_snap.alloc_count);
            json_de_bytes.push(d_snap.bytes_allocated);
            json_peak_delta = json_peak_delta.max(d_snap.peak_delta_bytes);
        }

        let mut sav_ser_us = Vec::with_capacity(iters);
        let mut sav_ser_allocs = Vec::with_capacity(iters);
        let mut sav_ser_bytes = Vec::with_capacity(iters);
        let mut sav_de_us = Vec::with_capacity(iters);
        let mut sav_de_allocs = Vec::with_capacity(iters);
        let mut sav_de_bytes = Vec::with_capacity(iters);
        let mut sav_peak_delta = 0usize;
        let mut prev_slot: Option<[u8; 131_072]> = None;

        for _ in 0..iters {
            reset_alloc_window();
            let t0 = Instant::now();
            let raw_sav = save.write_gba_sav_slot(prev_slot.as_ref().map(|b| &b[..]));
            black_box(&raw_sav);
            sav_ser_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
            let s_snap = snapshot_alloc_window();
            sav_ser_allocs.push(s_snap.alloc_count);
            sav_ser_bytes.push(s_snap.bytes_allocated);
            sav_peak_delta = sav_peak_delta.max(s_snap.peak_delta_bytes);

            reset_alloc_window();
            let t1 = Instant::now();
            let parsed = SaveState::from_gba_sav_bytes(&raw_sav).expect("valid 128 KiB GBA .sav");
            black_box(&parsed);
            sav_de_us.push(t1.elapsed().as_secs_f64() * 1_000_000.0);
            let d_snap = snapshot_alloc_window();
            sav_de_allocs.push(d_snap.alloc_count);
            sav_de_bytes.push(d_snap.bytes_allocated);
            sav_peak_delta = sav_peak_delta.max(d_snap.peak_delta_bytes);

            prev_slot = Some(raw_sav);
        }

        serde_json::json!({
            "json": {
                "payload_bytes": json_payload_len,
                "peak_heap_delta_bytes": json_peak_delta,
                "serialize": timing_summary(&json_ser_us, &json_ser_allocs, &json_ser_bytes, 0.0),
                "deserialize": timing_summary(&json_de_us, &json_de_allocs, &json_de_bytes, 0.0),
            },
            "gba_sav_128k": {
                "payload_bytes": GBA_FLASH_SAV_BYTES,
                "peak_heap_delta_bytes": sav_peak_delta,
                "serialize": timing_summary(&sav_ser_us, &sav_ser_allocs, &sav_ser_bytes, 0.0),
                "deserialize": timing_summary(&sav_de_us, &sav_de_allocs, &sav_de_bytes, 0.0),
            }
        })
    }

    serde_json::json!({
        "early_game_1mon": bench_pair(early, 30),
        "late_game_300_boxed_mons": bench_pair(late, 20),
    })
}

#[cfg(feature = "audio-mixer")]
fn benchmark_audio_mixer() -> serde_json::Value {
    use firered_app::audio::Mixer;
    use firered_app::sfx::{AudioCommand, SfxRequest, SfxSource};
    use firered_data::cries::CryMode;
    use firered_data::sfx::{MUS_PALLET, SE_EFFECTIVE, SE_SELECT};

    fn run_rate(device_rate: u32, samples_per_frame: usize) -> serde_json::Value {
        let mut mixer = Mixer::default();
        mixer.command(AudioCommand::Request(SfxRequest::bgm(MUS_PALLET)), device_rate);
        mixer.command(AudioCommand::Request(SfxRequest::cry(6, CryMode::Normal, 0)), device_rate);
        mixer.command(
            AudioCommand::Request(SfxRequest::panned(SE_EFFECTIVE, -64, SfxSource::PlaySe)),
            device_rate,
        );
        mixer.command(
            AudioCommand::Request(SfxRequest::panned(SE_SELECT, 63, SfxSource::PlaySe)),
            device_rate,
        );

        let frames = 300usize;
        let mut frame_us = Vec::with_capacity(frames);
        let mut allocs = Vec::with_capacity(frames);
        let mut bytes = Vec::with_capacity(frames);

        for f in 0..frames {
            if f == 120 {
                mixer.command(
                    AudioCommand::Request(SfxRequest::cry(25, CryMode::Normal, 32)),
                    device_rate,
                );
            }
            reset_alloc_window();
            let t0 = Instant::now();
            let mut acc = 0.0f32;
            for _ in 0..samples_per_frame {
                let (l, r) = mixer.next_frame();
                acc += l + r;
            }
            black_box(acc);
            frame_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
            let snap = snapshot_alloc_window();
            allocs.push(snap.alloc_count);
            bytes.push(snap.bytes_allocated);
        }

        serde_json::json!({
            "device_rate_hz": device_rate,
            "samples_per_60hz_frame": samples_per_frame,
            "mix_frame": timing_summary(&frame_us, &allocs, &bytes, (samples_per_frame * 4) as f64),
        })
    }

    serde_json::json!({
        "desktop_web_48000hz": run_rate(48_000, 800),
        "gba_native_13379hz": run_rate(13_379, 223),
    })
}

#[cfg(not(feature = "audio-mixer"))]
fn benchmark_audio_mixer() -> serde_json::Value {
    serde_json::json!({ "skipped": "compile with --features audio-mixer to measure PCM synthesis" })
}

fn run_all_benchmarks() -> Result<serde_json::Value, String> {
    let struct_layout = audit_struct_sizes();
    let (cold_boot, dex, chart, mut game) = measure_cold_boot();

    let base_save = game.to_save();
    let mut early_save = base_save.clone();
    early_save.player_name = "RED".into();
    early_save.rival_name = "BLUE".into();
    early_save.party = vec![Mon::new_with_ivs(
        &dex,
        "CHARMANDER",
        8,
        &["SCRATCH", "GROWL", "EMBER"],
        [15; 6],
    )];
    let late_save = build_rich_save(&dex, &base_save, 300);

    game.load_save(&late_save);
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);

    // Suite 2A: Overworld Idle at PalletTown (6, 8) (water + flower tile animations active)
    let ow_idle = run_game_window(&mut game, &mut fb, 60, 300, |_| &[]);

    // Suite 2B: Overworld Walk & Map Connection (PalletTown <-> Route1 north border)
    game.enter_map("PalletTown", 10, 2);
    let ow_walk = run_game_window(&mut game, &mut fb, 20, 240, |f| {
        let phase = (f / 32) % 4;
        match phase {
            0 => &[GbButton::Up],
            1 => &[GbButton::Down],
            2 => &[GbButton::Up],
            _ => &[GbButton::Down],
        }
    });

    // Suite 3 & 4: Single & Double Battle turns + Move Animations
    let single_battle = benchmark_single_battle(&dex, &chart, late_save.party.clone());
    let double_battle = benchmark_double_battle(&dex, &chart, &late_save.party);

    // Suite 5A: UI — Start Menu -> Pokédex Browse
    game.load_save(&late_save);
    game.enter_map("PalletTown", 6, 8);
    let ui_pokedex = run_game_window(&mut game, &mut fb, 20, 180, |f| match f {
        22 => &[GbButton::Start],
        34 => &[GbButton::A],
        65 => &[GbButton::A],
        80 | 90 | 100 | 110 => &[GbButton::Down],
        125 => &[GbButton::A],
        160 | 175 | 190 => &[GbButton::B],
        _ => &[],
    });

    // Suite 5B: UI — Start Menu -> Party -> Summary Page Flip
    game.load_save(&late_save);
    game.enter_map("PalletTown", 6, 8);
    let ui_summary = run_game_window(&mut game, &mut fb, 20, 180, |f| match f {
        22 => &[GbButton::Start],
        32 => &[GbButton::Down],
        42 => &[GbButton::A],
        68 => &[GbButton::A],
        78 => &[GbButton::A],
        105 => &[GbButton::Right],
        125 => &[GbButton::Right],
        145 => &[GbButton::Down],
        170 | 185 => &[GbButton::B],
        _ => &[],
    });

    // Suite 5C: UI — Start Menu -> Bag Pocket Switch
    game.load_save(&late_save);
    game.enter_map("PalletTown", 6, 8);
    let ui_bag = run_game_window(&mut game, &mut fb, 20, 180, |f| match f {
        22 => &[GbButton::Start],
        30 | 38 => &[GbButton::Down],
        48 => &[GbButton::A],
        80 => &[GbButton::Right],
        105 => &[GbButton::Right],
        130 => &[GbButton::Left],
        165 | 185 => &[GbButton::B],
        _ => &[],
    });

    // Suite 5D: UI — Pokémon Center PC -> Someone's/Bill's PC Box Storage
    game.load_save(&late_save);
    game.enter_map("ViridianCity_PokemonCenter_1F", 10, 3);
    let ui_pc_storage = run_game_window(&mut game, &mut fb, 20, 200, |f| match f {
        5..=8 => &[GbButton::Up],
        24 | 42 | 60 | 78 | 96 => &[GbButton::A],
        130 => &[GbButton::R],
        160 => &[GbButton::L],
        190 | 205 => &[GbButton::B],
        _ => &[],
    });

    // Suite 6: Audio Mixer synthesis
    let audio_mixer = benchmark_audio_mixer();

    // Suite 7: Save Serialization (JSON vs Native 128 KiB GBA .sav)
    let save_serialization = benchmark_saves(&early_save, &late_save);

    let (rss_final, hwm_final) = read_linux_rss_kib();
    Ok(serde_json::json!({
        "schema_version": 1,
        "gba_hardware_reference": {
            "cpu": "ARM7TDMI @ 16.78 MHz (no FPU, no data cache)",
            "cpu_hz": GBA_CPU_HZ,
            "cycles_per_frame_59_73hz": GBA_CYCLES_PER_FRAME,
            "ewram_bytes": GBA_EWRAM_BYTES,
            "ewram_heap_budget_bytes": GBA_EWRAM_HEAP_BUDGET_BYTES,
            "iwram_bytes": GBA_IWRAM_BYTES,
            "vram_bytes": GBA_VRAM_BYTES,
            "rom_max_bytes": GBA_ROM_MAX_BYTES,
            "flash_sav_bytes": GBA_FLASH_SAV_BYTES,
            "rgba_framebuffer_bytes": FB_RGBA_BYTES,
        },
        "process_memory": {
            "global_peak_heap_bytes": GLOBAL_PEAK_BYTES.load(Ordering::Relaxed),
            "final_live_heap_bytes": LIVE_BYTES.load(Ordering::Relaxed),
            "vm_rss_kib": rss_final,
            "vm_hwm_kib": hwm_final,
        },
        "struct_layout": struct_layout,
        "cold_boot": cold_boot,
        "workloads": {
            "overworld_idle_pallet": ow_idle,
            "overworld_walk_connection": ow_walk,
            "single_battle_turn_anim": single_battle,
            "double_battle_turn_anim": double_battle,
            "ui_pokedex_browse": ui_pokedex,
            "ui_party_summary_flip": ui_summary,
            "ui_bag_pocket_switch": ui_bag,
            "ui_pc_storage_browse": ui_pc_storage,
        },
        "audio_mixer": audio_mixer,
        "save_serialization": save_serialization,
    }))
}

fn main() {
    let mut out_path: Option<std::path::PathBuf> = None;
    let mut pretty = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output" | "-o" => {
                out_path = Some(std::path::PathBuf::from(
                    args.next().expect("--output requires PATH"),
                ));
            }
            "--pretty" => pretty = true,
            "--json" => {}
            other => {
                eprintln!("unknown argument: {other}\nusage: perf_bench [--pretty] [--output PATH]");
                std::process::exit(2);
            }
        }
    }

    // FireRedGame construction currently reserves a ~1.61 MiB stack frame; run on a
    // dedicated 64 MiB stack thread just like the desktop/mobile shells.
    let res = std::thread::Builder::new()
        .name("firered-perf-bench".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run_all_benchmarks)
        .expect("spawn perf_bench thread")
        .join()
        .expect("perf_bench panicked");

    match res {
        Ok(report) => {
            let encoded = if pretty || out_path.is_some() {
                serde_json::to_string_pretty(&report).unwrap()
            } else {
                serde_json::to_string(&report).unwrap()
            };
            if let Some(path) = out_path {
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent).expect("create output parent dir");
                    }
                }
                std::fs::write(&path, encoded.as_bytes()).expect("write benchmark report");
            } else {
                println!("{encoded}");
            }
        }
        Err(err) => {
            eprintln!("perf_bench failed: {err}");
            std::process::exit(1);
        }
    }
}
