//! Original storage graphics task leaves and same-callback OBJ animation.
//!
//! This state owns graphics only. Box sprites retain a physical (box,slot)
//! reference; all operational Mon ownership remains with StorageRuntime.
use dotzuki_renderer::{FrameBuffer, Rgba};
use firered_data::{save::PcBox, Mon};

const ROOT: &str = "original FireRed pokemon_storage_system_graphics.c";
const BASE_BG1: &[u8] =
    include_bytes!("../../../../assets/recreation-storage-scroll/render-oracle/art/base-bg1.rgba");
const BG3_PATTERN: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-scroll/render-oracle/art/bg3-pattern.rgba"
);
const GLYPHS: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-scroll/render-oracle/art/copy1-glyphs.bin"
);
const WIDTHS: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-scroll/render-oracle/art/copy1-widths.bin"
);
const ARROWS: &[u8] = include_bytes!("../../../../assets/recreation-storage-scroll/render-oracle/original-gbagfx/box_scroll_arrow.4bpp");
const MISC2: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-scroll/render-oracle/original-gbagfx/misc2.gbapal"
);

struct WallpaperArt {
    tiles: &'static [u8],
    map: &'static [u8],
    palette: &'static [u8],
}
macro_rules! wallpaper {
    ($name:literal) => {
        WallpaperArt {
            tiles: include_bytes!(concat!(
                "../../../../assets/recreation-storage-scroll/render-oracle/original-gbagfx/",
                $name,
                "/tiles.4bpp"
            )),
            map: include_bytes!(concat!(
                "../../../../assets/recreation-storage-scroll/render-oracle/original-gbagfx/",
                $name,
                "/tilemap.bin"
            )),
            palette: include_bytes!(concat!(
                "../../../../assets/recreation-storage-scroll/render-oracle/original-gbagfx/",
                $name,
                "/tiles.gbapal"
            )),
        }
    };
}
static WALLPAPERS: [WallpaperArt; 16] = [
    wallpaper!("forest"),
    wallpaper!("city"),
    wallpaper!("desert"),
    wallpaper!("savanna"),
    wallpaper!("crag"),
    wallpaper!("volcano"),
    wallpaper!("snow"),
    wallpaper!("cave"),
    wallpaper!("beach"),
    wallpaper!("seafloor"),
    wallpaper!("river"),
    wallpaper!("sky"),
    wallpaper!("stars"),
    wallpaper!("pokecenter"),
    wallpaper!("tiles"),
    wallpaper!("simple"),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StoragePaletteView {
    pub mask: u32,
    pub target_rgb555: u16,
    pub bg_coeff: u8,
    pub obj_coeff: u8,
}

pub(crate) struct ScrollSpriteView<'a> {
    pub pixels: &'a [u8],
    pub w: usize,
    pub h: usize,
    pub left: i32,
    pub top: i32,
    pub yflip: bool,
    pub priority: u8,
    pub subpriority: u8,
}

pub(crate) struct BoxIconView<'a> {
    pub boxid: u8,
    pub slot: u8,
    pub mon: &'a Mon,
    pub center: (i32, i32),
    pub priority: u8,
    pub subpriority: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IconCallback {
    Still,
    Out,
    In,
}
#[derive(Clone, Copy, Debug)]
struct Icon {
    boxid: u8,
    slot: u8,
    x: i16,
    y: i16,
    callback: IconCallback,
    distance: u16,
    speed: i16,
    dest_x: i16,
    delay: i16,
}
#[derive(Clone, Copy, Debug)]
enum TitleCallback {
    Still,
    Out,
    In,
}
#[derive(Clone, Copy, Debug)]
struct Title {
    x: i16,
    bank: u8,
    part: u8,
    callback: TitleCallback,
    speed: i16,
    dest_x: i16,
    delay: i16,
    alive: bool,
}
#[derive(Clone, Copy, Debug)]
struct Arrow {
    x: i16,
    x2: i16,
    state: i16,
    timer: i16,
    speed: i16,
    teleport: i16,
    steps: i16,
    invisible: bool,
}

pub(crate) struct StorageScrollGraphics {
    bg2_x: u16,
    wallpaper_offset: u8,
    loaded_wallpaper: [Option<u8>; 2],
    map: Vec<u16>,
    tiles: Vec<u8>,
    palettes: Vec<u16>,
    palette_view: StoragePaletteView,
    move_items: bool,
    title_palette_bank: u8,
    title_colors: [u16; 16],
    title_bank: u8,
    title_indices: Vec<Vec<u8>>,
    title_rgba: Vec<Vec<Vec<u8>>>,
    titles: Vec<Title>,
    arrows: [Arrow; 2],
    arrow_rgba: Vec<Vec<u8>>,
    icons: Vec<Option<Icon>>,
    incoming_slots: Vec<bool>,
    incoming_box: u8,
    icon_state: u8,
    icon_direction: i8,
    icon_distance: u16,
    icon_speed: i16,
    icon_incoming: u8,
    icon_column: u8,
    icon_pos: i16,
    scroll_speed: i16,
    scroll_display: bool,
    current_box: u8,
}

fn word(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}
fn tile_pixel(tiles: &[u8], tile: usize, x: usize, y: usize) -> u8 {
    let byte = tiles[tile * 32 + y * 4 + x / 2];
    (byte >> ((x & 1) * 4)) & 15
}
fn map_index(x: usize, y: usize) -> usize {
    (x / 32) * 1024 + y * 32 + x % 32
}
fn rgb5(mut value: u16, bank: u8, view: StoragePaletteView, is_obj: bool) -> [u8; 3] {
    let bit = if is_obj {
        16 + u32::from(bank)
    } else {
        u32::from(bank)
    };
    if view.mask & (1u32 << bit) != 0 {
        let coeff = i32::from(if is_obj {
            view.obj_coeff
        } else {
            view.bg_coeff
        });
        let mut out = 0u16;
        for shift in [0, 5, 10] {
            let original = i32::from((value >> shift) & 31);
            let target = i32::from((view.target_rgb555 >> shift) & 31);
            let channel = original + (((target - original) * coeff) >> 4);
            out |= (channel as u16) << shift;
        }
        value = out;
    }
    [
        ((value & 31) * 255 / 31) as u8,
        (((value >> 5) & 31) * 255 / 31) as u8,
        (((value >> 10) & 31) * 255 / 31) as u8,
    ]
}

impl StorageScrollGraphics {
    pub(crate) fn new(boxid: u8, boxes: &[PcBox]) -> Self {
        let blank_arrow = Arrow {
            x: 92,
            x2: 0,
            state: 0,
            timer: 0,
            speed: -1,
            teleport: 0,
            steps: 0,
            invisible: false,
        };
        let mut result = Self {
            bg2_x: 0,
            wallpaper_offset: 0,
            loaded_wallpaper: [None, None],
            map: vec![0; 2048],
            tiles: vec![0; 16384],
            palettes: vec![0; 128],
            palette_view: StoragePaletteView::default(),
            move_items: false,
            // Original allocation order: Misc2=0, all six icon tags=1..6,
            // Misc1=7, display=8, marking combo=9, shared box-title tag=10.
            title_palette_bank: 10,
            title_colors: [0; 16],
            title_bank: 0,
            title_indices: vec![vec![0; 1024]; 2],
            title_rgba: vec![vec![vec![0; 32 * 16 * 4]; 2]; 2],
            titles: Vec::with_capacity(4),
            arrows: [
                blank_arrow,
                Arrow {
                    x: 228,
                    speed: 1,
                    ..blank_arrow
                },
            ],
            arrow_rgba: vec![vec![0; 8 * 16 * 4]; 2],
            icons: vec![None; 30],
            incoming_slots: vec![false; 30],
            incoming_box: 0,
            icon_state: 0,
            icon_direction: 0,
            icon_distance: 0,
            icon_speed: 0,
            icon_incoming: 0,
            icon_column: 0,
            icon_pos: 0,
            scroll_speed: 0,
            scroll_display: false,
            current_box: boxid,
        };
        result.title_colors[14] = 7 | (7 << 5) | (7 << 10);
        result.title_colors[15] = 0x7fff;
        result.load_wallpaper(boxid, 0, boxes);
        let x = result.write_title(0, &boxes[usize::from(boxid)].name);
        for part in 0..2 {
            result.titles.push(Title {
                x: x + part * 32,
                bank: 0,
                part: part as u8,
                callback: TitleCallback::Still,
                speed: 0,
                dest_x: 0,
                delay: 0,
                alive: true,
            });
        }
        result.refresh_obj_art();
        result
    }
    pub(crate) fn bg2_x(&self) -> u16 {
        self.bg2_x
    }
    pub(crate) fn set_bg2_x(&mut self, x: u16) {
        self.bg2_x = x;
    }
    pub(crate) fn wallpaper_pal_bits(&self) -> u32 {
        0x3f0 | (1u32 << (16 + u32::from(self.title_palette_bank)))
    }
    pub(crate) fn set_title_palette_bank(&mut self, bank: u8) {
        assert!(bank < 16);
        self.title_palette_bank = bank;
        self.refresh_obj_art();
    }
    pub(crate) fn set_move_items(&mut self, enabled: bool) { self.move_items = enabled; }
    pub(crate) fn set_palette_view(&mut self, view: StoragePaletteView) {
        if self.palette_view != view {
            self.palette_view = view;
            self.refresh_obj_art();
        }
    }

    /// Source LoadWallpaperGfx/DrawWallpaper and actual physical screenblocks.
    pub(crate) fn load_wallpaper(&mut self, boxid: u8, direction: i8, boxes: &[PcBox]) {
        assert!((-1..=1).contains(&direction));
        if direction != 0 {
            self.wallpaper_offset ^= 1;
            let right = (usize::from(self.bg2_x) / 8 + 30) & 63;
            for i in 0..44 {
                self.map[map_index((right + i) & 63, 19)] = 0;
            }
        }
        let id = boxes[usize::from(boxid)].wallpaper;
        let art = &WALLPAPERS[usize::from(id)];
        let bank = usize::from(self.wallpaper_offset);
        self.loaded_wallpaper[bank] = Some(id);
        // Loading fewer tiles does not erase the rest of this VRAM bank.
        self.tiles[bank * 8192..bank * 8192 + art.tiles.len()].copy_from_slice(art.tiles);
        for i in 0..32 {
            self.palettes[64 + bank * 32 + i] = word(art.palette, i);
        }
        let start = ((i32::from(self.bg2_x) / 8 + 10) + i32::from(direction) * 24) & 63;
        for y in 0..18 {
            for x in 0..20 {
                let src = word(art.map, y * 20 + x);
                self.map[map_index(((start + x as i32) & 63) as usize, y + 2)] = src
                    + (u16::from(self.wallpaper_offset) << 8)
                    + ((3 + u16::from(self.wallpaper_offset) * 2) << 12);
            }
        }
        if direction != 0 {
            let sep = if direction > 0 { start + 20 } else { start - 4 };
            for y in 2..20 {
                for x in 0..4 {
                    self.map[map_index(((sep + x) & 63) as usize, y)] = 0;
                }
            }
        }
    }

    pub(crate) fn start_scroll(&mut self, boxid: u8, direction: i8, boxes: &[PcBox]) {
        assert!(direction == 1 || direction == -1);
        self.scroll_display = true;
        self.scroll_speed = i16::from(direction) * 6;
        self.icon_state = 0;
        self.incoming_box = boxid;
        self.icon_direction = direction;
        self.icon_distance = 32;
        self.icon_speed = -self.scroll_speed;
        self.icon_incoming = 0;
        self.icon_column = if direction > 0 { 0 } else { 5 };
        self.icon_pos = 24 * i16::from(self.icon_column) + 100;
        for slot in 0..30 {
            self.incoming_slots[slot] = boxes[usize::from(boxid)].get_slot(slot).is_some();
            self.icons[slot] = boxes[usize::from(self.current_box)]
                .get_slot(slot)
                .map(|_| Icon {
                    boxid: self.current_box,
                    slot: slot as u8,
                    x: 100 + (slot % 6) as i16 * 24,
                    y: 44 + (slot / 6) as i16 * 24,
                    callback: IconCallback::Out,
                    distance: 0,
                    speed: self.icon_speed,
                    dest_x: 0,
                    delay: 1,
                });
        }
        self.title_bank ^= 1;
        let x = self.write_title(self.title_bank, &boxes[usize::from(boxid)].name);
        for title in &mut self.titles {
            if title.alive {
                title.callback = TitleCallback::Out;
                title.speed = -self.scroll_speed;
                title.delay = 1;
            }
        }
        for part in 0..2 {
            self.titles.push(Title {
                x: x + part * 32 + i16::from(direction) * 192,
                bank: self.title_bank,
                part: part as u8,
                callback: TitleCallback::In,
                speed: -self.scroll_speed,
                dest_x: x + part * 32,
                delay: 0,
                alive: true,
            });
        }
        for (i, arrow) in self.arrows.iter_mut().enumerate() {
            arrow.x2 = 0;
            arrow.state = 2;
            arrow.timer = if (direction < 0 && i == 0) || (direction > 0 && i == 1) {
                29
            } else {
                5
            };
            arrow.teleport = if direction < 0 { 72 } else { 248 };
        }
        self.cycle_title_color(boxid, boxes);
    }

    /// Called by ScrollToBox state2 BEFORE BG2 movement/task result.
    pub(crate) fn update_icons(&mut self) -> bool {
        if self.icon_distance != 0 {
            self.icon_distance -= 1;
        }
        match self.icon_state {
            0 => {
                self.icon_pos += self.icon_speed;
                if self.icon_pos <= 64 || self.icon_pos >= 252 {
                    for row in 0..5 {
                        self.icons[row * 6 + usize::from(self.icon_column)] = None;
                    }
                    self.icon_pos += i16::from(self.icon_direction) * 24;
                    self.icon_state = 1;
                }
            }
            1 => {
                self.icon_pos += self.icon_speed;
                for row in 0..5 {
                    let slot = row * 6 + usize::from(self.icon_column);
                    if self.incoming_slots[slot] {
                        let dest = 100 + i16::from(self.icon_column) * 24;
                        let x = dest - ((self.icon_distance + 1) as i16 * self.icon_speed);
                        self.icons[slot] = Some(Icon {
                            boxid: self.incoming_box,
                            slot: slot as u8,
                            x,
                            y: 44 + row as i16 * 24,
                            callback: IconCallback::In,
                            distance: self.icon_distance,
                            speed: self.icon_speed,
                            dest_x: dest,
                            delay: 0,
                        });
                        self.icon_incoming += 1;
                    }
                }
                if (self.icon_direction > 0 && self.icon_column == 5)
                    || (self.icon_direction < 0 && self.icon_column == 0)
                {
                    self.icon_state = 2;
                } else {
                    self.icon_column =
                        (i16::from(self.icon_column) + i16::from(self.icon_direction)) as u8;
                    self.icon_state = 0;
                }
            }
            2 => {
                if self.icon_incoming == 0 {
                    self.icon_distance += 1;
                    return false;
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn finish_scroll(&mut self) {
        self.titles
            .retain(|title| title.alive && title.bank == self.title_bank);
        for (i, arrow) in self.arrows.iter_mut().enumerate() {
            arrow.x = 92 + i as i16 * 136;
            arrow.x2 = 0;
            arrow.invisible = false;
        }
        self.animate_arrows(true);
    }
    pub(crate) fn end_scroll_display(&mut self) {
        self.current_box = self.incoming_box;
        self.scroll_display = false;
    }
    pub(crate) fn animate_arrows(&mut self, animate: bool) {
        for arrow in &mut self.arrows {
            if animate {
                arrow.state = 1;
                arrow.timer = 0;
                arrow.steps = 0;
            } else {
                arrow.state = 0;
            }
        }
    }
    /// Original AnimateSprites phase; task setters have already executed.
    pub(crate) fn animate(&mut self) {
        for icon in self.icons.iter_mut().flatten() {
            match icon.callback {
                IconCallback::Still => {}
                IconCallback::Out => {
                    if icon.delay != 0 {
                        icon.delay -= 1;
                    } else {
                        icon.x += icon.speed;
                        if icon.x <= 68 || icon.x >= 252 {
                            icon.callback = IconCallback::Still;
                        }
                    }
                }
                IconCallback::In => {
                    if icon.distance != 0 {
                        icon.distance -= 1;
                        icon.x += icon.speed;
                    } else {
                        self.icon_incoming -= 1;
                        icon.x = icon.dest_x;
                        icon.callback = IconCallback::Still;
                    }
                }
            }
        }
        for title in &mut self.titles {
            if title.alive {
                match title.callback {
                    TitleCallback::Still => {}
                    TitleCallback::In => {
                        if title.delay != 0 {
                            title.delay -= 1;
                        } else {
                            title.x += title.speed;
                            if title.x == title.dest_x {
                                title.callback = TitleCallback::Still;
                            }
                        }
                    }
                    TitleCallback::Out => {
                        if title.delay != 0 {
                            title.delay -= 1;
                        } else {
                            title.x += title.speed;
                            if title.x < 64 || title.x > 256 {
                                title.alive = false;
                            }
                        }
                    }
                }
            }
        }
        for arrow in &mut self.arrows {
            match arrow.state {
                0 => arrow.x2 = 0,
                1 => {
                    arrow.timer += 1;
                    if arrow.timer > 3 {
                        arrow.timer = 0;
                        arrow.x2 += arrow.speed;
                        arrow.steps += 1;
                        if arrow.steps > 5 {
                            arrow.steps = 0;
                            arrow.x2 = 0;
                        }
                    }
                }
                2 => arrow.state = 3,
                3 => {
                    arrow.x -= self.scroll_speed;
                    if arrow.x <= 72 || arrow.x >= 248 {
                        arrow.invisible = true;
                    }
                    arrow.timer -= 1;
                    if arrow.timer == 0 {
                        arrow.x = arrow.teleport;
                        arrow.invisible = false;
                        arrow.state = 4;
                    }
                }
                4 => arrow.x -= self.scroll_speed,
                _ => {}
            }
        }
    }

    fn write_title(&mut self, bank: u8, name: &str) -> i16 {
        let out = &mut self.title_indices[usize::from(bank)];
        out.fill(0);
        let mut x = 0usize;
        for c in name.chars().take(8) {
            let code = firered_data::LatinFont::code_char(c).unwrap_or(0) as usize;
            for y in 0..14 {
                for gx in 0..usize::from(WIDTHS[code]) {
                    if x + gx < 64 {
                        let index = GLYPHS[code * 256 + y * 16 + gx];
                        if index != 0 {
                            out[(y + 2) * 64 + x + gx] = index;
                        }
                    }
                }
            }
            x += usize::from(WIDTHS[code]);
        }
        self.refresh_obj_art();
        176 - (x / 2) as i16
    }
    pub(crate) fn cycle_title_color(&mut self, _boxid: u8, _boxes: &[PcBox]) {
        // Original sBoxTitleColors has identical RGB7 shadow/RGB31 text in all16 entries.
        self.title_colors[14] = 7 | (7 << 5) | (7 << 10);
        self.title_colors[15] = 0x7fff;
        self.refresh_obj_art();
    }
    fn refresh_obj_art(&mut self) {
        for bank in 0..2 {
            for part in 0..2 {
                for y in 0..16 {
                    for x in 0..32 {
                        let index = self.title_indices[bank][y * 64 + part * 32 + x];
                        let dst = (y * 32 + x) * 4;
                        if index == 0 {
                            self.title_rgba[bank][part][dst..dst + 4].fill(0);
                        } else {
                            let rgb = rgb5(
                                self.title_colors[usize::from(index)],
                                self.title_palette_bank,
                                self.palette_view,
                                true,
                            );
                            self.title_rgba[bank][part][dst..dst + 4]
                                .copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                        }
                    }
                }
            }
        }
        for part in 0..2 {
            for y in 0..16 {
                for x in 0..8 {
                    let index = tile_pixel(ARROWS, part * 2 + y / 8, x, y & 7);
                    let dst = (y * 8 + x) * 4;
                    if index == 0 {
                        self.arrow_rgba[part][dst..dst + 4].fill(0);
                    } else {
                        // Source MISC2 palette is outside the wallpaper-only fade mask.
                        let rgb = rgb5(
                            word(MISC2, usize::from(index)),
                            0,
                            StoragePaletteView::default(),
                            true,
                        );
                        self.arrow_rgba[part][dst..dst + 4]
                            .copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                    }
                }
            }
        }
    }

    pub(crate) fn sprite_views(&self) -> Vec<ScrollSpriteView<'_>> {
        let mut result = Vec::with_capacity(6);
        for title in &self.titles {
            if title.alive {
                result.push(ScrollSpriteView {
                    pixels: &self.title_rgba[usize::from(title.bank)][usize::from(title.part)],
                    w: 32,
                    h: 16,
                    left: i32::from(title.x) - 16,
                    top: 20,
                    yflip: false,
                    priority: 2,
                    subpriority: 24,
                });
            }
        }
        for (part, arrow) in self.arrows.iter().enumerate() {
            if !arrow.invisible {
                result.push(ScrollSpriteView {
                    pixels: &self.arrow_rgba[part],
                    w: 8,
                    h: 16,
                    left: i32::from(arrow.x + arrow.x2) - 4,
                    top: 20,
                    yflip: false,
                    priority: 2,
                    subpriority: 22,
                });
            }
        }
        result
    }
    pub(crate) fn box_icon_views<'a>(&'a self, boxes: &'a [PcBox]) -> Option<Vec<BoxIconView<'a>>> {
        if !self.scroll_display {
            return None;
        }
        Some(
            self.icons
                .iter()
                .flatten()
                .filter_map(|icon| {
                    boxes
                        .get(usize::from(icon.boxid))?
                        .get_slot(usize::from(icon.slot))
                        .map(|mon| BoxIconView {
                            boxid: icon.boxid,
                            slot: icon.slot,
                            mon,
                            center: (i32::from(icon.x), i32::from(icon.y)),
                            priority: 2,
                            subpriority: 19 - icon.slot % 6,
                        })
                })
                .collect(),
        )
    }
    pub(crate) fn draw_bg3(&self, fb: &mut FrameBuffer, callback: u32) {
        // ScrollBackground changes Q8 X/Y by +128/-128 in every CB2.
        // The complete original 256px map repeats this decoded32px tile.
        let forward = (callback / 2) as i32;
        let backward = if callback % 2 == 0 {
            forward
        } else {
            forward + 1
        };
        if !self.move_items && fb.width >= 240 && fb.height >= 160 {
            let stride = fb.width as usize * 4;
            for y in 0..160i32 {
                let py = ((y - backward) & 31) as usize * 32;
                let row = &mut fb.data[y as usize * stride..y as usize * stride + 240 * 4];
                for (x, dst) in row.chunks_exact_mut(4).enumerate() {
                    let at = (py + ((x as i32 + forward) & 31) as usize) * 4;
                    dst.copy_from_slice(&[BG3_PATTERN[at], BG3_PATTERN[at + 1], BG3_PATTERN[at + 2], 255]);
                }
            }
            return;
        }
        for y in 0..160i32 {
            for x in 0..240i32 {
                let at = ((((y - backward) & 31) * 32 + ((x + forward) & 31)) * 4)
                    as usize;
                let color = if self.move_items {
                    crate::storage_item_icons::move_items_bg3_pixel(x + forward, y - backward)
                } else { Rgba::rgb(BG3_PATTERN[at], BG3_PATTERN[at + 1], BG3_PATTERN[at + 2]) };
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    color,
                );
            }
        }
    }
    pub(crate) fn draw_bg2(&self, fb: &mut FrameBuffer) {
        let pal_lut: [[u8; 4]; 128] = std::array::from_fn(|i| {
            let bank = (i / 16) as u8;
            let rgb = rgb5(self.palettes[i], bank, self.palette_view, false);
            [rgb[0], rgb[1], rgb[2], 255]
        });
        let fast = fb.width >= 240 && fb.height >= 160;
        let stride = fb.width as usize * 4;
        for y in 0..160usize {
            let row_start = y * stride;
            for x in 0..240usize {
                let world_x = (x + usize::from(self.bg2_x)) & 511;
                let entry = self.map[map_index(world_x >> 3, y >> 3)];
                let mut px = world_x & 7;
                let mut py = y & 7;
                if entry & 1024 != 0 {
                    px = 7 - px;
                }
                if entry & 2048 != 0 {
                    py = 7 - py;
                }
                let index = tile_pixel(&self.tiles, usize::from(entry & 1023), px, py);
                if index == 0 {
                    continue;
                }
                let bank = usize::from(entry >> 12);
                let c = pal_lut[(bank * 16 + usize::from(index)) & 127];
                if fast {
                    fb.data[row_start + x * 4..row_start + x * 4 + 4].copy_from_slice(&c);
                } else {
                    fb.set_pixel(x as u32, y as u32, Rgba::rgb(c[0], c[1], c[2]));
                }
            }
        }
    }
    pub(crate) fn draw_base_bg1(&self, fb: &mut FrameBuffer) {
        crate::mon_markings::blit(fb, BASE_BG1, 240, 160, 0, 0);
    }
    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"source":ROOT,"bg2_x":self.bg2_x,"wallpaper_offset":self.wallpaper_offset,
            "loaded_wallpaper":self.loaded_wallpaper,"scroll_display":self.scroll_display,
            "current_box":self.current_box,"incoming_box":self.incoming_box,"title_bank":self.title_bank,
            "wallpaper_pal_bits":self.wallpaper_pal_bits(),"title_palette_bank":self.title_palette_bank,
            "icon_state":self.icon_state,"icon_distance":self.icon_distance,"icon_column":self.icon_column,
            "icon_pos":self.icon_pos,"icon_speed":self.icon_speed,"icon_incoming":self.icon_incoming,
            "icons":self.icons.iter().flatten().map(|i|serde_json::json!({"boxid":i.boxid,"slot":i.slot,
                "x":i.x,"y":i.y,"distance":i.distance,"delay":i.delay,"callback":format!("{:?}",i.callback)})).collect::<Vec<_>>(),
            "titles":self.titles.iter().map(|t|serde_json::json!({"x":t.x,"bank":t.bank,"part":t.part,"alive":t.alive,
                "delay":t.delay,"callback":format!("{:?}",t.callback)})).collect::<Vec<_>>(),
            "arrows":self.arrows.iter().map(|a|serde_json::json!({"x":a.x,"x2":a.x2,"state":a.state,"timer":a.timer,
                "steps":a.steps,"invisible":a.invisible})).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
#[path = "storage_scroll_palette_tests.rs"]
mod palette_tests;
