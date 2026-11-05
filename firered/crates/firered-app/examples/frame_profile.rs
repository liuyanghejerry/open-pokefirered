//! Measure the shared game callbacks from an ordinary SAVE. Headless mode
//! sends no input and does not serialize debug state or write a save slot.
//!
//! From `firered/`:
//! `cargo run -p firered-app --example frame_profile -- SAVE.json 600 [captures]`
//! Add `--profile mobile` for the optimized native comparison.
//! `SAVE.json --window 15` measures 15 seconds of the real desktop event loop
//! after window creation and a two-second warmup.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::InputState;
use firered_app::game::FireRedGame;
use firered_data::save::SaveState;
use std::{hint::black_box, time::Instant};

fn summary(samples: &[f64]) -> serde_json::Value {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    serde_json::json!({
        "mean_ms": samples.iter().sum::<f64>() / samples.len() as f64,
        "p50_ms": sorted[sorted.len() / 2],
        "p95_ms": sorted[sorted.len() * 95 / 100],
        "max_ms": sorted[sorted.len() - 1],
    })
}

fn profile() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("usage: frame_profile SAVE.json [frames] [snapshot-directory]")?;
    let frames: usize = args
        .next()
        .map_or(Ok(600), |s| s.parse())
        .map_err(|e| format!("{e}"))?;
    let snapshots = args.next().map(std::path::PathBuf::from);
    if let Some(dir) = &snapshots {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if frames == 0 {
        return Err("frames must be positive".into());
    }
    let save = SaveState::from_json(&std::fs::read_to_string(&path).map_err(|e| e.to_string())?)?;
    let mut game = FireRedGame::new(&save.map)?;
    game.load_save(&save);
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let input = InputState::new();
    for _ in 0..180 {
        game.update(&input);
        game.draw(&mut fb);
    }
    let mut updates = Vec::with_capacity(frames);
    let mut draws = Vec::with_capacity(frames);
    let mut hashes = Vec::new();
    for frame in 0..frames {
        let start = Instant::now();
        game.update(&input);
        updates.push(start.elapsed().as_secs_f64() * 1000.0);
        let start = Instant::now();
        game.draw(&mut fb);
        black_box(&fb);
        draws.push(start.elapsed().as_secs_f64() * 1000.0);
        if let Some(dir) = &snapshots {
            // Keep hashing and image encoding outside the callback timings.
            let hash = fb.data.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
            });
            hashes.push(format!("{hash:016x}"));
            if frame == 0 || frame == frames - 1 {
                fb.save_png(&dir.join(format!("frame-{frame:04}.png")))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    if let Some(dir) = &snapshots {
        std::fs::write(
            dir.join("frame-hashes.json"),
            serde_json::to_vec(&hashes).unwrap(),
        )
        .map_err(|e| e.to_string())?;
    }
    println!(
        "{}",
        serde_json::json!({"save":path,"map":save.map,"frames":frames,
        "update":summary(&updates),"draw":summary(&draws)})
    );
    Ok(())
}

fn main() {
    if std::env::args().nth(2).as_deref() == Some("--window") {
        let path = std::env::args().nth(1).unwrap();
        let seconds = std::env::args()
            .nth(3)
            .map_or(15, |s| s.parse().expect("seconds"));
        profile_window(path, seconds);
        return;
    }
    // Game construction already requires a larger stack in the native app.
    let result = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(profile)
        .unwrap()
        .join()
        .unwrap();
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(feature = "desktop")]
fn profile_window(path: String, seconds: u64) {
    use dotzuki_renderer::window::{run, GameLoop, GameWindowConfig};
    struct Probe {
        game: Box<FireRedGame>,
        first_update: Option<Instant>,
        start: Option<Instant>,
        seconds: u64,
        updates: Vec<f64>,
        draws: Vec<f64>,
        update_cost: Vec<f64>,
        draw_cost: Vec<f64>,
    }
    impl GameLoop for Probe {
        type Fb = FrameBuffer;
        fn update(&mut self, input: &InputState) {
            let now = Instant::now();
            if now
                .duration_since(*self.first_update.get_or_insert(now))
                .as_secs()
                >= 2
            {
                self.start.get_or_insert(now);
            }
            self.game.update(input);
            if let Some(start) = self.start {
                self.updates
                    .push(now.duration_since(start).as_secs_f64() * 1000.0);
                self.update_cost.push(now.elapsed().as_secs_f64() * 1000.0);
            }
        }
        fn draw(&mut self, fb: &mut FrameBuffer) {
            let now = Instant::now();
            self.game.draw(fb);
            if let Some(start) = self.start {
                self.draws
                    .push(now.duration_since(start).as_secs_f64() * 1000.0);
                self.draw_cost.push(now.elapsed().as_secs_f64() * 1000.0);
            }
        }
        fn should_exit(&self) -> bool {
            self.start
                .is_some_and(|start| start.elapsed().as_secs() >= self.seconds)
        }
    }
    impl Drop for Probe {
        fn drop(&mut self) {
            let Some(start) = self.start else {
                return;
            };
            let elapsed = start.elapsed().as_secs_f64();
            let intervals = |times: &[f64]| {
                let values: Vec<_> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
                if values.is_empty() {
                    serde_json::Value::Null
                } else {
                    summary(&values)
                }
            };
            println!(
                "{}",
                serde_json::json!({"seconds":elapsed,"warmup_seconds":2,
                "updates":self.updates.len(),"draws":self.draws.len(),
                "update_hz":self.updates.len() as f64/elapsed,"draw_hz":self.draws.len() as f64/elapsed,
                "update_intervals":intervals(&self.updates),"draw_intervals":intervals(&self.draws),
                "update":if self.update_cost.is_empty(){serde_json::Value::Null}else{summary(&self.update_cost)},
                "draw":if self.draw_cost.is_empty(){serde_json::Value::Null}else{summary(&self.draw_cost)}})
            );
        }
    }
    let game = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let save = SaveState::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
            let mut game = Box::new(FireRedGame::new(&save.map).unwrap());
            game.load_save(&save);
            game
        })
        .unwrap()
        .join()
        .unwrap();
    run(
        GameWindowConfig {
            title: "FireRed frame profile".into(),
            scale: 3,
            resizable: true,
            width: 240,
            height: 160,
        },
        Probe {
            game,
            first_update: None,
            start: None,
            seconds,
            updates: Vec::new(),
            draws: Vec::new(),
            update_cost: Vec::new(),
            draw_cost: Vec::new(),
        },
    )
    .unwrap();
}

#[cfg(not(feature = "desktop"))]
fn profile_window(_: String, _: u64) {
    panic!("--window requires the desktop feature");
}
