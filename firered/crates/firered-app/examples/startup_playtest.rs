//! Silent input-only host for the production Boot/Title/Mystery Gift loop.
//! Uses an existing private save directory. JSON lines on stdin select held
//! buttons, step callbacks, observe state or capture the published frame;
//! there are deliberately no gameplay-state or distribution-packet setters.
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_app::boot::Root;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Command {
    Step { frames: u32, #[serde(default)] buttons: Vec<String> },
    State,
    Shot { path: PathBuf },
}

fn buttons(names: &[String]) -> Result<u16, String> {
    names.iter().try_fold(0, |mask, name| {
        let button = match name.to_ascii_lowercase().as_str() {
            "a" => GbButton::A,
            "b" => GbButton::B,
            "start" => GbButton::Start,
            "select" => GbButton::Select,
            "up" => GbButton::Up,
            "down" => GbButton::Down,
            "left" => GbButton::Left,
            "right" => GbButton::Right,
            "l" => GbButton::L,
            "r" => GbButton::R,
            _ => return Err(format!("unknown button: {name}")),
        };
        Ok(mask | button.bit_mask())
    })
}

fn snapshot(root: &Root) -> Value {
    match root {
        Root::Boot(_) => json!({"scene": "boot"}),
        Root::Title(title) => serde_json::from_str(&title.runtime_debug_snapshot_json()).unwrap(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = PathBuf::from(std::env::args().nth(1).ok_or("private save directory required")?).canonicalize()?;
    if !directory.join("save.json").is_file() {
        return Err("existing private save.json required".into());
    }
    firered_app::storage::set_save_directory(&directory)?;
    let mut root = Root::for_map("PalletTown", true)?;
    let mut input = InputState::new();
    let mut fb = FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT), Rgba::BLACK);
    for line in io::stdin().lock().lines() {
        let result: Result<Value, String> = (|| {
            match serde_json::from_str::<Command>(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())? {
                Command::Step { frames, buttons: names } => {
                    if frames > 10000 { return Err("at most 10000 callbacks per request".into()); }
                    let mask = buttons(&names)?;
                    for _ in 0..frames {
                        input.begin_frame();
                        input.set_from_bitmask(mask);
                        root.tick(&input);
                        root.draw_frame(&mut fb);
                    }
                    Ok(snapshot(&root))
                }
                Command::State => Ok(snapshot(&root)),
                Command::Shot { path } => {
                    root.draw_frame(&mut fb);
                    fb.save_png(&path).map_err(|e| e.to_string())?;
                    Ok(json!({"path": path}))
                }
            }
        })();
        println!("{}", match result { Ok(state) => json!({"ok": true, "data": state}), Err(error) => json!({"ok": false, "error": error}) });
        io::stdout().flush()?;
    }
    Ok(())
}
