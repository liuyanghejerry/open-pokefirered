//! Original BG0 window/BG1 diploma resources, queued DMA and published PLTT.
use crate::native_palette::Palette;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use std::collections::VecDeque;

macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("../../../../../assets/diploma_native/", $name))
    };
}

pub(super) struct Video {
    pub pal: Palette,
    pub vblank_enabled: bool,
    pub scroll: u16,
    pub graphics_pending: bool,
    pub hold_dma: bool,
    display: bool,
    previous: Vec<u8>,
    vram: Box<[u8; 65536]>,
    map: Vec<u8>,
    text_map: Vec<u8>,
    dma: VecDeque<(usize, Vec<u8>)>,
}

impl Video {
    pub fn new(previous: Vec<u8>) -> Self {
        let mut pal = Palette::new();
        // InitWindows does not reload bank15. This is the standard field
        // text bank inherited from InitOverworldBgs/the designer's message.
        pal.load(240, asset!("field-text.gbapal"));
        Self {
            pal,
            vblank_enabled: true,
            scroll: 0,
            graphics_pending: false,
            hold_dma: false,
            display: false,
            previous,
            vram: Box::new([0; 65536]),
            map: vec![0; 4096],
            text_map: vec![0; 2048],
            dma: VecDeque::new(),
        }
    }
    pub fn init_screen(&mut self) {
        self.previous.clear();
        self.vram.fill(0);
        self.pal.hardware.fill(0);
        self.dma.clear();
        self.graphics_pending = false;
        self.map.fill(0);
        self.text_map.fill(0);
        self.scroll = 0;
        self.display = true;
    }
    pub fn queue_graphics(&mut self) {
        self.dma
            .push_back((0x4000, asset!("diploma.4bpp").to_vec()));
        self.graphics_pending = true;
    }
    pub fn load_palette(&mut self) {
        self.pal.load(0, asset!("diploma.gbapal"));
    }
    pub fn load_map(&mut self) {
        self.map.copy_from_slice(asset!("diploma.bin"));
    }
    pub fn copy_maps(&mut self) {
        self.dma.push_back((0xf800, self.text_map.clone()));
        self.dma.push_back((0xe800, self.map.clone()));
    }
    pub fn print_text(&mut self, name: &str, national: bool) -> Result<(), String> {
        let mut window = vec![0u8; 232 * 128];
        let player = firered_data::quest_log::text::encode_name(name);
        let region: &[u8] = if national {
            asset!("National.bin")
        } else {
            asset!("Kanto.bin")
        };
        let expand = |template: &[u8]| {
            let mut result = Vec::new();
            let mut at = 0;
            while at < template.len() {
                let c = template[at];
                at += 1;
                if c == 0xf7 {
                    let replacement = if template[at] == 0 {
                        player.as_slice()
                    } else {
                        region
                    };
                    result.extend(replacement.iter().copied().take_while(|b| *b != 255));
                    at += 1;
                } else {
                    result.push(c);
                }
            }
            result
        };
        for (raw, y, center) in [
            (expand(asset!("Player.bin")), 4, true),
            (expand(asset!("ThisDocument.bin")), 30, true),
            (asset!("GameFreak.bin").to_vec(), 105, false),
        ] {
            let width = crate::mailbox_render::normal_string_width(&raw);
            let x = if center { 120 - width / 2 } else { 120 };
            // AddTextPrinterParameterized3 explicitly uses lineSpacing0:
            // normal glyphs advance 14px here, unlike the usual 16px menu.
            for (row, line) in raw.split(|b| *b == 254).enumerate() {
                let mut line = line.to_vec();
                if line.last() != Some(&255) {
                    line.push(255);
                }
                crate::native_menu_text::walk_text(&line, 2, [0, 2, 3], |dx, dy, color| {
                    let (x, y) = (x + dx, y + row as i32 * 14 + dy);
                    if (0..232).contains(&x) && (0..128).contains(&y) {
                        window[y as usize * 232 + x as usize] = color;
                    }
                })?;
            }
        }
        // The first two TEXT_SKIP_DRAW printers only paint CPU tiles; the
        // speed0 GAME FREAK printer queues the complete window once.
        let mut tiles = vec![0u8; 29 * 16 * 32];
        for y in 0..128 {
            for x in 0..232 {
                let i = ((y / 8) * 29 + x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
                tiles[i] |= window[y * 232 + x] << ((x & 1) * 4);
            }
        }
        self.dma.push_back((32, tiles)); // BG0 baseTile1 + window baseBlock0
        for y in 0..16 {
            for x in 0..29 {
                let entry = 0xf000u16 + (1 + y * 29 + x) as u16;
                let at = ((y + 2) * 32 + x) * 2;
                self.text_map[at..at + 2].copy_from_slice(&entry.to_le_bytes());
            }
        }
        Ok(())
    }
    pub fn vblank(&mut self) {
        // The main-loop DMA queue continues with a NULL VBlank callback.
        if !self.hold_dma {
            while let Some((offset, bytes)) = self.dma.pop_front() {
                self.vram[offset..offset + bytes.len()].copy_from_slice(&bytes);
                if offset == 0x4000 {
                    self.graphics_pending = false;
                }
            }
        }
        if self.vblank_enabled {
            self.pal.transfer();
        }
    }
    fn background(&self, bg: usize, x: usize, y: usize) -> Option<usize> {
        let x = if bg == 1 {
            (x + usize::from(self.scroll)) & 511
        } else {
            x
        };
        let map = if bg == 1 {
            0xe800 + (x / 256) * 2048
        } else {
            0xf800
        };
        let at = map + ((y / 8) * 32 + (x % 256) / 8) * 2;
        let entry = u16::from_le_bytes([self.vram[at], self.vram[at + 1]]);
        let xx = if entry & 0x400 != 0 { 7 - x % 8 } else { x % 8 };
        let yy = if entry & 0x800 != 0 { 7 - y % 8 } else { y % 8 };
        let base = if bg == 1 { 0x4000 } else { 0 };
        let pixel = (self.vram[base + usize::from(entry & 1023) * 32 + yy * 4 + xx / 2]
            >> ((xx & 1) * 4))
            & 15;
        (pixel != 0).then_some(usize::from(entry >> 12) * 16 + usize::from(pixel))
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        if !self.display {
            fb.data.copy_from_slice(&self.previous);
            return;
        }
        for y in 0..160 {
            for x in 0..240 {
                let index = self
                    .background(0, x, y)
                    .or_else(|| self.background(1, x, y))
                    .unwrap_or(0);
                let color = self.pal.hardware[index];
                let channel = |shift: u32| {
                    let n = ((color >> shift) & 31u16) as u8;
                    (n << 3) | (n >> 2)
                };
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::rgb(channel(0), channel(5), channel(10)),
                );
            }
        }
    }
}
