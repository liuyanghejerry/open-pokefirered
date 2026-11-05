//! Fame Checker CPU windows/maps and committed GBA video channels.
//! Queued window copies retain their allocation and read it at VBlank.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{fame_checker_ui as ui, TextWindow};
use std::sync::{Arc, RwLock};
const CHAR: [usize; 4] = [0, 0xc000, 0xc000, 0xc000];
const MAP: [usize; 4] = [0xf800, 0xe000, 0xd800, 0xf000];
const PRIORITY: [u8; 4] = [2, 0, 2, 3];
struct Window {
    pixels: Arc<RwLock<Vec<u8>>>,
}
impl Window {
    fn new(_id: usize) -> Self {
        Self {
            pixels: Arc::new(RwLock::new(Vec::new())),
        }
    }
}
enum Copy {
    Map(usize),
    Window {
        source: Arc<RwLock<Vec<u8>>>,
        dest: usize,
    },
    Tiles {
        dest: usize,
        bytes: Vec<u8>,
    },
    BackgroundTiles {
        dest: usize,
        bytes: Vec<u8>,
    },
    SaveHelpTiles,
    RestoreHelpTiles,
    HelpPalette,
}
#[derive(Clone)]
pub(super) struct Sprite {
    /// Original OAM ordering, lower index wins equal-priority overlap.
    pub oam: u8,
    pub subpriority: u8,
    pub invisible: bool,
    pub x: i16,
    pub y: i16,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub palette: u8,
    pub priority: u8,
    pub blend: bool,
    /// Original inverse OAM affine matrix, in signed 8.8 fixed point.
    pub affine: Option<[i16; 4]>,
}
pub(super) struct Video {
    pub maps: [Vec<u16>; 4],
    windows: [Window; 4],
    queue: Vec<Copy>,
    vram: Box<[u8; 65536]>,
    pub palette: [u16; 512],
    hardware_palette: [u16; 512],
    pub bg_enabled: [bool; 4],
    display_bg: [bool; 4],
    pub bg1_x: u16,
    display_bg1_x: u16,
    pub sprites: Vec<Sprite>,
    oam: Vec<Sprite>,
    pub vblank_enabled: bool,
    pub hold_dma: bool,
    pub obj_enabled: bool,
    display_obj: bool,
    help_bg0: bool,
    display_help_bg0: bool,
    blend_enabled: bool,
    display_blend: bool,
    help_saved_regs: Option<([bool; 4], bool, bool, bool)>,
    help_saved_tiles: Option<Box<[u8]>>,
    help_pixels: Arc<RwLock<Vec<u8>>>,
    help_commits: u64,
}
impl Video {
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"bg1_x":self.display_bg1_x,"bg":self.display_bg,
            "dma_requests":self.queue.len(),"vblank_enabled":self.vblank_enabled,
            "help_bg0":self.display_help_bg0,"objects":self.display_obj,
            "window_buffers":self.windows.iter().filter(|w|!w.pixels.read().unwrap().is_empty()).count(),
            "map_buffers":self.maps.iter().filter(|m|!m.is_empty()).count(),
            "sprites":self.sprites.len(),"displayed_sprites":self.oam.len(),
            "help_backdrop":self.hardware_palette.iter().all(|&c|c==Self::help_palette()[15])})
    }
    #[cfg(test)]
    pub(super) fn loader_snapshot(&self) -> serde_json::Value {
        let mask = |values: [bool; 4]| {
            values
                .into_iter()
                .enumerate()
                .fold(0u8, |bits, (i, value)| bits | (u8::from(value) << i))
        };
        let published = std::array::from_fn(|bg| {
            self.vram[MAP[bg]..MAP[bg] + if bg == 1 { 4096 } else { 2048 }]
                .iter()
                .any(|&v| v != 0)
        });
        let mut pending_maps = 0u8;
        let mut pending_bg = false;
        for request in &self.queue {
            match request {
                Copy::Map(bg) => pending_maps |= 1 << bg,
                Copy::BackgroundTiles { .. } => pending_bg = true,
                _ => (),
            }
        }
        let palette_hash = self
            .palette
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .fold(2166136261u32, |h, b| {
                (h ^ u32::from(b)).wrapping_mul(16777619)
            });
        serde_json::json!({"vblank":u8::from(self.vblank_enabled),
            "bg":mask(self.bg_enabled),"obj":u8::from(self.obj_enabled),
            "blend":u8::from(self.blend_enabled),"display_bg":mask(self.display_bg),
            "display_obj":u8::from(self.display_obj),"display_blend":u8::from(self.display_blend),
            "map_sizes":self.maps.each_ref().map(|m|m.len()*2),
            "window_sizes":self.windows.each_ref().map(|w|w.pixels.read().unwrap().len()),
            "pending_bg":u8::from(pending_bg),"pending_maps":pending_maps,
            "published_maps":mask(published),"palette_hash":palette_hash})
    }
    #[cfg(test)]
    pub(super) fn exit_snapshot(&self) -> serde_json::Value {
        let hash = |bytes: &[u8]| {
            bytes.iter().fold(2166136261u32, |h, b| {
                (h ^ u32::from(*b)).wrapping_mul(16777619)
            })
        };
        let pending: Vec<_> = self
            .queue
            .iter()
            .map(|copy| match copy {
                Copy::Window { source, dest } => {
                    let bytes = source.read().unwrap();
                    serde_json::json!([dest, bytes.len(), hash(&bytes)])
                }
                _ => panic!("unexpected non-window exit transfer"),
            })
            .collect();
        let hashes: Vec<_> = ui::data()
            .windows
            .iter()
            .map(|t| {
                let start = CHAR[usize::from(t.bg)] + usize::from(t.base_block) * 32;
                let size = usize::from(t.width) * usize::from(t.height) * 32;
                hash(&self.vram[start..start + size])
            })
            .collect();
        serde_json::json!({"map_sizes":self.maps.each_ref().map(|m|m.len()*2),
            "window_sizes":self.windows.each_ref().map(|w|w.pixels.read().unwrap().len()),
            "pending":pending,"window_vram_hashes":hashes,
            "built":self.sprites.len(),"displayed":self.oam.len(),
            "vblank":u8::from(self.vblank_enabled)})
    }
    #[cfg(test)]
    pub(super) fn message_snapshot(&self) -> [u32; 3] {
        let hash = |bytes: &[u8]| {
            bytes.iter().fold(2166136261u32, |h, b| {
                (h ^ u32::from(*b)).wrapping_mul(16777619)
            })
        };
        let t = &ui::data().windows[2];
        let dest = CHAR[usize::from(t.bg)] + usize::from(t.base_block) * 32;
        let cpu = self.windows[2].pixels.read().unwrap();
        [
            hash(&cpu),
            hash(&self.vram[dest..dest + cpu.len()]),
            self.queue
                .iter()
                .filter(|c| matches!(c, Copy::Window {dest: d, ..} if *d == dest))
                .count() as u32,
        ]
    }
    pub fn new() -> Self {
        Self {
            maps: std::array::from_fn(|_| Vec::new()),
            windows: std::array::from_fn(Window::new),
            queue: Vec::new(),
            vram: Box::new([0; 65536]),
            palette: [0; 512],
            hardware_palette: [0; 512],
            bg_enabled: [false; 4],
            display_bg: [false; 4],
            bg1_x: 0,
            display_bg1_x: 0,
            sprites: Vec::new(),
            oam: Vec::new(),
            vblank_enabled: false,
            hold_dma: false,
            obj_enabled: false,
            display_obj: false,
            help_bg0: false,
            display_help_bg0: false,
            blend_enabled: false,
            display_blend: false,
            help_saved_regs: None,
            help_saved_tiles: None,
            help_pixels: Arc::new(RwLock::new(vec![0; 0x4000])),
            help_commits: 0,
        }
    }
    pub fn tiles(&mut self, bg: usize, base: usize, bytes: &[u8]) {
        self.queue.push(Copy::Tiles {
            dest: CHAR[bg] + base * 32,
            bytes: bytes.to_vec(),
        });
    }
    pub fn copy_map(&mut self, bg: usize) {
        self.queue.push(Copy::Map(bg));
    }
    pub fn put_window(&mut self, id: usize) {
        let t = &ui::data().windows[id];
        let bg = usize::from(t.bg);
        for y in 0..usize::from(t.height) {
            for x in 0..usize::from(t.width) {
                let index = ui::map_index(
                    usize::from(t.tilemap_left) + x,
                    usize::from(t.tilemap_top) + y,
                );
                self.maps[bg][index] = t.base_block
                    + (y * usize::from(t.width) + x) as u16
                    + (u16::from(t.palette_num) << 12);
            }
        }
    }
    pub fn copy_window(&mut self, id: usize, full: bool) {
        let t = &ui::data().windows[id];
        self.queue.push(Copy::Window {
            source: self.windows[id].pixels.clone(),
            dest: CHAR[usize::from(t.bg)] + usize::from(t.base_block) * 32,
        });
        if full {
            self.copy_map(usize::from(t.bg));
        }
    }
    pub fn fill_window(&mut self, id: usize, color: u8) {
        self.windows[id]
            .pixels
            .write()
            .unwrap()
            .fill((color & 15) * 17);
    }
    pub fn destroy_scene_resources(&mut self) {
        // FC_DestroyWindow clears each CPU window, queues COPYWIN_GFX only,
        // then removes it. The DMA source outlives its window owner. Hardware
        // tilemaps/OAM and the old VBlank callback remain until publication
        // and the saved parent callback; drawing must not perform this work.
        for id in 0..4 {
            self.fill_window(id, 0);
            let t = &ui::data().windows[id];
            for y in 0..usize::from(t.height) {
                for x in 0..usize::from(t.width) {
                    let index = ui::map_index(
                        usize::from(t.tilemap_left) + x,
                        usize::from(t.tilemap_top) + y,
                    );
                    self.maps[usize::from(t.bg)][index] = u16::from(t.palette_num) << 12;
                }
            }
            self.copy_window(id, false);
            self.windows[id] = Window::new(id);
        }
        self.maps = std::array::from_fn(|_| Vec::new());
        // MainCB2_FameCheckerMain still builds the now-empty OAM buffer after
        // its closing task destroys the sprites and changes callback2.
        self.sprites.clear();
    }
    fn pixel(&mut self, id: usize, x: i32, y: i32, color: u8) {
        let t = &ui::data().windows[id];
        if x < 0 || y < 0 || x >= i32::from(t.width) * 8 || y >= i32::from(t.height) * 8 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let offset = ((y / 8) * usize::from(t.width) + x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
        let shift = (x % 2) * 4;
        let mut bytes = self.windows[id].pixels.write().unwrap();
        bytes[offset] = (bytes[offset] & !(15 << shift)) | ((color & 15) << shift);
    }
    pub fn text(
        &mut self,
        id: usize,
        raw: &[u8],
        x: i32,
        y: i32,
        font: u8,
        colors: [u8; 3],
    ) -> Result<(), String> {
        crate::native_menu_text::walk_text(raw, font, colors, |xx, yy, q| {
            self.pixel(id, x + xx, y + yy, q)
        })
        .map(|_| ())
    }
    pub fn message(&mut self, window: &TextWindow, copies: u64) {
        assert_eq!((window.width(), window.height()), (208, 32));
        {
            let mut bytes = self.windows[2].pixels.write().unwrap();
            for y in 0..32 {
                for x in (0..208).step_by(2) {
                    let at = ((y / 8) * 26 + x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
                    bytes[at] = window.at(x, y) | (window.at(x + 1, y) << 4);
                }
            }
        }
        for _ in 0..copies {
            self.copy_window(2, false);
        }
    }
    pub fn info_box(&mut self, bg: usize, state: i16) {
        ui::update_info_box(&mut self.maps[bg], state);
        self.copy_map(bg);
    }
    pub fn clear_video(&mut self) {
        // FCSetup_ClearVideoRegisters clears hardware immediately; register
        // writes still publish through the global VBlank tail. CPU palette
        // buffers are not cleared by the original ResetPaletteFade.
        self.vram.fill(0);
        self.hardware_palette.fill(0);
        self.oam.clear();
        self.bg_enabled = [false; 4];
        self.obj_enabled = false;
        self.blend_enabled = false;
        self.help_bg0 = false;
        self.bg1_x = 0;
        self.vblank_enabled = false;
    }
    pub fn init_backgrounds(&mut self) {
        for bg in [3, 1, 2] {
            self.maps[bg] = vec![0; if bg == 1 { 2048 } else { 1024 }];
        }
    }
    fn init_windows(&mut self) {
        self.maps[0] = vec![0; 1024];
        for (window, template) in self.windows.iter_mut().zip(&ui::data().windows) {
            *window.pixels.write().unwrap() =
                vec![0; usize::from(template.width) * usize::from(template.height) * 32];
        }
    }
    pub fn init_object_palettes(&mut self) {
        for slot in 0..10 {
            self.palette[256 + slot * 16..272 + slot * 16].copy_from_slice(
                &ui::data().graphics[&format!("initial_object_palette_{slot}")].palette,
            );
        }
    }
    pub fn load_ui_sprite_palettes(&mut self) {
        self.palette[368..384].copy_from_slice(&ui::data().graphics["cursor"].palette);
        self.palette[384..400].copy_from_slice(&ui::data().graphics["spinning_pokeball"].palette);
    }
    pub fn turn_on_display(&mut self) {
        self.bg_enabled = [true; 4];
        self.obj_enabled = true;
        self.blend_enabled = true;
    }
    pub fn load_backgrounds(&mut self) {
        let d = ui::data();
        self.queue.push(Copy::BackgroundTiles {
            dest: CHAR[3],
            bytes: d.graphics["bg"].tiles.clone(),
        });
        self.palette[..32].copy_from_slice(&d.graphics["bg"].palette);
        self.palette[240..256].copy_from_slice(&d.graphics["help_palette"].palette);
        self.maps[2] = d.maps["2"].clone();
        self.maps[3] = d.maps["3"].clone();
        for y in 0..32 {
            for x in 0..32 {
                self.maps[1][ui::map_index(x + 30, y)] = d.maps["1"][y * 32 + x];
            }
        }
    }
    pub fn show_backgrounds(&mut self) {
        self.bg_enabled = [true; 4];
        for bg in [3, 2, 1] {
            self.copy_map(bg);
        }
    }
    /// LoadStdWindowFrameGfx / DrawDialogueFrame, regular non-signpost branch.
    pub fn setup_windows(&mut self) {
        self.init_windows();
        let d = ui::data();
        self.tiles(0, 512, &d.graphics["message_frame"].tiles);
        self.palette[240..256].copy_from_slice(&d.graphics["message_frame"].palette);
        // Original frame is five columns across each top/bottom corner band,
        // with the middle tile repeated across the 26-tile message window.
        for y in 0..6usize {
            for x in 0..30usize {
                let top_y = if y >= 3 { 5 - y } else { y };
                let tile = match top_y {
                    0 => Some(match x {
                        0 => 0,
                        1 => 1,
                        28 => 3,
                        29 => 4,
                        _ => 2,
                    }),
                    1 => match x {
                        0 => Some(5),
                        1 => Some(6),
                        28 => Some(8),
                        29 => Some(9),
                        _ => None,
                    },
                    _ => match x {
                        0 => Some(10),
                        1 => Some(11),
                        28 => Some(12),
                        29 => Some(13),
                        _ => None,
                    },
                };
                if let Some(tile) = tile {
                    self.maps[0][(14 + y) * 32 + x] =
                        0xf200 + tile + if y >= 3 { 0x800 } else { 0 };
                }
            }
        }
        self.fill_window(2, 1);
        self.put_window(2);
        self.put_window(0);
        self.copy_window(2, true);
        self.copy_window(0, true);
    }
    pub fn background_busy(&self) -> bool {
        self.queue
            .iter()
            .any(|copy| matches!(copy, Copy::BackgroundTiles { .. }))
    }
    /// Convenience for component fixtures; the game independently gates the
    /// scene callback and always runs the global register/DMA interrupt tail.
    pub fn vblank(&mut self, fade: u8) {
        self.vblank_banks(fade, fade);
    }
    pub fn vblank_banks(&mut self, bg_fade: u8, obj_fade: u8) {
        self.scene_vblank(bg_fade, obj_fade);
        self.global_vblank();
    }
    pub fn scene_vblank(&mut self, bg_fade: u8, obj_fade: u8) {
        if self.vblank_enabled {
            self.oam = self.sprites.clone();
            self.transfer_palette(bg_fade, obj_fade);
        }
    }
    pub fn transfer_palette(&mut self, bg_fade: u8, obj_fade: u8) {
        self.hardware_palette = std::array::from_fn(|i| {
            let mut result = 0;
            for shift in [0, 5, 10] {
                let c = ((self.palette[i] >> shift) & 31) as i32;
                let fade = if i < 256 { bg_fade } else { obj_fade }.min(16);
                result |= ((c + ((-c * i32::from(fade)) >> 4)) as u16) << shift;
            }
            result
        });
    }
    pub fn global_vblank(&mut self) {
        // CopyBufferedValuesToGpuRegs precedes ProcessDma3Requests even when
        // HELP has saved/nullified the scene VBlank callback.
        self.display_bg = self.bg_enabled;
        self.display_bg1_x = self.bg1_x;
        self.display_obj = self.obj_enabled;
        self.display_help_bg0 = self.help_bg0;
        self.display_blend = self.blend_enabled;
        if !self.hold_dma {
            for copy in std::mem::take(&mut self.queue) {
                match copy {
                    Copy::Map(bg) => {
                        for (i, &value) in self.maps[bg].iter().enumerate() {
                            self.vram[MAP[bg] + i * 2..MAP[bg] + i * 2 + 2]
                                .copy_from_slice(&value.to_le_bytes());
                        }
                    }
                    Copy::Window { source, dest } => {
                        let bytes = source.read().unwrap();
                        self.vram[dest..dest + bytes.len()].copy_from_slice(&bytes);
                    }
                    Copy::Tiles { dest, bytes } | Copy::BackgroundTiles { dest, bytes } => {
                        self.vram[dest..dest + bytes.len()].copy_from_slice(&bytes)
                    }
                    Copy::SaveHelpTiles => {
                        self.help_saved_tiles = Some(self.vram[0xc000..].into());
                    }
                    Copy::RestoreHelpTiles => {
                        if let Some(saved) = &self.help_saved_tiles {
                            self.vram[0xc000..].copy_from_slice(saved);
                        }
                    }
                    Copy::HelpPalette => {
                        self.hardware_palette[..16].copy_from_slice(&Self::help_palette());
                    }
                }
            }
        }
    }
    fn help_palette() -> [u16; 16] {
        let raw = include_bytes!("../../../assets/help/render_bg_palette.bin");
        std::array::from_fn(|i| u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]))
    }
    pub fn help_effect(
        &mut self,
        effect: crate::help_system::Effect,
        renderer: &crate::help_render::HelpRender,
    ) {
        use crate::help_system::Effect;
        match effect {
            Effect::SaveCallbacks => {
                self.help_commits = renderer.commit_count();
            }
            Effect::SaveMapTiles => self.queue.push(Copy::SaveHelpTiles),
            Effect::SaveMapGpuRegs => {
                self.help_saved_regs = Some((
                    self.bg_enabled,
                    self.obj_enabled,
                    self.help_bg0,
                    self.blend_enabled,
                ));
                self.hardware_palette[0] = Self::help_palette()[15];
                self.bg_enabled = [false; 4];
                self.obj_enabled = false;
            }
            Effect::LoadHelpGraphics => {
                self.queue.push(Copy::Tiles {
                    dest: 0xc000,
                    bytes: vec![0; 0x4000],
                });
                self.queue.push(Copy::HelpPalette);
            }
            Effect::EnableHelpDisplay => {
                self.blend_enabled = false;
                self.help_bg0 = true;
                self.bg_enabled = [true, false, false, false];
                self.obj_enabled = false;
            }
            Effect::RestoreMapTiles => {
                self.bg_enabled = [false; 4];
                self.obj_enabled = false;
                self.queue.push(Copy::RestoreHelpTiles);
            }
            Effect::FillPalettesWithHelpBackdrop => {
                self.hardware_palette.fill(Self::help_palette()[15])
            }
            Effect::RestoreGpuRegs => {
                if let Some((bg, obj, help, blend)) = self.help_saved_regs.take() {
                    self.bg_enabled = bg;
                    self.obj_enabled = obj;
                    self.help_bg0 = help;
                    self.blend_enabled = blend;
                }
            }
            _ => (),
        }
    }
    pub fn help_commit(&mut self, renderer: &crate::help_render::HelpRender) {
        if self.help_commits != renderer.commit_count() {
            self.help_commits = renderer.commit_count();
            self.help_pixels
                .write()
                .unwrap()
                .copy_from_slice(renderer.committed_buffer());
            self.queue.push(Copy::Window {
                source: self.help_pixels.clone(),
                dest: 0xc000,
            });
        }
    }
    fn bg_pixel(&self, bg: usize, x: usize, y: usize) -> Option<usize> {
        if !self.display_bg[bg] {
            return None;
        }
        let width = if bg == 1 { 512 } else { 256 };
        let x = (x + if bg == 1 {
            usize::from(self.display_bg1_x)
        } else {
            0
        }) % width;
        let help = bg == 0 && self.display_help_bg0;
        let p = (if help { 0xf800 } else { MAP[bg] }) + ui::map_index(x / 8, y / 8) * 2;
        let entry = u16::from_le_bytes([self.vram[p], self.vram[p + 1]]);
        let sx = if entry & 0x400 != 0 { 7 - x % 8 } else { x % 8 };
        let sy = if entry & 0x800 != 0 { 7 - y % 8 } else { y % 8 };
        let offset = (if help { 0xc000 } else { CHAR[bg] })
            + usize::from(entry & 1023) * 32
            + sy * 4
            + sx / 2;
        let index = (self.vram[offset] >> ((sx % 2) * 4)) & 15;
        (index != 0).then_some(usize::from(entry >> 12) * 16 + usize::from(index))
    }
    fn sprite_pixel(sprite: &Sprite, x: usize, y: usize) -> Option<usize> {
        let mut xx = x as i32 - i32::from(sprite.x);
        let mut yy = y as i32 - i32::from(sprite.y);
        if xx < 0 || yy < 0 || xx >= sprite.width as i32 || yy >= sprite.height as i32 {
            return None;
        }
        if let Some([a, b, c, d]) = sprite.affine {
            let dx = xx - sprite.width as i32 / 2;
            let dy = yy - sprite.height as i32 / 2;
            xx = ((i32::from(a) * dx + i32::from(b) * dy) >> 8) + sprite.width as i32 / 2;
            yy = ((i32::from(c) * dx + i32::from(d) * dy) >> 8) + sprite.height as i32 / 2;
            if xx < 0 || yy < 0 || xx >= sprite.width as i32 || yy >= sprite.height as i32 {
                return None;
            }
        }
        let q = sprite.pixels[yy as usize * sprite.width + xx as usize];
        (q != 0).then_some(256 + usize::from(sprite.palette) * 16 + usize::from(q))
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        for y in 0..160 {
            for x in 0..240 {
                let (mut color, mut key, mut blend) = (0usize, (4u8, 2u8, 255u8), false);
                for bg in 0..4 {
                    if let Some(index) = self.bg_pixel(bg, x, y) {
                        let next = (
                            if bg == 0 && self.display_help_bg0 {
                                0
                            } else {
                                PRIORITY[bg]
                            },
                            1,
                            bg as u8,
                        );
                        if next < key {
                            color = index;
                            key = next;
                            blend = false;
                        }
                    }
                }
                for sprite in self.oam.iter().filter(|s| self.display_obj && !s.invisible) {
                    if let Some(index) = Self::sprite_pixel(sprite, x, y) {
                        let next = (sprite.priority, 0, sprite.oam);
                        if next < key {
                            color = index;
                            key = next;
                            blend = sprite.blend && self.display_blend;
                        }
                    }
                }
                let raw = self.hardware_palette[color];
                let channel = |shift: u32| {
                    let mut c = (raw >> shift) & 31u16;
                    if blend {
                        c = (c * 7u16) >> 4;
                    }
                    let c = c as u8;
                    (c << 3) | (c >> 2)
                };
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::new(channel(0), channel(5), channel(10), 255),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn allocated_video() -> Video {
        let mut video = Video::new();
        video.init_backgrounds();
        video.init_windows();
        video
    }
    #[test]
    fn fame_help_original_dma_trace_restores_exact_charblock_and_palette() {
        use crate::help_system::{Facts, HelpSystem};
        let rows: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/help-cases.json"
        ))
        .unwrap();
        let mut v = allocated_video();
        v.vblank_enabled = true;
        v.obj_enabled = true;
        v.blend_enabled = true;
        v.bg_enabled = [true; 4];
        v.bg1_x = 100;
        for (i, b) in v.vram.iter_mut().enumerate() {
            *b = (i * 37 + 19) as u8;
        }
        v.palette = std::array::from_fn(|i| i as u16);
        let original = v.vram.clone();
        let cpu_palette = v.palette;
        let mut help = HelpSystem::default();
        help.enabled = 1;
        help.set_context(20);
        let progress = crate::help_content::ProgressFacts::from_flags(|_| false, false, 0);
        let facts = Facts {
            button_mode: 0,
            remote_link_players: 0,
            suppress_volume_reduction: 0,
            save_status: 1,
            saved_seen_intro: true,
            progress: &progress,
        };
        for (frame, row) in rows.as_array().unwrap().iter().enumerate() {
            if help.video_state == 0 {
                v.scene_vblank(0, 0);
            }
            v.global_vblank();
            let keys = row["key"].as_u64().unwrap() as u16;
            for effect in help.callback(keys, keys, &facts) {
                v.help_effect(effect, &help.renderer);
            }
            if help.video_state != 0 {
                v.help_commit(&help.renderer);
            } else {
                v.bg1_x += 10;
            }
            assert_eq!(
                v.vram[0xc000..] == original[0xc000..],
                row["restored"] == 1,
                "charblock frame{frame}"
            );
            assert!(
                v.vram[..0xc000] == original[..0xc000],
                "HELP preserves lower VRAM frame{frame}"
            );
            assert_eq!(v.palette, cpu_palette, "unfaded scene palette frame{frame}");
            assert_eq!(
                v.debug()["help_backdrop"],
                row["blue"] == 1,
                "visible palette frame{frame}"
            );
        }
        assert!(v.vram[..] == original[..]);
        assert_eq!(v.hardware_palette, cpu_palette);
    }
    #[test]
    fn fame_video_queued_windows_read_live_source_only_at_vblank() {
        let mut v = allocated_video();
        v.fill_window(0, 1);
        v.copy_window(0, true);
        v.fill_window(0, 2);
        assert_eq!(v.vram[20 * 32], 0);
        v.hold_dma = true;
        v.vblank(0);
        assert_eq!(v.vram[20 * 32], 0);
        v.hold_dma = false;
        v.vblank(0);
        assert_eq!(v.vram[20 * 32], 0x22);
        v.fill_window(0, 3);
        v.vblank(0);
        assert_eq!(v.vram[20 * 32], 0x22, "CPU edits need a queued copy");
    }
    #[test]
    fn fame_video_keeps_bg1_second_block_and_registers_unpublished_until_vblank() {
        let mut v = allocated_video();
        v.load_backgrounds();
        v.show_backgrounds();
        v.setup_windows();
        v.info_box(1, 4);
        assert!(v.background_busy());
        v.vblank(16);
        assert!(!v.background_busy());
        assert_eq!(
            &v.vram[MAP[1] + 2048..MAP[1] + 2050],
            &ui::data().maps["1"][2].to_le_bytes()
        );
        v.bg_enabled = [true; 4];
        v.bg1_x = 240;
        v.vblank_enabled = true;
        assert_eq!(v.display_bg1_x, 0);
        v.vblank(0);
        assert_eq!(v.display_bg1_x, 240);
        assert_eq!(
            v.hardware_palette[240..256],
            ui::data().graphics["message_frame"].palette
        );
    }
    #[test]
    fn fame_video_dialogue_border_matches_original_frame_function() {
        let expected: Vec<u16> = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/message-frame-case.json"
        ))
        .unwrap();
        let mut v = allocated_video();
        v.setup_windows();
        for (index, tile) in expected.into_iter().enumerate() {
            if tile != 0x5a5a {
                assert_eq!(v.maps[0][index], tile, "frame tile {index}");
            }
        }
    }
    #[test]
    fn fame_video_oam_priority_and_semitransparent_color_follow_gba_rules() {
        let mut v = allocated_video();
        v.vblank_enabled = true;
        v.obj_enabled = true;
        v.blend_enabled = true;
        v.palette[257] = 31;
        v.palette[258] = 31 << 5;
        let sprite = |oam, pixel, priority, blend| Sprite {
            subpriority: 0,
            invisible: false,
            oam,
            x: 10,
            y: 10,
            width: 8,
            height: 8,
            pixels: vec![pixel; 64],
            palette: 0,
            priority,
            blend,
            affine: None,
        };
        v.sprites = vec![sprite(10, 1, 2, false), sprite(2, 2, 2, false)];
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        v.vblank(0);
        v.draw(&mut fb);
        assert_eq!(fb.get_pixel(10, 10), Some(Rgba::new(0, 255, 0, 255)));
        v.sprites[0].priority = 0;
        v.sprites[0].blend = true;
        v.draw(&mut fb);
        assert_eq!(
            fb.get_pixel(10, 10),
            Some(Rgba::new(0, 255, 0, 255)),
            "unpublished OAM cannot change display"
        );
        v.vblank(0);
        v.draw(&mut fb);
        assert_eq!(
            fb.get_pixel(10, 10),
            Some(Rgba::new(107, 0, 0, 255)),
            "31*7/16 truncates to native channel 13"
        );
    }
    #[test]
    fn fame_video_render_fixture_uses_original_windows_and_fonts() {
        let mut v = allocated_video();
        v.load_backgrounds();
        v.show_backgrounds();
        v.setup_windows();
        v.info_box(1, 4);
        let d = ui::data();
        for (row, person) in [0usize, 2, 3, 13].into_iter().enumerate() {
            v.text(
                0,
                &d.list_names[person],
                8,
                4 + 14 * row as i32,
                2,
                if row == 0 { [0, 6, 7] } else { [0, 2, 3] },
            )
            .unwrap();
        }
        v.text(0, &d.texts["gFameCheckerText_Cancel"], 8, 60, 2, [0, 2, 3])
            .unwrap();
        let help = &d.texts["gFameCheckerText_MainScreenUI"];
        let width = crate::native_menu_text::walk_text(help, 0, [0, 1, 2], |_, _, _| {}).unwrap();
        v.text(1, help, 188 - width, 0, 0, [0, 1, 2]).unwrap();
        v.put_window(1);
        v.copy_window(0, true);
        v.copy_window(1, true);
        v.bg_enabled = [true; 4];
        v.vblank_enabled = true;
        v.vblank(0);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        v.draw(&mut fb);
        if let Ok(path) = std::env::var("FIRERED_FAME_VIDEO_FIXTURE") {
            std::fs::write(path, &fb.data).unwrap();
        }
        assert!(fb.data.chunks_exact(4).all(|p| p[3] == 255));
    }
    #[test]
    fn fame_video_original_message_streams_run_through_native_printer() {
        use dotzuki_renderer::input::{GbButton, InputState};
        for (symbol, source) in &ui::data().texts {
            if !symbol.starts_with("gFameCheckerFlavorText_")
                && !symbol.starts_with("gFameCheckerPerson")
            {
                continue;
            }
            // Controlled fixture names only; production expands the live names.
            let mut raw = Vec::new();
            let mut at = 0;
            while at < source.len() {
                if source[at] == 253 {
                    assert!([1, 6].contains(&source[at + 1]));
                    raw.extend(if source[at + 1] == 1 {
                        vec![0xcc, 0xbf, 0xbe]
                    } else {
                        vec![0xbc, 0xc6, 0xcf, 0xbf]
                    });
                    at += 2;
                } else {
                    raw.push(source[at]);
                    at += 1;
                }
            }
            let mut printer = crate::mail_message::MailMessage::new(raw, 2, 2).unwrap();
            for frame in 0..10000 {
                let mut input = InputState::new();
                if frame % 4 == 0 {
                    input.press(GbButton::A);
                }
                printer
                    .run(&input, false)
                    .unwrap_or_else(|error| panic!("{symbol}: {error:?}"));
                printer.vblank();
                if !printer.active() {
                    break;
                }
            }
            assert!(!printer.active(), "{symbol} did not reach EOS");
        }
        let mut v = allocated_video();
        v.load_backgrounds();
        v.show_backgrounds();
        v.setup_windows();
        v.info_box(1, 4);
        let mut printer =
            crate::mail_message::MailMessage::new(ui::data().flavor(0, 0).to_vec(), 2, 2).unwrap();
        for _ in 0..1000 {
            printer.run(&InputState::new(), false).unwrap();
            printer.vblank();
            if printer.debug_snapshot()["state"] == "Clear" {
                break;
            }
        }
        assert_eq!(
            printer.debug_snapshot()["state"],
            "Clear",
            "original question pauses before its answer"
        );
        v.message(printer.visible().unwrap(), 1);
        v.bg_enabled = [true; 4];
        v.vblank_enabled = true;
        v.vblank(0);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        v.draw(&mut fb);
        if let Ok(path) = std::env::var("FIRERED_FAME_VIDEO_FIXTURE") {
            std::fs::write(format!("{path}.message"), &fb.data).unwrap();
        }
    }
}
