//! Quest Log BG0 windows. Callback ownership and time belong to the controller;
//! field palettes/tint belong to Game. CPU pixels and VBlank-visible pixels are
//! distinct so HELP and map-loading boundaries cannot synthesize a transfer.
use crate::quest_log_playback::GraphicsEvent;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{LatinFont, TextWindow};

const DESCRIPTION: &[u8; 96] =
    include_bytes!("../../../assets/quest_log_playback/description_window.4bpp");
const PALETTE: &[u8; 32] = include_bytes!("../../../assets/quest_log_playback/stdpal_4.gbapal");
const HEADER: &[u8] = &[
    202, 230, 217, 234, 221, 227, 233, 231, 224, 237, 0, 227, 226, 0, 237, 227, 233, 230, 0, 229,
    233, 217, 231, 232, 176, 255,
];

/// Original GetTextWindowPalette(4), loaded into BG palette15 by the field CB.
pub(crate) fn palette() -> [u16; 16] {
    std::array::from_fn(|i| u16::from_le_bytes([PALETTE[i * 2], PALETTE[i * 2 + 1]]))
}

#[derive(Clone)]
struct Windows {
    pixels: [TextWindow; 3],
    shown: [bool; 3],
}
impl Windows {
    fn new() -> Self {
        Self {
            pixels: [
                TextWindow::new(240, 16, 15),
                TextWindow::new(240, 16, 15),
                TextWindow::new(240, 48, 15),
            ],
            shown: [false; 3],
        }
    }
}

pub(crate) struct QuestLogGraphics {
    cpu: Windows,
    queued: Windows,
    visible: Windows,
    pending: bool,
    header_bytes: Vec<u8>,
    description_bytes: Vec<u8>,
}
impl QuestLogGraphics {
    pub(crate) fn new() -> Self {
        Self {
            cpu: Windows::new(),
            queued: Windows::new(),
            visible: Windows::new(),
            pending: false,
            header_bytes: Vec::new(),
            description_bytes: Vec::new(),
        }
    }
    pub(crate) fn debug_windows(&self) -> serde_json::Value {
        serde_json::json!({
            "header_shown": self.visible.shown[0],
            "header_text": firered_data::quest_log::text::decode_bytes(&self.header_bytes),
            "description_shown": self.visible.shown[2],
            "description_text": firered_data::quest_log::text::decode_bytes(&self.description_bytes),
        })
    }
    pub(crate) fn apply(&mut self, event: &GraphicsEvent) {
        match event {
            GraphicsEvent::Header { scene_num } => {
                self.cpu = Windows::new();
                self.cpu.shown = [true, true, false];
                let mut text = HEADER[..HEADER.len() - 1].to_vec();
                if *scene_num != 0 {
                    text.push(if *scene_num < 10 {
                        0xa1 + *scene_num
                    } else {
                        0xac
                    });
                }
                text.push(0xff);
                print_native(&mut self.cpu.pixels[0], &text, 2, 2, 2);
                self.header_bytes = text;
                self.description_bytes.clear();
                self.queued = self.cpu.clone();
            }
            GraphicsEvent::Description { native_bytes } => {
                let w = &mut self.cpu.pixels[2];
                for y in 0..48 {
                    for x in 0..240 {
                        let tile = if y < 8 {
                            0
                        } else if y >= 40 {
                            2
                        } else {
                            1
                        };
                        let b = DESCRIPTION[tile * 32 + (y % 8) * 4 + (x % 8) / 2];
                        w.set(x as i32, y as i32, if x % 2 == 0 { b & 15 } else { b >> 4 });
                    }
                }
                // Source indexes three Y values with its newline count in the
                // first256 bytes. Legal event texts have at most three lines.
                // Clamp corrupt host text rather than read past the C table.
                let count = native_bytes
                    .iter()
                    .take(256)
                    .take_while(|&&b| b != 0xff)
                    .filter(|&&b| b == 0xfe)
                    .count();
                print_native(w, native_bytes, 2, [17, 10, 3][count.min(2)], 0);
                self.description_bytes = native_bytes.to_vec();
                self.cpu.shown[2] = true;
                self.queued.pixels[2] = self.cpu.pixels[2].clone();
                self.queued.shown = self.cpu.shown;
            }
            GraphicsEvent::CloseDescription => {
                self.cpu.shown[2] = false;
                self.cpu.pixels[2].fill(15);
                self.description_bytes.clear();
                self.cpu.shown[1] = true;
                self.queued.pixels[2] = self.cpu.pixels[2].clone();
                self.queued.shown = self.cpu.shown;
            }
            GraphicsEvent::CommitBottomBar => {
                self.cpu.shown[1] = true;
                self.queued.shown = self.cpu.shown;
            }
            GraphicsEvent::FillTopBar => {
                // Task_EndQuestLog state0 changes CPU pixels but does not
                // CopyWindowToVram until RestoreScreen's next callback.
                self.cpu.pixels[0].fill(15);
                return;
            }
            GraphicsEvent::RestoreRow { row } => {
                if *row < 16 {
                    self.cpu.pixels[0].fill_rect(0, 15 - i32::from(*row), 240, 1, 0);
                    self.cpu.pixels[1].fill_rect(0, i32::from(*row), 240, 1, 0);
                    self.queued.pixels[0] = self.cpu.pixels[0].clone();
                    self.queued.pixels[1] = self.cpu.pixels[1].clone();
                }
            }
            GraphicsEvent::RemoveWindows => {
                self.cpu.shown = [false; 3];
                self.queued.shown = self.cpu.shown;
            }
        }
        self.pending = true;
    }
    pub(crate) fn vblank(&mut self) {
        if self.pending {
            self.visible = self.queued.clone();
            self.pending = false;
        }
    }
    /// Draw over the actual live field surface using its committed palette.
    /// Zero indices expose the field, including every row of the final wipe.
    pub(crate) fn draw(&self, fb: &mut FrameBuffer, visible_palette: &[u16; 512]) {
        for (i, y0) in [0, 144, 112].into_iter().enumerate() {
            if !self.visible.shown[i] {
                continue;
            }
            let w = &self.visible.pixels[i];
            for y in 0..w.height() {
                for x in 0..w.width() {
                    let index = w.at(x, y) as usize;
                    if index == 0 {
                        continue;
                    }
                    let raw = visible_palette[240 + index];
                    let expand = |q: u16| ((q << 3) | (q >> 2)) as u8;
                    fb.set_pixel(
                        x as u32,
                        (y0 + y) as u32,
                        Rgba::rgb(
                            expand(raw & 31),
                            expand((raw >> 5) & 31),
                            expand((raw >> 10) & 31),
                        ),
                    );
                }
            }
        }
    }
    pub(crate) fn pending(&self) -> bool {
        self.pending
    }
}

/// English Font_Normal advances by glyph width; letterSpacing applies only
/// to Japanese and keypad icons (text.c:811,851). The incoming description is
/// already expanded native text, so no player/box/species identity is guessed.
fn print_native(w: &mut TextWindow, bytes: &[u8], x: i32, y: i32, line_spacing: i32) {
    let (mut px, mut py, mut at) = (x, y, 0);
    let (mut bg, mut fg, mut shadow) = (15, 1, 12);
    while let Some(&b) = bytes.get(at) {
        at += 1;
        let code = match b {
            0xff => break,
            0xfe => {
                px = x;
                py += 14 + line_spacing;
                continue;
            }
            0xf9 => {
                let Some(&n) = bytes.get(at) else {
                    break;
                };
                at += 1;
                0x100 + u16::from(n)
            }
            0xfc => {
                let Some(&kind) = bytes.get(at) else {
                    break;
                };
                at += 1;
                let n = firered_data::text_codes::arg_count(kind);
                let Some(args) = bytes.get(at..at + n) else {
                    break;
                };
                match kind {
                    1 if n > 0 => fg = args[0],
                    2 if n > 0 => bg = args[0],
                    3 if n > 0 => shadow = args[0],
                    4 if n >= 3 => {
                        fg = args[0];
                        bg = args[1];
                        shadow = args[2];
                    }
                    0x0d if n > 0 => px = x + i32::from(args[0]),
                    0x0e if n > 0 => py = y + i32::from(args[0]),
                    _ => {}
                }
                at += n;
                continue;
            }
            _ => u16::from(b),
        };
        let width = LatinFont::width(code);
        w.put_glyph(px, py, width, 14, fg, bg, shadow, |gx, gy| {
            LatinFont::shade(code, gx, gy)
        });
        px += width as i32;
    }
}

#[cfg(test)]
#[path = "tests/quest_log_playback_render_graphics_original_c_tests.rs"]
mod graphics_original_c_tests;
