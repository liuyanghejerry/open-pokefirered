//! Native player-PC mailbox windows. These surfaces overlay the field; field
//! messages and their asynchronous completion belong to the returning host.
use crate::mailbox::controller::{Request, Text};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{native_mail::NativeMailBank, TextWindow};

macro_rules! asset {
    ($n:literal) => {
        include_bytes!(concat!("../../../assets/mailbox_native/", $n))
    };
}
const LATIN: &[u8] = asset!("latin-normal.fwlatfont");
const JAPANESE: &[u8] = asset!("japanese-normal.fwjpnfont");
const LATIN_WIDTHS: &[u8] = asset!("latin-normal.widths");
const JAPANESE_WIDTHS: &[u8] = asset!("japanese-normal.widths");
const TEXT_PALETTE: &[u8] = asset!("text-window.gbapal");
const ARROWS: &[u8] = asset!("arrows.4bpp");
const ARROW_PALETTE: &[u8] = asset!("arrows.gbapal");
const SINE: &[u8] = asset!("sine256.bin");
const FRAMES: [&[u8]; 10] = [
    asset!("userframe-0.4bpp"),
    asset!("userframe-1.4bpp"),
    asset!("userframe-2.4bpp"),
    asset!("userframe-3.4bpp"),
    asset!("userframe-4.4bpp"),
    asset!("userframe-5.4bpp"),
    asset!("userframe-6.4bpp"),
    asset!("userframe-7.4bpp"),
    asset!("userframe-8.4bpp"),
    asset!("userframe-9.4bpp"),
];
const FRAME_PALETTES: [&[u8]; 10] = [
    asset!("userframe-0.gbapal"),
    asset!("userframe-1.gbapal"),
    asset!("userframe-2.gbapal"),
    asset!("userframe-3.gbapal"),
    asset!("userframe-4.gbapal"),
    asset!("userframe-5.gbapal"),
    asset!("userframe-6.gbapal"),
    asset!("userframe-7.gbapal"),
    asset!("userframe-8.gbapal"),
    asset!("userframe-9.gbapal"),
];
const CANCEL: &[u8] = asset!("gFameCheckerText_Cancel.bin");
const SELECTOR: &[u8] = asset!("gText_SelectorArrow2.bin");
const YES_NO: &[u8] = asset!("gText_YesNo.bin");

pub(crate) fn text_bytes(text: Text) -> Vec<u8> {
    match text {
        Text::ItemStorage => asset!("gText_ItemStorage.bin").as_slice(),
        Text::Mailbox => asset!("gText_Mailbox.bin").as_slice(),
        Text::TurnOff => asset!("gText_TurnOff.bin").as_slice(),
        Text::Read => asset!("gOtherText_Read.bin").as_slice(),
        Text::MoveToBag => asset!("gOtherText_MoveToBag.bin").as_slice(),
        Text::Give => asset!("gOtherText_Give2.bin").as_slice(),
        Text::Exit => asset!("gOtherText_Exit.bin").as_slice(),
        Text::WhatToDo => asset!("gText_WhatWouldYouLikeToDo.bin").as_slice(),
        Text::NoMail => asset!("gText_TheresNoMailHere.bin").as_slice(),
        Text::SelectedMail | Text::Expanded => {
            asset!("gText_WhatWouldYouLikeToDoWithPlayersMail.bin").as_slice()
        }
        Text::LostWarning => asset!("gText_MessageWillBeLost.bin").as_slice(),
        Text::BagFull => asset!("gText_BagIsFull.bin").as_slice(),
        Text::Erased => asset!("gText_MailReturnedToBagMessageErased.bin").as_slice(),
        Text::NoPokemon => asset!("gText_ThereIsNoPokemon.bin").as_slice(),
    }
    .to_vec()
}
pub(crate) fn expanded_selected(name: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let source = text_bytes(Text::SelectedMail);
    let end = name.iter().position(|b| *b == 255).unwrap_or(name.len());
    let mut at = 0;
    while at < source.len() {
        if source[at..].starts_with(&[0xfd, 2]) {
            result.extend_from_slice(&name[..end]);
            at += 2;
        } else {
            result.push(source[at]);
            at += 1;
        }
    }
    result
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FontError {
    TruncatedText,
    UnterminatedText,
    GlyphOutOfRange(u16, bool),
    UnsupportedCode(u8),
    UnsupportedFont(u8),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NormalGlyph {
    pub pixels: [u8; 128],
    pub width: u8,
    pub height: u8,
}
impl NormalGlyph {
    fn pixel(&self, x: usize, y: usize) -> u8 {
        let at = (y / 8) * 64 + (x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
        (self.pixels[at] >> ((x & 1) * 4)) & 15
    }
}
fn glyph_width(code: u16, japanese: bool) -> Result<u8, FontError> {
    if japanese && code == 0 {
        return Ok(10);
    }
    (if japanese {
        JAPANESE_WIDTHS
    } else {
        LATIN_WIDTHS
    })
    .get(code as usize)
    .copied()
    .ok_or(FontError::GlyphOutOfRange(code, japanese))
}

#[inline]
pub(crate) fn check_normal_glyph(code: u16, japanese: bool) -> Result<(), FontError> {
    let _ = glyph_width(code, japanese)?;
    if code == 0 {
        return Ok(());
    }
    let base = if japanese {
        2 * (0x100 * (code as usize >> 3) + 0x10 * (code as usize & 7))
    } else {
        code as usize * 64
    };
    let max_end = base + if japanese { 272 + 16 } else { 64 };
    let source = if japanese { JAPANESE } else { LATIN };
    if max_end <= source.len() {
        Ok(())
    } else {
        Err(FontError::GlyphOutOfRange(code, japanese))
    }
}
/// FONT_NORMAL is not Copy1: Japanese uses 12px variable-width cells, and
/// glyph zero in either language fills the entire cell with background color.
pub(crate) fn normal_glyph(
    code: u16,
    japanese: bool,
    colors: [u8; 3],
) -> Result<NormalGlyph, FontError> {
    let width = glyph_width(code, japanese)?;
    let mut out = NormalGlyph {
        pixels: [0; 128],
        width,
        height: if japanese { 12 } else { 14 },
    };
    if code == 0 {
        out.pixels.fill((colors[0] & 15) * 17);
        return Ok(out);
    }
    let base = if japanese {
        2 * (0x100 * (code as usize >> 3) + 0x10 * (code as usize & 7))
    } else {
        code as usize * 64
    };
    let source = if japanese { JAPANESE } else { LATIN };
    for tile in 0..4 {
        let off = base
            + if japanese {
                [0, 16, 256, 272][tile]
            } else {
                tile * 16
            };
        for y in 0..8 {
            for x in 0..8 {
                let b = *source
                    .get(off + y * 2 + if x < 4 { 1 } else { 0 })
                    .ok_or(FontError::GlyphOutOfRange(code, japanese))?;
                let shade = (b >> ((3 - x % 4) * 2)) & 3;
                let n = colors[if shade == 3 { 0 } else { shade as usize }] & 15;
                out.pixels[tile * 32 + y * 4 + x / 2] |= n << ((x & 1) * 4);
            }
        }
    }
    Ok(out)
}
fn arg(text: &[u8], at: &mut usize) -> Result<u8, FontError> {
    let b = *text.get(*at).ok_or(FontError::TruncatedText)?;
    *at += 1;
    Ok(b)
}
fn args<'a>(text: &'a [u8], at: &mut usize, code: u8) -> Result<&'a [u8], FontError> {
    let n = firered_data::text_codes::arg_count(code);
    let end = *at + n;
    let out = text.get(*at..end).ok_or(FontError::TruncatedText)?;
    *at = end;
    Ok(out)
}
fn width_checked(text: &[u8]) -> Result<i32, FontError> {
    let (mut at, mut jp, mut minimum, mut line, mut widest) = (0, false, 0u32, 0u32, 0u32);
    loop {
        let b = arg(text, &mut at)?;
        let code = match b {
            255 => return Ok(line.max(widest) as i32),
            254 => {
                widest = widest.max(line);
                line = 0;
                continue;
            }
            250 | 251 => continue,
            0xf9 => u16::from(arg(text, &mut at)?) | 256,
            0xfc => {
                let c = arg(text, &mut at)?;
                let a = args(text, &mut at, c)?;
                match c {
                    6 => {
                        if a[0] != 2 {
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
        line = line.wrapping_add(minimum.max(u32::from(glyph_width(code, jp)?)));
    }
}
pub(crate) fn normal_string_width(text: &[u8]) -> i32 {
    width_checked(text).expect("native static FONT_NORMAL label")
}
pub(crate) fn paint(
    w: &mut TextWindow,
    text: &[u8],
    x: u8,
    y: u8,
    spacing: u8,
    line_spacing: u8,
) -> Result<(u8, u8), FontError> {
    let (mut at, mut px, mut py, mut jp, mut colors, mut minimum) =
        (0, x, y, false, [1u8, 2, 3], 0u8);
    loop {
        let b = arg(text, &mut at)?;
        let code = match b {
            255 => return Ok((px, py)),
            254 => {
                px = x;
                py = py.wrapping_add(14 + line_spacing);
                continue;
            }
            0xf9 => u16::from(arg(text, &mut at)?) | 256,
            0xfc => {
                let c = arg(text, &mut at)?;
                let a = args(text, &mut at, c)?;
                match c {
                    1 => colors[1] = a[0] & 15,
                    2 => colors[0] = a[0] & 15,
                    3 => colors[2] = a[0] & 15,
                    4 => colors = [a[1] & 15, a[0] & 15, a[2] & 15],
                    5 | 7 => {}
                    6 => {
                        if a[0] != 2 {
                            return Err(FontError::UnsupportedFont(a[0]));
                        }
                    }
                    0xc => {
                        let next = *text.get(at).ok_or(FontError::TruncatedText)?;
                        let g = normal_glyph(u16::from(next), jp, colors)?;
                        blit(w, &g, px, py);
                        px = px.wrapping_add(if minimum != 0 {
                            g.width.max(minimum)
                        } else {
                            g.width.wrapping_add(if jp { spacing } else { 0 })
                        });
                    }
                    0xd | 0x12 => px = x.wrapping_add(a[0]),
                    0xe => py = y.wrapping_add(a[0]),
                    0xf => w.fill(colors[0]),
                    0x11 => px = px.wrapping_add(a[0]),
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
        let g = normal_glyph(code, jp, colors)?;
        blit(w, &g, px, py);
        px = px.wrapping_add(if minimum != 0 {
            g.width.max(minimum)
        } else {
            g.width.wrapping_add(if jp { spacing } else { 0 })
        });
    }
}
fn blit(w: &mut TextWindow, g: &NormalGlyph, x: u8, y: u8) {
    for gy in 0..g.height as usize {
        for gx in 0..g.width as usize {
            let n = g.pixel(gx, gy);
            if n != 0 {
                w.set(i32::from(x) + gx as i32, i32::from(y) + gy as i32, n);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Top,
    Title,
    List,
    Submenu,
    YesNo,
}
#[derive(Clone)]
struct Window {
    id: u8,
    role: Role,
    left: i32,
    top: i32,
    pixels: TextWindow,
    border: bool,
}
impl Window {
    fn new(id: u8, role: Role, left: i32, top: i32, width: usize, height: usize) -> Self {
        Self {
            id,
            role,
            left,
            top,
            pixels: TextWindow::new(width, height, 1),
            border: false,
        }
    }
}
#[derive(Clone, Default)]
struct Surface {
    windows: Vec<Window>,
    arrows: Option<(u16, u16, u32)>,
}
pub(crate) struct MailboxGraphics {
    frame: usize,
    cpu: Surface,
    queued: Surface,
    visible: Surface,
    list: Option<(u8, u16, u16)>,
    menu: Option<(u8, u8, u8, u8)>,
    error: Option<String>,
    arrow_age: u32,
}
impl MailboxGraphics {
    pub(crate) fn new(frame_type: u8) -> Self {
        Self {
            frame: usize::from(frame_type.min(9)),
            cpu: Surface::default(),
            queued: Surface::default(),
            visible: Surface::default(),
            list: None,
            menu: None,
            error: None,
            arrow_age: 0,
        }
    }
    fn fail(&mut self, e: FontError) {
        self.error = Some(format!("{e:?}"));
    }
    fn window_mut(&mut self, id: u8) -> Option<&mut Window> {
        self.cpu.windows.iter_mut().find(|w| w.id == id)
    }
    fn add(&mut self, w: Window) {
        self.cpu.windows.retain(|old| old.id != w.id);
        self.cpu.windows.push(w);
    }
    fn text(&mut self, id: u8, text: &[u8], x: u8, y: u8, spacing: u8) {
        if let Some(w) = self.window_mut(id) {
            if let Err(e) = paint(&mut w.pixels, text, x, y, spacing, 0) {
                self.fail(e);
            }
        }
    }
    fn queue(&mut self) {
        self.queued = self.cpu.clone();
    }
    pub(crate) fn apply(&mut self, r: &Request, bank: &NativeMailBank) {
        use Request::*;
        match r {
            WindowAdd { height, result } => self.add(Window::new(
                *result,
                Role::Top,
                8,
                8,
                104,
                usize::from(*height) * 8,
            )),
            WindowBorder(id) => {
                if let Some(w) = self.window_mut(*id) {
                    w.border = true;
                    w.pixels.fill(1);
                }
            }
            WindowClear(id) | TilemapClear(id) | WindowRemove(id) => {
                self.cpu.windows.retain(|w| w.id != *id);
            }
            GetAddWindow { role, id } => {
                let role = match role {
                    0 => Role::Title,
                    1 => Role::List,
                    2 => Role::Submenu,
                    _ => return,
                };
                if !self.cpu.windows.iter().any(|w| w.role == role) {
                    let (l, t, w, h) = match role {
                        Role::Title => (8, 8, 80, 16),
                        Role::List => (152, 8, 80, 144),
                        _ => (8, 8, 120, 64),
                    };
                    let mut window = Window::new(*id, role, l, t, w, h);
                    window.border = true;
                    self.add(window);
                }
            }
            TopText {
                window,
                left,
                spacing,
            } => {
                for (i, t) in [Text::ItemStorage, Text::Mailbox, Text::TurnOff]
                    .into_iter()
                    .enumerate()
                {
                    self.text(*window, &text_bytes(t), *left, 2 + i as u8 * 16, *spacing);
                }
            }
            SubmenuText { window, left } => {
                for (i, t) in [Text::Read, Text::MoveToBag, Text::Give, Text::Exit]
                    .into_iter()
                    .enumerate()
                {
                    self.text(*window, &text_bytes(t), *left, 2 + i as u8 * 16, 1);
                }
            }
            MenuInit { window, count } => {
                self.menu = Some((*window, *count, 0, 16));
                self.text(*window, SELECTOR, 0, 2, 1);
            }
            MailboxTitleText { window, x } => {
                self.text(*window, &text_bytes(Text::Mailbox), *x, 2, 1)
            }
            InitList {
                count, scroll, row, ..
            } => {
                self.list = Some((*count, *scroll, *row));
                self.menu = None;
                self.render_list(bank);
                self.queue();
            }
            AddArrows {
                count,
                page,
                scroll,
                ..
            } => {
                self.arrow_age = 0;
                self.cpu.arrows = Some((
                    *scroll,
                    (u16::from(*count) + 1).saturating_sub(u16::from(*page)),
                    0,
                ));
                self.queue();
            }
            GetScrollAndRow { scroll, row, .. } => self.update_list(*scroll, *row, bank),
            RemoveArrows(_) => {
                self.cpu.arrows = None;
                self.queued.arrows = None;
            }
            MailboxRemoveWindow(role) => {
                let role = match role {
                    0 => Role::Title,
                    1 => Role::List,
                    2 => Role::Submenu,
                    _ => return,
                };
                self.cpu.windows.retain(|w| w.role != role);
            }
            YesNoDefault => {
                let id = 254;
                let mut w = Window::new(id, Role::YesNo, 168, 72, 48, 32);
                w.border = true;
                self.add(w);
                self.text(id, YES_NO, 8, 2, 1);
                self.menu = Some((id, 2, 0, 14));
                self.text(id, SELECTOR, 0, 2, 1);
                self.queue();
            }
            YesNoInput(v) => {
                if *v != -2 {
                    self.cpu.windows.retain(|w| w.role != Role::YesNo);
                    self.menu = None;
                    self.queue();
                }
            }
            BgCopy => self.queue(),
            CleanupFieldWindows => {
                self.cpu = Surface::default();
                self.queue();
                self.menu = None;
                self.list = None;
            }
            _ => {}
        }
    }
    fn render_list(&mut self, bank: &NativeMailBank) {
        let Some((count, scroll, row)) = self.list else {
            return;
        };
        let Some(id) = self
            .cpu
            .windows
            .iter()
            .find(|w| w.role == Role::List)
            .map(|w| w.id)
        else {
            return;
        };
        if let Some(w) = self.window_mut(id) {
            w.pixels.fill(1);
        }
        for i in 0..8u16 {
            let index = scroll + i;
            if index > u16::from(count) {
                break;
            }
            let y = 10 + (i as u8) * 16;
            if index == u16::from(count) {
                self.text(id, CANCEL, 8, y, 0);
            } else if index < 10 {
                let name = bank.0[6 + index as usize].sender();
                let Some(end) = name.iter().position(|b| *b == 255) else {
                    self.fail(FontError::UnterminatedText);
                    continue;
                };
                if end <= 5 {
                    match crate::mail_read_render::internationalize(&name[..=end]) {
                        Ok(b) => self.text(id, &b, 8, y, 0),
                        Err(_) => self.fail(FontError::TruncatedText),
                    }
                } else {
                    self.text(id, &name[..=end], 8, y, 0);
                }
            }
        }
        self.text(id, SELECTOR, 0, 10 + (row.min(7) as u8) * 16, 0);
    }
    pub(crate) fn update_list(&mut self, scroll: u16, row: u16, bank: &NativeMailBank) {
        if let Some((count, _, _)) = self.list {
            self.list = Some((count, scroll, row));
            self.render_list(bank);
            if let Some((s, _, _)) = &mut self.cpu.arrows {
                *s = scroll;
            }
            self.queue();
        }
    }
    pub(crate) fn set_menu_cursor(&mut self, row: u8) {
        if let Some((id, count, old, height)) = self.menu {
            let row = row.min(count.saturating_sub(1));
            if let Some(w) = self.window_mut(id) {
                w.pixels.fill_rect(0, i32::from(2 + old * height), 8, 14, 1);
            }
            self.text(id, SELECTOR, 0, 2 + row * height, 1);
            self.menu = Some((id, count, row, height));
            self.queue();
        }
    }
    /// Called once per native AnimateSprites opportunity, before the VBlank
    /// that publishes OAM. Creation's first callback initializes the animation.
    pub(crate) fn animate(&mut self) {
        if let Some((_, _, age)) = &mut self.cpu.arrows {
            self.arrow_age = self.arrow_age.wrapping_add(1);
            *age = self.arrow_age;
            self.queued.arrows = self.cpu.arrows;
        }
    }
    pub(crate) fn vblank(&mut self) {
        self.visible = self.queued.clone();
    }
    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        for w in &self.visible.windows {
            draw_window(fb, w, FRAMES[self.frame], FRAME_PALETTES[self.frame]);
        }
        if let Some((scroll, end, age)) = self.visible.arrows {
            if scroll != 0 {
                draw_arrow(fb, 194, 12, false, age);
            }
            if scroll != end {
                draw_arrow(fb, 194, 148, true, age);
            }
        }
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({"frame":self.frame,"windows":self.visible.windows.iter().map(|w|format!("{:?}",w.role)).collect::<Vec<_>>(),"cpu_windows":self.cpu.windows.len(),"queued_windows":self.queued.windows.len(),"list":self.list,"menu":self.menu,"arrows":self.visible.arrows,"error":self.error})
    }
}
fn rgb(palette: &[u8], n: u8) -> Rgba {
    let at = usize::from(n) * 2;
    let v = u16::from_le_bytes([palette[at], palette[at + 1]]);
    let e = |s: u32| {
        let c = ((v >> s) & 31u16) as u8;
        (c << 3) | (c >> 2)
    };
    Rgba::rgb(e(0), e(5), e(10))
}
fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: Rgba) {
    if x >= 0 && y >= 0 && x < fb.width as i32 && y < fb.height as i32 {
        fb.set_pixel(x as u32, y as u32, c);
    }
}
fn tile(data: &[u8], index: usize, x: usize, y: usize) -> u8 {
    (data[index * 32 + y * 4 + x / 2] >> ((x & 1) * 4)) & 15
}
fn draw_window(fb: &mut FrameBuffer, w: &Window, frame: &[u8], frame_palette: &[u8]) {
    let cols = w.pixels.width() / 8;
    let rows = w.pixels.height() / 8;
    if w.border {
        for ty in -1..=rows as i32 {
            for tx in -1..=cols as i32 {
                if ty >= 0 && ty < rows as i32 && tx >= 0 && tx < cols as i32 {
                    continue;
                }
                let index = match (ty, tx) {
                    (-1, -1) => 0,
                    (-1, x) if x == cols as i32 => 2,
                    (-1, _) => 1,
                    (y, -1) if y == rows as i32 => 6,
                    (y, x) if y == rows as i32 && x == cols as i32 => 8,
                    (y, _) if y == rows as i32 => 7,
                    (_, -1) => 3,
                    _ => 5,
                };
                let palette = if w.role == Role::YesNo {
                    TEXT_PALETTE
                } else {
                    frame_palette
                };
                for y in 0..8 {
                    for x in 0..8 {
                        let n = tile(frame, index, x, y);
                        if n != 0 {
                            put(
                                fb,
                                w.left + tx * 8 + x as i32,
                                w.top + ty * 8 + y as i32,
                                rgb(palette, n),
                            );
                        }
                    }
                }
            }
        }
    }
    for y in 0..w.pixels.height() {
        for x in 0..w.pixels.width() {
            let n = w.pixels.at(x, y);
            if n != 0 {
                put(
                    fb,
                    w.left + x as i32,
                    w.top + y as i32,
                    rgb(TEXT_PALETTE, n),
                );
            }
        }
    }
}
fn draw_arrow(fb: &mut FrameBuffer, cx: i32, cy: i32, down: bool, age: u32) {
    let phase = if age <= 1 {
        0
    } else {
        (age - 2).wrapping_mul(8) as u8
    };
    let phase = if down { 0u8.wrapping_sub(phase) } else { phase };
    let at = usize::from(phase) * 2;
    let offset = i32::from(i16::from_le_bytes([SINE[at], SINE[at + 1]])) * 2 / 256;
    for y in 0..16 {
        for x in 0..16 {
            let sy = if down { 15 - y } else { y };
            let n = tile(ARROWS, 4 + (sy / 8) * 2 + x / 8, x % 8, sy % 8);
            if n != 0 {
                put(
                    fb,
                    cx - 8 + x as i32,
                    cy - 8 + y as i32 + offset,
                    rgb(ARROW_PALETTE, n),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/mailbox_render_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/mailbox_render_yesno_original.rs"]
mod yesno_original;
