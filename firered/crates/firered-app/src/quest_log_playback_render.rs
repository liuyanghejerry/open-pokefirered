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

    fn reset_fill(&mut self, fill: u8) {
        for w in &mut self.pixels {
            w.fill(fill);
        }
        self.shown = [false; 3];
    }
}

#[cfg(not(target_os = "none"))]
struct WindowsBank {
    cpu: Windows,
    queued: Windows,
    visible: Windows,
}
#[cfg(not(target_os = "none"))]
impl WindowsBank {
    fn new() -> Self {
        Self {
            cpu: Windows::new(),
            queued: Windows::new(),
            visible: Windows::new(),
        }
    }
}

#[cfg(target_os = "none")]
struct WindowsBank {
    cpu: Windows,
    vis_shown: [bool; 3],
}
#[cfg(target_os = "none")]
impl WindowsBank {
    fn new() -> Self {
        Self {
            cpu: Windows::new(),
            vis_shown: [false; 3],
        }
    }
}

pub(crate) struct QuestLogGraphics {
    windows: Option<Box<WindowsBank>>,
    pending: bool,
    generation: u64,
    header_bytes: Vec<u8>,
    description_bytes: Vec<u8>,
}
impl QuestLogGraphics {
    pub(crate) fn new() -> Self {
        Self {
            windows: None,
            pending: false,
            generation: 1,
            header_bytes: Vec::new(),
            description_bytes: Vec::new(),
        }
    }
    pub(crate) fn release_heap(&mut self) {
        self.windows = None;
        self.pending = false;
        self.generation = self.generation.wrapping_add(1).max(1);
        self.header_bytes = Vec::new();
        self.description_bytes = Vec::new();
    }
    pub(crate) fn visible_generation(&self) -> u64 {
        let Some(b) = &self.windows else {
            return 0;
        };
        #[cfg(not(target_os = "none"))]
        let shown = b.visible.shown;
        #[cfg(target_os = "none")]
        let shown = b.vis_shown;
        if shown.iter().any(|&s| s) {
            self.generation.max(1)
        } else {
            0
        }
    }
    /// Pack visible Quest Log top/bottom/description windows into Mode 0 `BG0`
    /// (`30×20` tiles on Screenblock 31 + up to `240` 4bpp tiles in Charblock 2, palette bank 15).
    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    pub(crate) fn fill_mode0_bg0(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16],
    ) -> usize {
        bg0_sb.fill(0);
        bg0_tiles_cb2[..16].fill(0);
        let max_tiles = bg0_tiles_cb2.len() / 16;
        let Some(b) = &self.windows else {
            return 0;
        };
        #[cfg(not(target_os = "none"))]
        let (vis_shown, vis_pixels) = (&b.visible.shown, &b.visible.pixels);
        #[cfg(target_os = "none")]
        let (vis_shown, vis_pixels) = (&b.vis_shown, &b.cpu.pixels);
        if !vis_shown.iter().any(|&s| s) {
            return 0;
        }
        let mut next_tile = 1usize;
        let mut solid_tiles = [0u16; 16];
        let p0 = vis_pixels[0].packed_4bpp();
        let p1 = vis_pixels[1].packed_4bpp();
        let p2 = vis_pixels[2].packed_4bpp();
        let fast_4bpp = vis_pixels[0].width() == 240
            && vis_pixels[1].width() == 240
            && vis_pixels[2].width() == 240
            && p0.len() >= 120 * 16
            && p1.len() >= 120 * 16
            && p2.len() >= 120 * 48;

        for ty in (0..2usize).chain(14..20usize) {
            let y_base = ty * 8;
            for tx in 0..30usize {
                let mut words = [0u32; 8];
                let mut any_or = 0u32;
                if fast_4bpp {
                    let col_byte = tx * 4;
                    for py in 0..8usize {
                        let y = y_base + py;
                        let mut row_bytes = [0u8; 4];
                        if y < 16 {
                            if vis_shown[0] {
                                let o = y * 120 + col_byte;
                                row_bytes = [p0[o], p0[o + 1], p0[o + 2], p0[o + 3]];
                            }
                        } else {
                            if y >= 144 && vis_shown[1] {
                                let o = (y - 144) * 120 + col_byte;
                                row_bytes = [p1[o], p1[o + 1], p1[o + 2], p1[o + 3]];
                            }
                            if vis_shown[2] {
                                let o = (y - 112) * 120 + col_byte;
                                for k in 0..4 {
                                    let db = p2[o + k];
                                    if db != 0 {
                                        let lo = if (db & 0x0F) != 0 {
                                            db & 0x0F
                                        } else {
                                            row_bytes[k] & 0x0F
                                        };
                                        let hi = if (db & 0xF0) != 0 {
                                            db & 0xF0
                                        } else {
                                            row_bytes[k] & 0xF0
                                        };
                                        row_bytes[k] = lo | hi;
                                    }
                                }
                            }
                        }
                        let w = u32::from_le_bytes(row_bytes);
                        words[py] = w;
                        any_or |= w;
                    }
                } else {
                    let x_base = tx * 8;
                    for py in 0..8usize {
                        let y = y_base + py;
                        let mut w = 0u32;
                        for px in 0..8usize {
                            let x = x_base + px;
                            let mut idx = 0u8;
                            if y < 16 {
                                if vis_shown[0] {
                                    idx = vis_pixels[0].at(x, y);
                                }
                            } else {
                                if y >= 144 && vis_shown[1] {
                                    idx = vis_pixels[1].at(x, y - 144);
                                }
                                if vis_shown[2] {
                                    let d = vis_pixels[2].at(x, y - 112);
                                    if d != 0 {
                                        idx = d;
                                    }
                                }
                            }
                            w |= u32::from(idx & 0x0F) << (px * 4);
                        }
                        words[py] = w;
                        any_or |= w;
                    }
                }
                if any_or == 0 {
                    continue;
                }
                let nib = (words[0] & 0x0F) as usize;
                let rep = (nib as u32) * 0x1111_1111;
                let is_solid = nib != 0 && words.iter().all(|&w| w == rep);
                if is_solid {
                    let tid = if solid_tiles[nib] != 0 {
                        solid_tiles[nib]
                    } else if next_tile < max_tiles {
                        let t = next_tile;
                        bg0_tiles_cb2[t * 16..(t + 1) * 16].fill(rep as u16);
                        next_tile += 1;
                        solid_tiles[nib] = t as u16;
                        t as u16
                    } else {
                        break;
                    };
                    bg0_sb[ty * 32 + tx] = 0xF000 | tid;
                } else if next_tile < max_tiles {
                    let dst = &mut bg0_tiles_cb2[next_tile * 16..(next_tile + 1) * 16];
                    for py in 0..8usize {
                        let w = words[py];
                        dst[py * 2] = w as u16;
                        dst[py * 2 + 1] = (w >> 16) as u16;
                    }
                    bg0_sb[ty * 32 + tx] = 0xF000 | (next_tile as u16);
                    next_tile += 1;
                }
            }
        }
        if next_tile > 1 { next_tile } else { 0 }
    }
    fn bank_mut(&mut self) -> &mut WindowsBank {
        self.windows.get_or_insert_with(|| Box::new(WindowsBank::new()))
    }
    pub(crate) fn debug_windows(&self) -> serde_json::Value {
        #[cfg(not(target_os = "none"))]
        let shown = self.windows.as_ref().map(|b| b.visible.shown).unwrap_or([false; 3]);
        #[cfg(target_os = "none")]
        let shown = self.windows.as_ref().map(|b| b.vis_shown).unwrap_or([false; 3]);
        serde_json::json!({
            "header_shown": shown[0],
            "header_text": firered_data::quest_log::text::decode_bytes(&self.header_bytes),
            "description_shown": shown[2],
            "description_text": firered_data::quest_log::text::decode_bytes(&self.description_bytes),
        })
    }
    pub(crate) fn apply(&mut self, event: &GraphicsEvent) {
        match event {
            GraphicsEvent::Header { scene_num } => {
                let mut text = HEADER[..HEADER.len() - 1].to_vec();
                if *scene_num != 0 {
                    text.push(if *scene_num < 10 {
                        0xa1 + *scene_num
                    } else {
                        0xac
                    });
                }
                text.push(0xff);
                self.header_bytes = text.clone();
                self.description_bytes.clear();
                let b = self.bank_mut();
                b.cpu.reset_fill(15);
                b.cpu.shown = [true, true, false];
                print_native(&mut b.cpu.pixels[0], &text, 2, 2, 2);
                #[cfg(not(target_os = "none"))]
                {
                    b.queued = b.cpu.clone();
                }
            }
            GraphicsEvent::Description { native_bytes } => {
                self.description_bytes = native_bytes.to_vec();
                let b = self.bank_mut();
                let w = &mut b.cpu.pixels[2];
                for y in 0..48 {
                    for x in 0..240 {
                        let tile = if y < 8 {
                            0
                        } else if y >= 40 {
                            2
                        } else {
                            1
                        };
                        let byte = DESCRIPTION[tile * 32 + (y % 8) * 4 + (x % 8) / 2];
                        w.set(x as i32, y as i32, if x % 2 == 0 { byte & 15 } else { byte >> 4 });
                    }
                }
                // Source indexes three Y values with its newline count in the
                // first256 bytes. Legal event texts have at most three lines.
                // Clamp corrupt host text rather than read past the C table.
                let count = native_bytes
                    .iter()
                    .take(256)
                    .take_while(|&&byte| byte != 0xff)
                    .filter(|&&byte| byte == 0xfe)
                    .count();
                print_native(w, native_bytes, 2, [17, 10, 3][count.min(2)], 0);
                b.cpu.shown[2] = true;
                #[cfg(not(target_os = "none"))]
                {
                    b.queued.pixels[2] = b.cpu.pixels[2].clone();
                    b.queued.shown = b.cpu.shown;
                }
            }
            GraphicsEvent::CloseDescription => {
                self.description_bytes.clear();
                let b = self.bank_mut();
                b.cpu.shown[2] = false;
                b.cpu.pixels[2].fill(15);
                b.cpu.shown[1] = true;
                #[cfg(not(target_os = "none"))]
                {
                    b.queued.pixels[2] = b.cpu.pixels[2].clone();
                    b.queued.shown = b.cpu.shown;
                }
            }
            GraphicsEvent::CommitBottomBar => {
                let b = self.bank_mut();
                b.cpu.shown[1] = true;
                #[cfg(not(target_os = "none"))]
                {
                    b.queued.shown = b.cpu.shown;
                }
            }
            GraphicsEvent::FillTopBar => {
                // Task_EndQuestLog state0 changes CPU pixels but does not
                // CopyWindowToVram until RestoreScreen's next callback.
                let b = self.bank_mut();
                b.cpu.pixels[0].fill(15);
                return;
            }
            GraphicsEvent::RestoreRow { row } => {
                if *row < 16 {
                    let b = self.bank_mut();
                    b.cpu.pixels[0].fill_rect(0, 15 - i32::from(*row), 240, 1, 0);
                    b.cpu.pixels[1].fill_rect(0, i32::from(*row), 240, 1, 0);
                    #[cfg(not(target_os = "none"))]
                    {
                        b.queued.pixels[0] = b.cpu.pixels[0].clone();
                        b.queued.pixels[1] = b.cpu.pixels[1].clone();
                    }
                }
            }
            GraphicsEvent::RemoveWindows => {
                if let Some(b) = &mut self.windows {
                    b.cpu.shown = [false; 3];
                    #[cfg(not(target_os = "none"))]
                    {
                        b.queued.shown = b.cpu.shown;
                    }
                }
            }
        }
        self.pending = true;
    }
    pub(crate) fn vblank(&mut self) {
        if self.pending {
            if let Some(b) = &mut self.windows {
                #[cfg(not(target_os = "none"))]
                {
                    b.visible = b.queued.clone();
                }
                #[cfg(target_os = "none")]
                {
                    b.vis_shown = b.cpu.shown;
                }
            }
            self.generation = self.generation.wrapping_add(1).max(1);
            self.pending = false;
        }
    }
    /// Draw over the actual live field surface using its committed palette.
    /// Zero indices expose the field, including every row of the final wipe.
    pub(crate) fn draw(&self, fb: &mut FrameBuffer, visible_palette: &[u16; 512]) {
        let Some(b) = &self.windows else {
            return;
        };
        #[cfg(not(target_os = "none"))]
        let (vis_shown, vis_pixels) = (&b.visible.shown, &b.visible.pixels);
        #[cfg(target_os = "none")]
        let (vis_shown, vis_pixels) = (&b.vis_shown, &b.cpu.pixels);
        for (i, y0) in [0, 144, 112].into_iter().enumerate() {
            if !vis_shown[i] {
                continue;
            }
            let w = &vis_pixels[i];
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
        w.put_latin_glyph_clipped(px, py, width, 14, code, fg, bg, shadow);
        px += width as i32;
    }
}

#[cfg(test)]
#[path = "tests/quest_log_playback_render_graphics_original_c_tests.rs"]
mod graphics_original_c_tests;
