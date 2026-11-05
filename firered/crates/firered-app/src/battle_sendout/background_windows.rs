//! Native window tile buffers and queued copies into the same BG VRAM.
use super::{Backgrounds, Dma, Window};

impl Window {
    pub fn new(template: [u16; 7]) -> Self {
        Self {
            template,
            pixels: vec![0; usize::from(template[3] * template[4]) * 32],
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, value: u8) {
        let width = i32::from(self.template[3]) * 8;
        let height = i32::from(self.template[4]) * 8;
        if !(0..width).contains(&x) || !(0..height).contains(&y) {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let at = (y / 8 * usize::from(self.template[3]) + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
        let shift = x % 2 * 4;
        self.pixels[at] = (self.pixels[at] & !(15 << shift)) | ((value & 15) << shift);
    }

    pub fn print(&mut self, x: i32, y: i32, raw: &[u8], font: u8, colors: [u8; 3]) {
        crate::native_menu_text::walk_text(raw, font, colors, |xx, yy, q| {
            self.set_pixel(x + xx, y + yy, q)
        })
        .expect("native window glyphs");
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: u8) {
        for yy in y..y + height {
            for xx in x..x + width {
                self.set_pixel(xx, yy, color);
            }
        }
    }

    pub fn sync_printer(&mut self, source: &firered_data::TextWindow) {
        assert_eq!(
            (
                usize::from(self.template[3]) * 8,
                usize::from(self.template[4]) * 8
            ),
            (source.width(), source.height())
        );
        for y in 0..source.height() {
            for x in 0..source.width() {
                self.set_pixel(x as i32, y as i32, source.at(x, y));
            }
        }
    }
}

impl Backgrounds {
    pub fn queue_static_tiles(&mut self, destination: usize, bytes: &'static [u8]) {
        self.queue.push(Dma::CopyStaticTiles { destination, bytes });
    }

    fn map_rect(&mut self, bg: usize, left: u16, top: u16, width: u16, height: u16, entry: u16) {
        // These original menu windows occupy the first 32x32 screen block.
        for y in top..top + height {
            for x in left..left + width {
                self.planes[bg].cpu_map[usize::from(y) * 32 + usize::from(x)] = entry;
            }
        }
    }

    pub fn draw_window_frame(&mut self, window: usize, base: u16, palette: u16) {
        let [bg, x, y, w, h, _, _] = self.windows[window].template;
        for (tile, left, top, width, height) in [
            (0, x - 1, y - 1, 1, 1),
            (1, x, y - 1, w, 1),
            (2, x + w, y - 1, 1, 1),
            (3, x - 1, y, 1, h),
            (5, x + w, y, 1, h),
            (6, x - 1, y + h, 1, 1),
            (7, x, y + h, w, 1),
            (8, x + w, y + h, 1, 1),
        ] {
            self.map_rect(
                usize::from(bg),
                left,
                top,
                width,
                height,
                base + tile | palette << 12,
            );
        }
        self.windows[window].pixels.fill(0x11);
        self.put_window_map(window);
    }

    pub fn clear_window_frame(&mut self, window: usize) {
        let [bg, x, y, w, h, _, _] = self.windows[window].template;
        self.map_rect(usize::from(bg), x - 1, y - 1, w + 2, h + 2, 0);
        self.windows[window].pixels.fill(0);
    }

    /// CopyWindowToVram(COPYWIN_GFX) keeps the live CPU buffer as its source
    /// until the main loop drains DMA, just like other queued BG transfers.
    pub fn queue_window_tiles(&mut self, window: usize) {
        self.queue.push(Dma::WindowTiles { window });
    }

    pub fn put_window_map(&mut self, window: usize) {
        let [bg, left, top, width, height, palette, base] = self.windows[window].template;
        let plane = &mut self.planes[usize::from(bg)];
        for y in 0..height {
            for x in 0..width {
                let (xx, yy) = (usize::from(left + x), usize::from(top + y));
                let block = if plane.screen_size == 2 {
                    yy / 32
                } else {
                    xx / 32 + yy / 32 * 2
                };
                plane.cpu_map[block * 1024 + yy % 32 * 32 + xx % 32] =
                    base + y * width + x | palette << 12;
            }
        }
    }
}
