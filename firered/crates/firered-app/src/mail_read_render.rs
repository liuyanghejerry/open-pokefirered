//! Native Mail backgrounds and FONT_NORMAL_COPY_1, using production ROM assets.
//! Original-C pixel oracle bytes are test inputs only, never production assets.
use crate::mail_read::controller::{PaletteSource, Request, Simple};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::TextWindow;

const LATIN: &[u8] = include_bytes!("../../../assets/mail_native/latin-normal.2bpp");
const JAPANESE: &[u8] = include_bytes!("../../../assets/mail_native/japanese-tall.2bpp");
const WIDTHS: &[u8] = include_bytes!("../../../assets/mail_native/normal-copy1-latin.widths");
const WINDOW_PAL: &[u8] = include_bytes!("../../../assets/mail_native/stdpal-0.gbapal");
macro_rules! paper {
    ($n:literal) => {
        Paper {
            tiles: include_bytes!(concat!("../../../assets/mail_native/", $n, "-tiles.4bpp")),
            map: include_bytes!(concat!("../../../assets/mail_native/", $n, "-map.bin")),
            palette: include_bytes!(concat!(
                "../../../assets/mail_native/",
                $n,
                "-palette.gbapal"
            )),
        }
    };
}
struct Paper {
    tiles: &'static [u8],
    map: &'static [u8],
    palette: &'static [u8],
}
const PAPERS: [Paper; 12] = [
    paper!("orange"),
    paper!("harbor"),
    paper!("glitter"),
    paper!("mech"),
    paper!("wood"),
    paper!("wave"),
    paper!("bead"),
    paper!("shadow"),
    paper!("tropic"),
    paper!("dream"),
    paper!("fab"),
    paper!("retro"),
];
pub(crate) const FROM: &[u8] = &[0xc0, 0xe6, 0xe3, 0xe1, 0, 255];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FontError {
    GlyphOutOfRange(u16),
    TruncatedText,
    UnterminatedText,
    UnsupportedFont(u8),
    UnsupportedCode(u8),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Glyph {
    pub pixels: [u8; 128],
    pub width: u8,
    pub height: u8,
}
impl Glyph {
    pub(crate) fn index(&self, x: usize, y: usize) -> u8 {
        let at = (y / 8) * 64 + (x / 8) * 32 + (y % 8) * 4 + (x % 8) / 2;
        (self.pixels[at] >> ((x & 1) * 4)) & 15
    }
}
/// Original DecompressGlyph_NormalCopy1 + DecompressGlyphTile layout. `initial`
/// exposes the original unused Japanese right-half bytes for independent tests.
pub(crate) fn decompress_glyph(
    code: u16,
    japanese: bool,
    colors: [u8; 3],
    initial: u8,
) -> Result<Glyph, FontError> {
    if code >= 512 {
        return Err(FontError::GlyphOutOfRange(code));
    }
    let mut result = Glyph {
        pixels: [initial; 128],
        width: if japanese { 8 } else { WIDTHS[code as usize] },
        height: if japanese { 16 } else { 14 },
    };
    let base = if japanese {
        (0x100 * (usize::from(code) >> 4) + 8 * (usize::from(code) & 15)) * 2
    } else {
        usize::from(code) * 64
    };
    let data = if japanese { JAPANESE } else { LATIN };
    for tile in 0..4 {
        if japanese && tile & 1 == 1 {
            continue;
        }
        let source = if japanese {
            base + (tile / 2) * 256
        } else {
            base + tile * 16
        };
        for y in 0..8 {
            for x in 0..8 {
                let byte = data[source + y * 2 + if x < 4 { 1 } else { 0 }];
                let shade = (byte >> ((3 - x % 4) * 2)) & 3;
                let color = colors[if shade == 3 { 0 } else { shade as usize }] & 15;
                let at = tile * 32 + y * 4 + x / 2;
                let shift = (x & 1) * 4;
                result.pixels[at] = (result.pixels[at] & !(15 << shift)) | (color << shift);
            }
        }
    }
    Ok(result)
}
pub(crate) fn copy_glyph(window: &mut TextWindow, glyph: &Glyph, x: i32, y: i32) {
    for gy in 0..usize::from(glyph.height) {
        for gx in 0..usize::from(glyph.width) {
            let n = glyph.index(gx, gy);
            if n != 0 {
                window.set(x + gx as i32, y + gy as i32, n);
            }
        }
    }
}
pub(crate) fn text_palette() -> [u16; 16] {
    std::array::from_fn(|i| u16::from_le_bytes([WINDOW_PAL[i * 2], WINDOW_PAL[i * 2 + 1]]))
}
pub(crate) fn stationery_palette(t: u8) -> [u16; 16] {
    let raw = PAPERS[t as usize].palette;
    std::array::from_fn(|i| u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]))
}

/// Original ConvertInternationalString strips existing FC controls, then wraps
/// the actual bytes in JPN/ENG controls. No name or sender identity is supplied.
pub(crate) fn internationalize(bytes: &[u8]) -> Result<Vec<u8>, FontError> {
    let mut raw = Vec::new();
    let mut at = 0;
    loop {
        let b = *bytes.get(at).ok_or(FontError::UnterminatedText)?;
        at += 1;
        if b == 255 {
            break;
        }
        if b == 0xfc {
            let code = *bytes.get(at).ok_or(FontError::TruncatedText)?;
            at += 1;
            let count = firered_data::text_codes::arg_count(code);
            if at + count > bytes.len() {
                return Err(FontError::TruncatedText);
            }
            at += count;
        } else {
            raw.push(b);
        }
    }
    let mut out = vec![0xfc, 0x15];
    out.extend(raw);
    out.extend([0xfc, 0x16, 255]);
    Ok(out)
}
fn arg<'a>(bytes: &'a [u8], at: &mut usize) -> Result<u8, FontError> {
    let v = *bytes.get(*at).ok_or(FontError::TruncatedText)?;
    *at += 1;
    Ok(v)
}
/// GetStringWidth FONT_NORMAL_COPY_1, with bounded mail text controls. Latin
/// ignores letter spacing; Japanese includes it. Width is independent of ink.
pub(crate) fn string_width(bytes: &[u8], spacing: i16) -> Result<i32, FontError> {
    // Copy1 FontInfo.letterSpacing is zero; -1 requests that font default.
    let spacing = if spacing == -1 { 0 } else { spacing };
    let (mut at, mut jp, mut minimum, mut line, mut widest) = (0, false, 0u32, 0u32, 0u32);
    loop {
        let b = arg(bytes, &mut at)?;
        let code = match b {
            255 => return Ok(widest.max(line) as i32),
            254 => {
                widest = widest.max(line);
                line = 0;
                continue;
            }
            250 | 251 => continue,
            0xf9 => u16::from(arg(bytes, &mut at)?) | 0x100,
            0xfc => {
                let c = arg(bytes, &mut at)?;
                let n = firered_data::text_codes::arg_count(c);
                let end = at + n;
                let a = bytes.get(at..end).ok_or(FontError::TruncatedText)?;
                at = end;
                match c {
                    0x06 => {
                        if a[0] != 1 {
                            return Err(FontError::UnsupportedFont(a[0]));
                        }
                    }
                    0x11 => line = line.wrapping_add(u32::from(a[0])),
                    0x12 => line = u32::from(a[0]),
                    0x13 => line = line.max(u32::from(a[0])),
                    0x14 => minimum = u32::from(a[0]),
                    0x15 => jp = true,
                    0x16 => jp = false,
                    _ => {}
                }
                continue;
            }
            0xf7 | 0xf8 | 0xfd => return Err(FontError::UnsupportedCode(b)),
            _ => u16::from(b),
        };
        let width = if jp {
            8
        } else {
            u32::from(
                *WIDTHS
                    .get(code as usize)
                    .ok_or(FontError::GlyphOutOfRange(code))?,
            )
        };
        line = line.wrapping_add(if minimum > 0 {
            minimum.max(width)
        } else if jp {
            width.wrapping_add(spacing as u32)
        } else {
            width
        });
    }
}
pub(crate) fn print(
    window: &mut TextWindow,
    bytes: &[u8],
    x: u8,
    y: u8,
    initial_colors: [u8; 3],
) -> Result<(u8, u8), FontError> {
    let (mut at, mut px, mut py, mut jp, mut colors, mut minimum) =
        (0, x, y, false, initial_colors, 0u8);
    loop {
        let b = arg(bytes, &mut at)?;
        let code = match b {
            255 => return Ok((px, py)),
            254 => {
                px = x;
                // RenderText uses the Copy1 FontInfo maximum, even while the
                // Japanese glyph itself is 16 pixels high.
                py = py.wrapping_add(14);
                continue;
            }
            0xf9 => u16::from(arg(bytes, &mut at)?) | 0x100,
            0xfc => {
                let c = arg(bytes, &mut at)?;
                let n = firered_data::text_codes::arg_count(c);
                let end = at + n;
                let a = bytes.get(at..end).ok_or(FontError::TruncatedText)?;
                at = end;
                match c {
                    1 => colors[1] = a[0] & 15,
                    2 => colors[0] = a[0] & 15,
                    3 => colors[2] = a[0] & 15,
                    4 => colors = [a[1] & 15, a[0] & 15, a[2] & 15],
                    5 | 7 => {}
                    6 => {
                        if a[0] != 1 {
                            return Err(FontError::UnsupportedFont(a[0]));
                        }
                    }
                    0xc => {
                        // Original ESCAPE skips its parameter, reads the next
                        // byte as a glyph, and leaves that byte unconsumed.
                        let next = *bytes.get(at).ok_or(FontError::TruncatedText)?;
                        let glyph = decompress_glyph(u16::from(next), jp, colors, 0)?;
                        copy_glyph(window, &glyph, i32::from(px), i32::from(py));
                        px = px.wrapping_add(glyph.width.max(minimum));
                    }
                    0xd | 0x12 => px = x.wrapping_add(a[0]),
                    0xe => py = y.wrapping_add(a[0]),
                    0xf => window.fill(colors[0]),
                    0x11 => {
                        // FireRed's ClearTextSpan is an empty function. These
                        // controls move the pen while preserving dirty pixels.
                        px = px.wrapping_add(a[0]);
                    }
                    0x13 => {
                        let target = u16::from(x) + u16::from(a[0]);
                        if target > u16::from(px) {
                            px = target as u8;
                        }
                    }
                    0x14 => minimum = a[0],
                    0x15 => jp = true,
                    0x16 => jp = false,
                    _ => return Err(FontError::UnsupportedCode(c)),
                }
                continue;
            }
            0xf7 | 0xf8 | 0xfa | 0xfb | 0xfd => return Err(FontError::UnsupportedCode(b)),
            _ => u16::from(b),
        };
        let glyph = decompress_glyph(code, jp, colors, 0)?;
        copy_glyph(window, &glyph, i32::from(px), i32::from(py));
        let advance = glyph.width.max(minimum);
        px = px.wrapping_add(advance);
    }
}

#[derive(Clone)]
struct Surface {
    windows: [TextWindow; 2],
    shown: [bool; 2],
    background: bool,
    paper: u8,
}
impl Surface {
    fn new() -> Self {
        Self {
            windows: [TextWindow::new(192, 80, 0), TextWindow::new(104, 24, 0)],
            shown: [false; 2],
            background: false,
            paper: 0,
        }
    }
}
pub(crate) struct MailGraphics {
    cpu: Surface,
    queued: Surface,
    visible: Surface,
    pub error: Option<FontError>,
}
impl MailGraphics {
    pub(crate) fn new() -> Self {
        Self {
            cpu: Surface::new(),
            queued: Surface::new(),
            visible: Surface::new(),
            error: None,
        }
    }
    pub(crate) fn apply(&mut self, request: &Request) {
        match request {
            Request::Decompress { stationery, .. } | Request::CopyMap { stationery, .. } => {
                self.cpu.paper = *stationery
            }
            Request::InitWindows { .. } => {
                self.cpu.windows = [TextWindow::new(192, 80, 0), TextWindow::new(104, 24, 0)];
                self.cpu.shown = [false; 2];
            }
            Request::PutWindow(id) => {
                if *id < 2 {
                    self.cpu.shown[*id as usize] = true;
                }
            }
            Request::FillWindow { window, value } => {
                if let Some(w) = self.cpu.windows.get_mut(*window as usize) {
                    w.fill(*value);
                }
            }
            Request::Text {
                window,
                x,
                y,
                color,
                bytes,
                ..
            } => {
                if let Some(w) = self.cpu.windows.get_mut(*window as usize) {
                    if let Err(error) = print(w, bytes, *x, *y, [color[0], color[1], color[2]]) {
                        self.error = Some(error);
                    }
                }
            }
            Request::CopyWindow { window, .. } => {
                if *window < 2 {
                    let i = *window as usize;
                    self.queued.windows[i] = self.cpu.windows[i].clone();
                    self.queued.shown[i] = self.cpu.shown[i];
                }
            }
            Request::ShowBg(_) => {
                self.cpu.background = true;
                self.queued.background = true;
                self.queued.paper = self.cpu.paper;
            }
            // FreeAllWindowBuffers frees CPU allocation; the completed VRAM image
            // persists until the returning owner replaces its video resources.
            Request::Simple(Simple::FreeWindows) => {}
            Request::LoadPalette {
                source: PaletteSource::Stationery(t),
                ..
            } => self.cpu.paper = *t,
            _ => {}
        }
    }
    pub(crate) fn vblank(&mut self) {
        self.visible = self.queued.clone();
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer, palette: &[u16; 512], bg_coefficient: u8) {
        for y in 0..160usize {
            for x in 0..240usize {
                let mut index = 0usize;
                if self.visible.background {
                    let p = &PAPERS[self.visible.paper as usize];
                    let back = tile(p.tiles, 1, x % 8, y % 8);
                    if back != 0 {
                        index = back as usize;
                    }
                    let at = (y / 8 * 32 + x / 8) * 2;
                    let map = p
                        .map
                        .get(at..at + 2)
                        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
                    let gx = if map & 1024 != 0 { 7 - x % 8 } else { x % 8 };
                    let gy = if map & 2048 != 0 { 7 - y % 8 } else { y % 8 };
                    let n = tile(p.tiles, usize::from(map & 1023), gx, gy);
                    if n != 0 {
                        index = usize::from(map >> 12) * 16 + usize::from(n);
                    }
                    for (i, (left, top)) in [(24usize, 32usize), (120, 120)].into_iter().enumerate()
                    {
                        let w = &self.visible.windows[i];
                        if self.visible.shown[i]
                            && x >= left
                            && y >= top
                            && x < left + w.width()
                            && y < top + w.height()
                        {
                            let n = w.at(x - left, y - top);
                            if n != 0 {
                                index = 240 + usize::from(n);
                            }
                        }
                    }
                }
                let raw = palette[index];
                let mut channels = [0u8; 3];
                for (c, shift) in [0, 5, 10].into_iter().enumerate() {
                    let v = i32::from((raw >> shift) & 31);
                    let n = v + ((-v * i32::from(bg_coefficient)) >> 4);
                    channels[c] = ((n << 3) | (n >> 2)) as u8;
                }
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::rgb(channels[0], channels[1], channels[2]),
                );
            }
        }
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({"paper":self.visible.paper,"background":self.visible.background,"windows":self.visible.shown,"font_error":self.error.as_ref().map(|e|format!("{e:?}"))})
    }
}
fn tile(data: &[u8], index: usize, x: usize, y: usize) -> u8 {
    let b = data.get(index * 32 + y * 4 + x / 2).copied().unwrap_or(0);
    (b >> ((x & 1) * 4)) & 15
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/mail_read_font_original.rs"]
mod original_font_tests;
