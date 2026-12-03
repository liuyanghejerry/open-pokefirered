//! Original PCBOX BAG / TM CASE / BERRY POUCH presentation.
//! The controller supplies source list/window/fade facts and calls sprite
//! services at the original task points, then `animate` after the task.

use crate::storage_item_bag::{BagMessage, BagScreen, BagView};
use dotzuki_engine::render::{FrameBuffer, Rgba};
#[path = "storage_item_bag_render/data.rs"]
mod data;
#[path = "teachy_bag_render.rs"]
pub(crate) mod teachy;
#[path = "tm_context_render.rs"]
pub(crate) mod tm_context;
#[path="field_bag_context_render.rs"]
pub(crate) mod field_context;
#[path="pouch_context_render.rs"]
pub(crate) mod pouch_context;
macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../assets/recreation-storage-items/effects/baggraphics/assets/",
            $name
        ))
    };
}
const BAG_TILES: &[u8] = asset!("gBagBg_Gfx.4bpp");
const BAG_MAP: &[u8] = asset!("gBagBg_Tilemap.bin");
const BAG_PAL: &[u8] = asset!("gBagBgPalette.gbapal");
const BAG_FEMALE_PAL: &[u8] = asset!("gBagBgPalette_FemaleOverride.gbapal");
const BAG_MALE: &[u8] = asset!("gBagMale_Gfx.4bpp");
const BAG_FEMALE: &[u8] = asset!("gBagFemale_Gfx.4bpp");
const BAG_OBJ_PAL: &[u8] = asset!("gBag_Pal.gbapal");
const BAG_LIST_MAP: &[u8] = asset!("bag_list_map.bin");
const BAG_TEXT_PAL: &[u8] = asset!("bag_window_palette.gbapal");
const TM_TILES: &[u8] = asset!("gTMCase_Gfx.4bpp");
const TM_BACK_MAP: &[u8] = asset!("gTMCaseMenu_Tilemap.bin");
const TM_CASE_MAP: &[u8] = asset!("gTMCase_Tilemap.bin");
const TM_MALE_PAL: &[u8] = asset!("gTMCaseMenu_Male_Pal.gbapal");
const TM_FEMALE_PAL: &[u8] = asset!("gTMCaseMenu_Female_Pal.gbapal");
const DISC_TILES: &[u8] = asset!("gTMCaseDisc_Gfx.4bpp");
const DISC_PAL1: &[u8] = asset!("gTMCaseDiscTypes1_Pal.gbapal");
const DISC_PAL2: &[u8] = asset!("gTMCaseDiscTypes2_Pal.gbapal");
const HM_TILES: &[u8] = asset!("gTMCaseHM_Gfx.4bpp");
const POUCH_TILES: &[u8] = asset!("gBerryPouchBgGfx.4bpp");
const POUCH_MAP: &[u8] = asset!("gBerryPouchBg1Tilemap.bin");
const POUCH_PAL: &[u8] = asset!("gBerryPouchBgPals.gbapal");
const POUCH_FEMALE_PAL: &[u8] = asset!("gBerryPouchBgPal0FemaleOverride.gbapal");
const POUCH_OBJ: &[u8] = asset!("gBerryPouchSpriteTiles.4bpp");
const POUCH_OBJ_PAL: &[u8] = asset!("gBerryPouchSpritePalette.gbapal");
const STD_PAL: &[u8] = asset!("standard_menu_palette.gbapal");
const INFO_TILES: &[u8] = asset!("gMenuInfoElements_Gfx.4bpp");
const INFO_PAL: &[u8] = asset!("gMenuInfoElements2_Pal.gbapal");
const MESSAGE_TILES: &[u8] = asset!("menu_message_tiles.4bpp");
const MESSAGE_PAL: &[u8] = asset!("menu_message_palette.gbapal");
const REGISTERED_BUTTON: &[u8] = include_bytes!("../../../assets/teachy_tv_native/select_button.4bpp");
const ARROW_TILES: &[u8] = asset!("scroll_arrow_tiles.4bpp");
const ARROW_PAL: &[u8] = asset!("scroll_arrow_palette.gbapal");
const NORMAL: &[u8] = asset!("latin_normal.row2bpp");
const SMALL: &[u8] = asset!("latin_small.row2bpp");
const NORMAL_WIDTHS: &[u8] = asset!("latin_normal_widths.bin");
const SMALL_WIDTHS: &[u8] = asset!("latin_small_widths.bin");
const COPY1_WIDTHS: &[u8] = asset!("latin_copy1_widths.bin");
const TEXT: &[u8] = asset!("text.bin");

#[derive(Clone, Debug)]
struct Wobble {
    anim: u8,
    command: u8,
    delay: u8,
    rotation: u16,
    beginning: bool,
    ended: bool,
    wait: bool,
}
impl Wobble {
    fn new() -> Self {
        Self {
            anim: 0,
            command: 0,
            delay: 0,
            rotation: 0,
            beginning: true,
            ended: false,
            wait: false,
        }
    }
    fn start(&mut self, anim: u8) {
        self.anim = anim;
        self.command = 0;
        self.delay = 0;
        self.rotation = 0;
        self.beginning = true;
        self.ended = false;
    }
    fn shake(&mut self) {
        if self.ended {
            self.start(1);
            self.wait = true;
        }
    }
    fn relative(&mut self, delta: i16) {
        self.rotation = self.rotation.wrapping_add((delta as u16) << 8);
    }
    fn animate(&mut self) {
        if self.wait && self.ended {
            self.start(0);
            self.wait = false;
        }
        const SHAKE: [(i16, u8); 4] = [(-2, 2), (2, 4), (-2, 4), (2, 2)];
        if self.beginning {
            self.beginning = false;
            self.ended = false;
            self.command = 0;
            if self.anim == 0 {
                self.rotation = 0;
                self.delay = 0;
            } else {
                self.relative(-2);
                self.delay = 1;
            }
        } else if self.delay != 0 {
            self.delay -= 1;
            self.relative(SHAKE[self.command as usize].0);
        } else if self.anim == 0 || self.command == 3 {
            self.ended = true;
        } else {
            self.command += 1;
            let (d, n) = SHAKE[self.command as usize];
            self.relative(d);
            self.delay = n - 1;
        }
    }
    fn matrix(&self) -> (i32, i32, i32, i32) {
        // These programs visit only 0/±2/±4. The original Q8.8 table's
        // coefficients are independently compared to mGBA's BIOS service
        // for this finite domain; this is not a full BIOS implementation.
        let t = firered_data::trig::sine_table();
        let n = (self.rotation >> 8) as usize;
        let sin = i32::from(t[n]);
        let cos = i32::from(t[(n + 64) & 255]);
        (cos, -sin, sin, cos)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct BagSprites {
    screen: BagScreen,
    pocket: u8,
    item: u16,
    item_visible: bool,
    bag_y2: i16,
    bag_frame: u8,
    bag_age: u8,
    bag_switching: bool,
    wobble: Wobble,
    disc_item: u16,
    disc_pending: u16,
    disc_x: i16,
    disc_y: i16,
    disc_y2: i16,
    disc_state: u8,
    disc_swapping: bool,
    arrow_age: u32,
    arrows_present: bool,
}
impl BagSprites {
    pub fn new(view: &BagView<'_>) -> Self {
        let mut s = Self {
            screen: view.screen,
            pocket: view.visual_pocket,
            item: view.selected_item,
            item_visible: true,
            bag_y2: 0,
            bag_frame: 0,
            bag_age: 0,
            bag_switching: false,
            wobble: Wobble::new(),
            disc_item: view.selected_item,
            disc_pending: 0,
            disc_x: 0,
            disc_y: 0,
            disc_y2: 0,
            disc_state: 0,
            disc_swapping: false,
            arrow_age: 0,
            arrows_present: true,
        };
        if s.screen == BagScreen::Main {
            s.pocket_changed(view.visual_pocket);
            s.item_initialized(view.selected_item);
            // The initial loader creates arrows after the bag sprite; a
            // later pocket switch removes them until its list is rebuilt.
            s.scroll_arrows_created();
        }
        if s.screen == BagScreen::TmCase {
            s.disc_item = if view.selected_item >= 375 {
                0
            } else {
                view.selected_item
            };
            s.set_disc_position(s.disc_item);
        }
        s
    }
    pub fn item_initialized(&mut self, item: u16) {
        self.item = item;
        self.item_visible = true;
    }
    pub fn item_changed(&mut self, item: u16) {
        self.item_initialized(item);
        if self.screen == BagScreen::TmCase {
            self.disc_pending = if item >= 375 { 0 } else { item };
            self.disc_state = 0;
            self.disc_swapping = true;
        } else {
            self.wobble.shake();
        }
    }
    pub fn pocket_changed(&mut self, pocket: u8) {
        self.pocket = pocket;
        self.bag_y2 = -5;
        self.bag_age = 0;
        self.bag_frame = 0;
        self.bag_switching = true;
        self.item_visible = false;
        self.arrows_present = false;
    }
    pub fn scroll_arrows_created(&mut self) {
        self.arrow_age = 0;
        self.arrows_present = true;
    }
    pub fn scroll_arrows_removed(&mut self) {
        self.arrows_present = false;
    }
    pub(crate) fn refresh_pouch(&mut self, item: u16, cursor_moved: bool, arrows: bool) {
        debug_assert_eq!(self.screen, BagScreen::BerryPouch);
        if cursor_moved { self.item_changed(item); }
        else { self.item_initialized(item); }
        if arrows && !self.arrows_present { self.scroll_arrows_created(); }
        else if !arrows { self.scroll_arrows_removed(); }
    }
    fn set_disc_position(&mut self, item: u16) {
        if item == 0 {
            self.disc_x = 27;
            self.disc_y = 54;
            self.disc_y2 = 20;
            return;
        }
        let mut index = item.wrapping_sub(289) as u8;
        if index >= 50 {
            index -= 50;
        } else {
            index += 8;
        }
        self.disc_x = 41 - (14 * i16::from(index) / 58);
        self.disc_y = 46 + (8 * i16::from(index) / 58);
    }
    pub fn animate(&mut self) {
        if self.screen == BagScreen::Main {
            if self.bag_switching {
                if self.bag_y2 != 0 {
                    self.bag_y2 += 1;
                } else {
                    self.bag_switching = false;
                }
            }
            self.bag_age = self.bag_age.saturating_add(1);
            self.bag_frame = if self.bag_age <= 5 {
                0
            } else {
                match self.pocket {
                    0 => 2,
                    1 => 3,
                    _ => 1,
                }
            };
        }
        if self.screen == BagScreen::TmCase && self.disc_swapping {
            if self.disc_state == 0 {
                if self.disc_y2 >= 20 {
                    if self.disc_pending == 0 {
                        self.disc_swapping = false;
                    } else {
                        self.disc_state = 1;
                        self.disc_item = self.disc_pending;
                        self.set_disc_position(self.disc_item);
                    }
                } else {
                    self.disc_y2 += 10;
                }
            } else if self.disc_y2 <= 0 {
                self.disc_swapping = false;
            } else {
                self.disc_y2 -= 10;
            }
        }
        if self.screen != BagScreen::TmCase {
            self.wobble.animate();
        }
        if self.arrows_present {
            self.arrow_age = self.arrow_age.wrapping_add(1);
        }
    }
}

fn word(raw: &[u8], index: usize) -> u16 {
    let at = index * 2;
    u16::from_le_bytes([raw[at], raw[at + 1]])
}
fn rgb(word: u16, fade: u8) -> Rgba {
    let f = 16 - u16::from(fade.min(16));
    let c = |shift: u16| {
        let n = (((word >> shift) & 31u16) * f) >> 4;
        (n * 255 / 31) as u8
    };
    Rgba::rgb(c(0), c(5), c(10))
}
// Source C text-window raster references use exact RGB5 bit replication.
// Background PNG assets retain their separately qualified converter output.
fn font_rgb(word: u16, fade: u8) -> Rgba {
    let channel = |shift: u16| {
        let n = ((((word >> shift) & 31u16) * (16 - u16::from(fade.min(16)))) >> 4) as u8;
        (n << 3) | (n >> 2)
    };
    Rgba::rgb(channel(0), channel(5), channel(10))
}
fn put(fb: &mut FrameBuffer, x: i32, y: i32, color: Rgba) {
    if x >= 0 && y >= 0 && x < fb.width as i32 && y < fb.height as i32 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}
fn tile_pixel(raw: &[u8], base: usize, columns: usize, x: usize, y: usize) -> u8 {
    let at = base + ((y / 8) * columns + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
    raw.get(at).map_or(0, |b| (b >> (4 * (x % 2))) & 15)
}
fn common(name: &str) -> &'static [u8] {
    let (_, at, len) = data::COMMON
        .iter()
        .find(|(n, _, _)| *n == name)
        .expect("original common text");
    &TEXT[*at..*at + *len]
}
fn name(item: u16) -> &'static [u8] {
    let (at, len) = data::ITEM_NAMES[if item >= 375 { 0 } else { item as usize }];
    &TEXT[at..at + len]
}

/// Native encoded stream for TM/Bag's shared error printer. Keep expansion
/// separate from rasterization so its real text-printer window can be used.
pub(crate) fn item_cant_be_held_text(item:u16)->Vec<u8> {
    let mut text=Vec::new();
    let raw=common("gText_ItemCantBeHeld");
    let mut at=0;
    while at<raw.len() {
        if raw[at]==253 {
            debug_assert_eq!(raw[at+1],2);
            text.extend(name(item).iter().copied().take_while(|b|*b!=255));at+=2;
        } else {if raw[at]!=255 {text.push(raw[at]);}at+=1;}
    }
    text.push(255);text
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum BagNativeText {CantWriteMail,NoPokemon}

pub(crate) fn bag_native_text(text:BagNativeText)->&'static [u8] {
    match text {
        BagNativeText::CantWriteMail=>common("gText_CantWriteMailHere"),
        BagNativeText::NoPokemon=>include_bytes!("../../../assets/mailbox_native/gText_ThereIsNoPokemon.bin"),
    }
}

/// Draw the already committed native printer pixels; no reconstruction from
/// diagnostic glyph counts or a newly rendered string happens here.
pub(crate) fn draw_message_pixels(fb:&mut FrameBuffer,pixels:&firered_data::TextWindow,fade:u8) {
    for y in 0..pixels.height() {for x in 0..pixels.width() {
        put(fb,16+x as i32,120+y as i32,
            font_rgb(word(MESSAGE_PAL,pixels.at(x,y)as usize),fade));
    }}
}
fn append(out: &mut Vec<u8>, text: &[u8]) {
    out.extend_from_slice(text.strip_suffix(&[255]).unwrap_or(text));
}
fn number(out: &mut Vec<u8>, value: u16, digits: usize, zeros: bool) {
    let mut buf = [0u8; 8];
    let mut len = 0usize;
    number_buf(&mut buf, &mut len, value, digits, zeros);
    out.extend_from_slice(&buf[..len]);
}
fn append_buf(out: &mut [u8], len: &mut usize, text: &[u8]) {
    let trimmed = text.strip_suffix(&[255]).unwrap_or(text);
    let end = *len + trimmed.len();
    out[*len..end].copy_from_slice(trimmed);
    *len = end;
}
fn number_buf(out: &mut [u8], len: &mut usize, value: u16, digits: usize, zeros: bool) {
    let mut tmp = [0u8; 8];
    let mut v = value;
    let mut d = 0usize;
    if v == 0 {
        tmp[0] = b'0';
        d = 1;
    } else {
        while v > 0 {
            tmp[d] = b'0' + (v % 10) as u8;
            v /= 10;
            d += 1;
        }
        tmp[..d].reverse();
    }
    let pad = digits.saturating_sub(d);
    for _ in 0..pad {
        out[*len] = if zeros { 0xa1 } else { 0 };
        *len += 1;
    }
    for &b in &tmp[..d] {
        out[*len] = 0xa1 + b - b'0';
        *len += 1;
    }
}
pub(crate) fn tm_info(item: u16) -> Option<&'static (usize, usize, u8, u8, u8, u8)> {
    data::TM_INFO.get(item.checked_sub(289)? as usize)
}
fn font_info(font: u8) -> (&'static [u8], &'static [u8], usize, usize) {
    match font {
        0 => (SMALL, SMALL_WIDTHS, 8, 13),
        1 => (NORMAL, COPY1_WIDTHS, 16, 14),
        _ => (NORMAL, NORMAL_WIDTHS, 16, 14),
    }
}
fn width(font: u8, text: &[u8]) -> i32 {
    let (_, w, _, _) = font_info(font);
    text.iter()
        .take_while(|&&b| b != 255)
        .map(|b| i32::from(w[*b as usize]))
        .sum()
}

#[allow(clippy::too_many_arguments)]
fn print(
    fb: &mut FrameBuffer,
    bounds: (i32, i32, i32, i32),
    font: u8,
    text: &[u8],
    pos: (i32, i32),
    _spacing: i32,
    line_spacing: i32,
    mut colors: [u8; 3],
    palette: &[u8],
    fade: u8,
    limit: Option<usize>,
) {
    let (mut x, mut y) = (pos.0, pos.1);
    let origin = x;
    let (mut at, mut current_font, mut glyphs) = (0, font, 0);
    while at < text.len() {
        let code = text[at];
        at += 1;
        match code {
            255 => break,
            254 => {
                x = origin;
                y += font_info(current_font).3 as i32 + line_spacing;
                continue;
            }
            252 => {
                let control = text[at];
                at += 1;
                match control {
                    1 => {
                        colors[1] = text[at];
                        at += 1;
                    }
                    2 => {
                        colors[0] = text[at];
                        at += 1;
                    }
                    3 => {
                        colors[2] = text[at];
                        at += 1;
                    }
                    4 => {
                        colors = [text[at + 1], text[at], text[at + 2]];
                        at += 3;
                    }
                    6 => {
                        current_font = text[at];
                        at += 1;
                    }
                    0x11 | 0x12 | 0x13 => {
                        let value = i32::from(text[at]);
                        at += 1;
                        let end = if control == 0x11 {
                            x + value
                        } else {
                            origin + value
                        };
                        if control != 0x12 && colors[0] != 0 {
                            for py in 0..font_info(current_font).3 as i32 {
                                for px in x..end {
                                    if px >= 0 && px < bounds.2 && y + py >= 0 && y + py < bounds.3
                                    {
                                        put(
                                            fb,
                                            bounds.0 + px,
                                            bounds.1 + y + py,
                                            font_rgb(word(palette, colors[0] as usize), fade),
                                        );
                                    }
                                }
                            }
                        }
                        if end > x || control == 0x12 {
                            x = end;
                        }
                    }
                    _ => panic!("unhandled original bag text control{control}"),
                }
                continue;
            }
            _ => {}
        }
        if limit.is_some_and(|n| glyphs >= n) {
            break;
        }
        glyphs += 1;
        let glyph = if code == 249 {
            let g = 256 + text[at] as usize;
            at += 1;
            g
        } else {
            code as usize
        };
        let (raw, widths, cell, height) = font_info(current_font);
        let w = usize::from(widths[glyph]);
        for py in 0..height {
            for px in 0..w {
                let at = glyph * cell * 4 + py * cell / 4 + px / 4;
                let shade = raw[at] >> (6 - 2 * (px % 4)) & 3;
                let index = match shade {
                    1 => colors[1],
                    2 => colors[2],
                    _ => colors[0],
                };
                let (xx, yy) = (x + px as i32, y + py as i32);
                if index != 0 && xx >= 0 && xx < bounds.2 && yy >= 0 && yy < bounds.3 {
                    put(
                        fb,
                        bounds.0 + xx,
                        bounds.1 + yy,
                        font_rgb(word(palette, index as usize), fade),
                    );
                }
            }
        }
        // RenderText Latin glyphs ignore template.letterSpacing; only its
        // Japanese branch and keypad-icon service add that parameter.
        x += w as i32;
    }
}

fn bg_palette(screen: BagScreen, female: bool, bank: usize) -> &'static [u8] {
    match screen {
        BagScreen::Main => {
            if female && bank == 0 {
                BAG_FEMALE_PAL
            } else {
                &BAG_PAL[bank * 32..bank * 32 + 32]
            }
        }
        BagScreen::TmCase => {
            let p = if female { TM_FEMALE_PAL } else { TM_MALE_PAL };
            &p[bank * 32..bank * 32 + 32]
        }
        BagScreen::BerryPouch => {
            if female && bank == 0 {
                POUCH_FEMALE_PAL
            } else {
                &POUCH_PAL[bank * 32..bank * 32 + 32]
            }
        }
    }
}
fn draw_bg(fb: &mut FrameBuffer, view: &BagView<'_>, tiles: &[u8], map: &[u8], foreground: bool) {
    draw_bg_with_fades(fb,view,tiles,map,foreground,None,None);
}
fn draw_bg_with_fades(fb: &mut FrameBuffer, view: &BagView<'_>, tiles: &[u8], map: &[u8], foreground: bool,
    fades:Option<&[u8;32]>,description_shade:Option<bool>) {
    if view.screen==BagScreen::BerryPouch && !foreground {
        if let Some(pixels)=firered_data::studio_screen_art::layer("berry_pouch_bg") {
            for y in 0..160usize {for x in 0..240usize {
                let at=(y*240+x)*4;
                put(fb,x as i32,y as i32,authored_rgb(&pixels[at..at+4],view.fade_bg));
            }}
            return;
        }
    }
    let bank_count = match view.screen {
        BagScreen::Main => BAG_PAL.len() / 32,
        BagScreen::TmCase => TM_MALE_PAL.len() / 32,
        BagScreen::BerryPouch => POUCH_PAL.len() / 32,
    };
    let pal_lut: [[Rgba; 16]; 16] = std::array::from_fn(|bank| {
        if bank < bank_count {
            let p = bg_palette(view.screen, view.female, bank);
            let f = fades.map_or(view.fade_bg, |arr| arr[bank]);
            std::array::from_fn(|idx| rgb(word(p, idx), f))
        } else {
            [Rgba::BLACK; 16]
        }
    });
    let backdrop = pal_lut[0][0];
    let fast = fb.width >= 240 && fb.height >= 160;
    let stride = fb.width as usize * 4;
    for y in 0..160usize {
        let row_start = y * stride;
        for x in 0..240usize {
            let mut entry = word(map, (y >> 3) * 32 + (x >> 3));
            if view.screen == BagScreen::Main {
                if let Some(rows) = view.pocket_switch_revealed_rows {
                    if (88..232).contains(&x) && (8..104).contains(&y) {
                        let row = (y >> 3) - 1;
                        let rows = usize::from(rows.min(12));
                        entry = if row < 12 - rows {
                            0x2d
                        } else {
                            word(BAG_LIST_MAP, row * 18 + ((x >> 3) - 11))
                        };
                    }
                }
            }
            let (mut px, mut py) = (x & 7, y & 7);
            if entry & 1024 != 0 {
                px = 7 - px;
            }
            if entry & 2048 != 0 {
                py = 7 - py;
            }
            let index = tile_pixel(tiles, usize::from(entry & 1023) * 32, 1, px, py);
            if index == 0 {
                if !foreground {
                    if fast {
                        fb.data[row_start + x * 4..row_start + x * 4 + 4]
                            .copy_from_slice(&[backdrop.r, backdrop.g, backdrop.b, 255]);
                    } else {
                        put(fb, x as i32, y as i32, backdrop);
                    }
                }
                continue;
            }
            let mut bank = usize::from(entry >> 12);
            if !foreground {
                if let Some(shade)=description_shade {
                    if view.screen==BagScreen::TmCase&&y>=96 {bank=if shade{3}else{1};}
                    if view.screen==BagScreen::Main&&y>=112 {bank=if shade{2}else{1};}
                }
            }
            if view.selected_cursor && !foreground && description_shade.is_none() {
                if view.screen == BagScreen::TmCase && y >= 96 {
                    bank = 3;
                }
                if view.screen == BagScreen::BerryPouch && y >= 128 {
                    bank = 2;
                }
            }
            let c = pal_lut[bank][index as usize];
            if fast {
                fb.data[row_start + x * 4..row_start + x * 4 + 4]
                    .copy_from_slice(&[c.r, c.g, c.b, 255]);
            } else {
                put(fb, x as i32, y as i32, c);
            }
        }
    }
}
fn draw_obj(
    fb: &mut FrameBuffer,
    raw: &[u8],
    palette: &[u8],
    size: usize,
    base: usize,
    center: (i32, i32),
    matrix: (i32, i32, i32, i32),
    fade: u8,
) {
    let half = size as i32 / 2;
    let (a, b, c, d) = matrix;
    for dy in -half..half {
        for dx in -half..half {
            let sx = (a * dx + b * dy + (half << 8)) >> 8;
            let sy = (c * dx + d * dy + (half << 8)) >> 8;
            if sx < 0 || sy < 0 || sx >= size as i32 || sy >= size as i32 {
                continue;
            }
            let index = tile_pixel(raw, base, size / 8, sx as usize, sy as usize);
            if index != 0 {
                put(
                    fb,
                    center.0 + dx,
                    center.1 + dy,
                    rgb(word(palette, index as usize), fade),
                );
            }
        }
    }
}
fn authored_rgb(pixel: &[u8], fade: u8) -> Rgba {
    let scale=16-u16::from(fade.min(16));
    Rgba::new((u16::from(pixel[0])*scale/16) as u8,
        (u16::from(pixel[1])*scale/16) as u8,(u16::from(pixel[2])*scale/16) as u8,pixel[3])
}
fn draw_pouch_sprite(fb: &mut FrameBuffer, matrix: (i32,i32,i32,i32), fade: u8) {
    let Some(pixels)=firered_data::studio_screen_art::layer("berry_pouch_sprite") else {
        draw_obj(fb,POUCH_OBJ,POUCH_OBJ_PAL,64,0,(40,76),matrix,fade);return;
    };
    let (a,b,c,d)=matrix;
    for dy in -32..32 {for dx in -32..32 {
        let sx=(a*dx+b*dy+(32<<8))>>8;
        let sy=(c*dx+d*dy+(32<<8))>>8;
        if !(0..64).contains(&sx)||!(0..64).contains(&sy) {continue;}
        let at=(sy as usize*64+sx as usize)*4;
        if pixels[at+3]!=0 {put(fb,40+dx,76+dy,authored_rgb(&pixels[at..at+4],fade));}
    }}
}
fn draw_item(fb: &mut FrameBuffer, item: u16, cy: i32, fade: u8) {
    let item = if item == 0 { 375 } else { item };
    for y in 0..24 {
        for x in 0..24 {
            if let Some(pixel) = crate::storage_item_icons::icon_pixel(item, x, y) {
                // Recover original RGB5 before source black fade; no8bit rounding.
                let word = u16::from(pixel.r >> 3)
                    | (u16::from(pixel.g >> 3) << 5)
                    | (u16::from(pixel.b >> 3) << 10);
                put(fb, 8 + x, cy - 16 + y, rgb(word, fade));
            }
        }
    }
}
fn draw_arrows(fb: &mut FrameBuffer, view: &BagView<'_>, sprites: &BagSprites) {
    if !sprites.arrows_present || view.selected_cursor || view.pocket_switch_revealed_rows.is_some()
    {
        return;
    }
    let fully_down = view.rows.len() + 1 - usize::from(view.max_showed);
    let n = if sprites.arrow_age < 2 {
        0
    } else {
        ((sprites.arrow_age - 2) * 8 & 255) as usize
    };
    let table = firered_data::trig::sine_table();
    let bob = |sign: i32| i32::from(table[if sign > 0 { n } else { (256 - n) & 255 }]) * 2 / 256;
    if view.scroll_arrows && view.items_above != 0 {
        draw_obj(
            fb,
            ARROW_TILES,
            ARROW_PAL,
            16,
            128,
            (160, 8 + bob(1)),
            (256, 0, 0, 256),
            view.fade_obj,
        );
    }
    if view.scroll_arrows && usize::from(view.items_above) != fully_down {
        // The DOWN animation flips the UP frame vertically.
        let cy = match view.screen {
            BagScreen::Main => 104,
            BagScreen::TmCase => 88,
            BagScreen::BerryPouch => 120,
        } + bob(-1);
        for y in 0..16 {
            for x in 0..16 {
                let index = tile_pixel(ARROW_TILES, 128, 2, x, 15 - y);
                if index != 0 {
                    put(
                        fb,
                        152 + x as i32,
                        cy - 8 + y as i32,
                        rgb(word(ARROW_PAL, index as usize), view.fade_obj),
                    );
                }
            }
        }
    }
    if view.screen == BagScreen::Main && view.switch_arrows {
        for (visible, flip, cx, sign) in [
            (view.pocket != 0, false, 8, 1),
            (view.pocket != 2, true, 72, -1),
        ] {
            if visible {
                for y in 0..16 {
                    for x in 0..16 {
                        let index = tile_pixel(ARROW_TILES, 0, 2, if flip { 15 - x } else { x }, y);
                        if index != 0 {
                            put(
                                fb,
                                cx - 8 + x as i32 + bob(sign),
                                64 + y as i32,
                                rgb(word(ARROW_PAL, index as usize), view.fade_obj),
                            );
                        }
                    }
                }
            }
        }
    }
}

fn tm_text_palette() -> [u8; 32] {
    let mut p = [0u8; 32];
    p.copy_from_slice(STD_PAL);
    p[6..8].copy_from_slice(&0x2108u16.to_le_bytes());
    p[8..10].copy_from_slice(&0x1a1eu16.to_le_bytes());
    p
}
fn row_label(screen: BagScreen, item: u16) -> Vec<u8> {
    let mut buf = [0u8; 64];
    row_label_into(screen, item, &mut buf).to_vec()
}
fn row_label_into(screen: BagScreen, item: u16, out: &mut [u8; 64]) -> &[u8] {
    let mut len = 0usize;
    if screen == BagScreen::TmCase {
        append_buf(out, &mut len, common("gText_FontSmall"));
        if item >= 339 {
            out[len..len + 3].copy_from_slice(&[252, 0x13, 18]);
            len += 3;
        }
        append_buf(out, &mut len, common("gText_NumberClear01"));
        number_buf(
            out,
            &mut len,
            if item >= 339 {
                item - 339 + 1
            } else {
                item - 289 + 1
            },
            if item >= 339 { 1 } else { 2 },
            true,
        );
        out[len] = 0;
        len += 1;
        append_buf(out, &mut len, common("gText_FontNormal"));
        let info = tm_info(item).expect("original TM pocket item");
        append_buf(out, &mut len, &TEXT[info.0..info.0 + info.1]);
    } else if screen == BagScreen::BerryPouch {
        append_buf(out, &mut len, common("gText_FontSmall"));
        append_buf(out, &mut len, common("gText_NumberClear01"));
        number_buf(out, &mut len, item - 133 + 1, 2, true);
        out[len] = 0;
        len += 1;
        append_buf(out, &mut len, common("gText_FontNormal"));
        append_buf(out, &mut len, name(item));
    } else {
        append_buf(out, &mut len, name(item));
    }
    out[len] = 255;
    len += 1;
    &out[..len]
}
fn draw_menu_info(fb: &mut FrameBuffer, spec: (usize, usize, usize), x: i32, y: i32, fade: u8) {
    let (w, h, offset) = spec;
    for py in 0..h {
        for px in 0..w {
            let index = tile_pixel(INFO_TILES, offset * 32, 16, px, py);
            if index != 0 {
                put(
                    fb,
                    x + px as i32,
                    y + py as i32,
                    rgb(word(INFO_PAL, index as usize), fade),
                );
            }
        }
    }
}

/// PCBOX-specific source screens only; this does not change field bag/teach UI.
pub(crate) fn draw(
    fb: &mut FrameBuffer,
    view: &BagView<'_>,
    sprites: &BagSprites,
    _items: &firered_data::ItemDb,
) {
    draw_registered(fb,view,sprites,0);
}
pub(crate) fn draw_registered(fb:&mut FrameBuffer,view:&BagView<'_>,sprites:&BagSprites,registered:u16){
    match view.screen {
        BagScreen::Main => draw_bg(fb, view, BAG_TILES, BAG_MAP, false),
        BagScreen::TmCase => draw_bg(fb, view, TM_TILES, TM_BACK_MAP, false),
        BagScreen::BerryPouch => draw_bg(fb, view, POUCH_TILES, POUCH_MAP, false),
    }
    match view.screen {
        BagScreen::Main => {
            let raw = if view.female { BAG_FEMALE } else { BAG_MALE };
            draw_obj(
                fb,
                raw,
                BAG_OBJ_PAL,
                64,
                sprites.bag_frame as usize * 2048,
                (40, 68 + i32::from(sprites.bag_y2)),
                sprites.wobble.matrix(),
                view.fade_obj,
            );
        }
        BagScreen::BerryPouch => draw_pouch_sprite(fb,sprites.wobble.matrix(),view.fade_obj),
        BagScreen::TmCase => {
            let type_ = tm_info(sprites.disc_item).map_or(0, |t| t.2);
            const OFFSETS: [usize; 18] =
                [0, 9, 8, 12, 6, 5, 11, 10, 14, 0, 1, 2, 3, 4, 13, 7, 16, 15];
            let offset = OFFSETS[type_ as usize];
            let palette = if offset == 16 {
                DISC_PAL2
            } else {
                &DISC_PAL1[offset * 32..offset * 32 + 32]
            };
            draw_obj(
                fb,
                DISC_TILES,
                palette,
                32,
                if sprites.disc_item >= 339 { 512 } else { 0 },
                (
                    i32::from(sprites.disc_x),
                    i32::from(sprites.disc_y + sprites.disc_y2),
                ),
                (256, 0, 0, 256),
                view.fade_obj,
            );
        }
    }
    if view.screen == BagScreen::TmCase {
        draw_bg(fb, view, TM_TILES, TM_CASE_MAP, true);
    }
    if sprites.item_visible && view.screen != BagScreen::TmCase {
        draw_item(
            fb,
            sprites.item,
            if view.screen == BagScreen::Main {
                140
            } else {
                147
            },
            view.fade_obj,
        );
    }
    if view.pocket_switch_revealed_rows.is_none() {
        draw_windows_with_fades(fb,view,None,registered);
    }
    draw_arrows(fb, view, sprites);
    if view.screen == BagScreen::Main {
        let top = (view.win0_v >> 8) as i32;
        let end = (view.win0_v & 255) as i32;
        for y in 0..160 {
            if if top <= end {
                y >= top && y < end
            } else {
                y >= top || y < end
            } {
                for x in 0..240 {
                    put(fb, x, y, Rgba::rgb(0, 0, 0));
                }
            }
        }
    }
}

fn draw_windows(fb: &mut FrameBuffer, view: &BagView<'_>) {
    draw_windows_with_fades(fb,view,None,0);
}
fn draw_windows_with_fades(fb: &mut FrameBuffer, view: &BagView<'_>,fades:Option<&[u8;32]>,registered_item:u16) {
    let text_fade=fades.map_or(view.fade_bg,|p|p[15]);
    let desc_fade=fades.map_or(view.fade_bg,|p|p[if view.screen==BagScreen::TmCase{10}else{15}]);
    let info_fade=fades.map_or(view.fade_bg,|p|p[12]);
    let tm_palette = tm_text_palette();
    let palette = if view.screen == BagScreen::Main {
        BAG_TEXT_PAL
    } else if view.screen == BagScreen::TmCase {
        &tm_palette[..]
    } else {
        STD_PAL
    };
    let (title, bounds) = match view.screen {
        BagScreen::Main => (
            common(match view.pocket {
                0 => "gText_Items2",
                1 => "gText_KeyItems2",
                _ => "gText_PokeBalls2",
            }),
            (8, 8, 72, 16),
        ),
        BagScreen::TmCase => (common("gText_TMCase"), (0, 8, 80, 16)),
        BagScreen::BerryPouch => (common("gText_BerryPouch"), (8, 8, 72, 16)),
    };
    print(
        fb,
        bounds,
        1,
        title,
        ((72 - width(1, title)) / 2, 1),
        0,
        0,
        [0, 1, 2],
        palette,
        text_fade,
        None,
    );
    let list = if view.screen == BagScreen::TmCase {
        (80, 8, 152, 80)
    } else {
        (
            88,
            8,
            144,
            if view.screen == BagScreen::Main {
                96
            } else {
                112
            },
        )
    };
    for row in 0..usize::from(view.max_showed) {
        let index = usize::from(view.items_above) + row;
        let y = 2 + row as i32 * 16;
        let (item, quantity) = view
            .rows
            .get(index)
            .map(|r| (r.item_id, r.quantity))
            .unwrap_or((0, 0));
        let mut label_buf = [0u8; 64];
        let label: &[u8] = if item == 0 {
            common(if view.screen == BagScreen::Main {
                "gFameCheckerText_Cancel"
            } else {
                "gText_Close"
            })
        } else {
            row_label_into(view.screen, item, &mut label_buf)
        };
        let colors = if view.screen == BagScreen::Main && matches!(item, 364 | 365) {
            [0, 8, 9]
        } else {
            [0, 2, 3]
        };
        print(
            fb,
            list,
            2,
            label,
            (
                if view.screen == BagScreen::TmCase {
                    8
                } else {
                    9
                },
                y,
            ),
            0,
            0,
            colors,
            palette,
            text_fade,
            None,
        );
        if item != 0 {
            if view.screen == BagScreen::TmCase && item >= 339 {
                for py in 0..12 {
                    for px in 0..16 {
                        let n = tile_pixel(HM_TILES, 0, 2, px, py);
                        if n != 0 {
                            put(
                                fb,
                                list.0 + 8 + px as i32,
                                list.1 + y + py as i32,
                                rgb(word(palette, n as usize), text_fade),
                            );
                        }
                    }
                }
            } else if !(view.screen == BagScreen::Main && view.pocket == 1) {
                let mut n_buf = [0u8; 8];
                let mut n_len = 1usize;
                n_buf[0] = 0xb9; // CHAR_MULT_SIGN, gText_TimesStrVar1
                number_buf(&mut n_buf, &mut n_len, quantity, 3, false);
                n_buf[n_len] = 255;
                n_len += 1;
                print(
                    fb,
                    list,
                    0,
                    &n_buf[..n_len],
                    (
                        if view.screen == BagScreen::TmCase {
                            126
                        } else {
                            110
                        },
                        y,
                    ),
                    0,
                    0,
                    [0, 2, 3],
                    palette,
                    text_fade,
                    None,
                );
            }
            if view.screen==BagScreen::Main&&registered_item!=0&&registered_item==item {
                for py in 0..16 {for px in 0..24 {
                    let n=tile_pixel(REGISTERED_BUTTON,0,3,px,py);
                    if n!=0 {put(fb,list.0+112+px as i32,list.1+y+py as i32,
                        font_rgb(word(BAG_TEXT_PAL,n as usize),text_fade));}
                }}
            }
        }
        if row == usize::from(view.cursor) {
            let c = if view.selected_cursor {
                if view.screen == BagScreen::TmCase {
                    [0, 3, 6]
                } else {
                    [0, 3, 2]
                }
            } else {
                [0, 2, 3]
            };
            print(
                fb,
                list,
                2,
                common("gText_SelectorArrow2"),
                (
                    if view.screen == BagScreen::TmCase {
                        0
                    } else {
                        1
                    },
                    y,
                ),
                0,
                0,
                c,
                palette,
                text_fade,
                None,
            );
        }
    }
    let (desc, dbounds, pos, space) = match view.screen {
        BagScreen::Main => (
            if view.selected_item >= 375 || view.selected_item == 0 {
                common("gText_CloseBag")
            } else {
                crate::storage_item_icons::item_description(view.selected_item)
            },
            (40, 112, 200, 48),
            (0, 3),
            2,
        ),
        BagScreen::TmCase => (
            if view.selected_item >= 375 || view.selected_item == 0 {
                common("gText_TMCaseWillBePutAway")
            } else {
                crate::storage_item_icons::item_description(view.selected_item)
            },
            (96, 96, 144, 64),
            (2, 3),
            1,
        ),
        BagScreen::BerryPouch => (
            if view.selected_item >= 375 || view.selected_item == 0 {
                common("gText_TheBerryPouchWillBePutAway")
            } else {
                crate::storage_item_icons::item_description(view.selected_item)
            },
            (40, 128, 200, 32),
            (0, 2),
            2,
        ),
    };
    // TM's description palette10 has no palette15 overrides.
    print(
        fb,
        dbounds,
        2,
        desc,
        pos,
        space,
        0,
        [0, 1, 2],
        if view.screen == BagScreen::TmCase {
            STD_PAL
        } else {
            palette
        },
        desc_fade,
        None,
    );
    if view.screen == BagScreen::TmCase {
        for (i, spec) in data::INFO_LABELS.iter().enumerate() {
            draw_menu_info(fb, *spec, 8, 104 + i as i32 * 12, info_fade);
        }
        let info = tm_info(view.selected_item);
        if let Some(info) = info {
            draw_menu_info(fb, data::TYPE_ICONS[info.2 as usize], 56, 104, info_fade);
        }
        for i in 0..4 {
            if i == 0 && info.is_some() {
                continue;
            }
            let mut value = Vec::new();
            if let Some(info) = info {
                let v = match i {
                    1 => info.3,
                    2 => info.4,
                    _ => info.5,
                };
                if (i == 1 && v < 2) || (i == 2 && v == 0) {
                    append(&mut value, common("gText_ThreeHyphens"));
                } else {
                    number(&mut value, u16::from(v), 3, false);
                }
            } else {
                append(&mut value, common("gText_ThreeHyphens"));
            }
            value.push(255);
            print(
                fb,
                (56, 104, 40, 48),
                3,
                &value,
                (7, i * 12),
                0,
                0,
                [0, 14, 10],
                INFO_PAL,
                info_fade,
                None,
            );
        }
    }
    if let Some(message) = &view.message {
        draw_message(fb, view, message);
    }
}

fn draw_message(fb: &mut FrameBuffer, view: &BagView<'_>, message: &BagMessage) {
    let mut text = Vec::new();
    match message {
        BagMessage::MailCantWrite => append(&mut text, common("gText_CantWriteMailHere")),
        BagMessage::ItemCantBeHeld { item_id } => {
            let raw = common("gText_ItemCantBeHeld");
            let mut at = 0;
            while at < raw.len() {
                if raw[at] == 253 {
                    assert_eq!(raw[at + 1], 2);
                    append(&mut text, name(*item_id));
                    at += 2;
                } else {
                    if raw[at] != 255 {
                        text.push(raw[at]);
                    }
                    at += 1;
                }
            }
        }
    }
    text.push(255);
    draw_message_frame(fb, view.fade_bg);
    let (left, top, width) = (16, 120, 208);
    print(
        fb,
        (left, top, width, 32),
        2,
        &text,
        (0, 1),
        1,
        1,
        [1, 2, 3],
        MESSAGE_PAL,
        view.fade_bg,
        view.message_chars,
    );
}
/// Native B_WIN_MESSAGE border shared by SELL and other bag messages.
pub(crate) fn draw_message_frame(fb: &mut FrameBuffer, fade: u8) {
    let (left, top, width) = (16, 120, 208);
    for y in 0..32 {
        for x in 0..width {
            put(
                fb,
                left + x,
                top + y,
                rgb(word(MESSAGE_PAL, 1), fade),
            );
        }
    }
    // Original20-tile dialogue border, width26 andheight4 at(2,15).
    for col in -2..28 {
        let tile = match col {
            -2 => 0,
            -1 => 1,
            26 => 3,
            27 => 4,
            _ => 2,
        };
        draw_border_tile(fb, tile, left + col * 8, top - 8, false, fade);
        draw_border_tile(fb, tile, left + col * 8, top + 32, true, fade);
    }
    for (row, tiles, flip) in [
        (0, [5, 6, 8, 9], false),
        (1, [10, 11, 12, 13], false),
        (2, [10, 11, 12, 13], true),
        (3, [5, 6, 8, 9], true),
    ] {
        for (col, tile) in [-2, -1, 26, 27].into_iter().zip(tiles) {
            draw_border_tile(fb, tile, left + col * 8, top + row * 8, flip, fade);
        }
    }
}
fn draw_border_tile(fb: &mut FrameBuffer, tile: usize, x: i32, y: i32, flip: bool, fade: u8) {
    for py in 0..8 {
        for px in 0..8 {
            let n = tile_pixel(
                MESSAGE_TILES,
                tile * 32,
                1,
                px,
                if flip { 7 - py } else { py },
            );
            if n != 0 {
                put(
                    fb,
                    x + px as i32,
                    y + py as i32,
                    rgb(word(MESSAGE_PAL, n as usize), fade),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/storage_item_bag_render_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/storage_item_bag_render_original_bag_sprite_tests.rs"]
mod original_bag_sprite_tests;
