//! Non-link BattleIntroSlide1/2/3 and their BG3 HBlank DMA buffers.
//! Task words live in Game's TaskPool; VBlank publishes window/scanline state.
use super::{Host, TaskFunction};

#[cfg(test)]
#[path = "intro_background_tests.rs"]
mod tests;

impl super::Opening {
    pub fn intro_background_debug(&self) -> serde_json::Value {
        let bg = &self.state.backgrounds;
        serde_json::json!({
            "gate": self.state.intro_slide_active,
            "bg1_scroll": bg.planes[0].live_scroll,
            "bg3_rows": bg.scanline.as_ref().and_then(|s| s.live.as_ref()).map(|r| [r[0],r[79],r[80],r[159]]),
            "window": bg.window_registers,
            "window_pending": bg.scanline.as_ref().map(|s|s.win0v),
            "blend": bg.blend_registers(),
            "scanline_state": bg.scanline.as_ref().map(|s|s.state),
        })
    }
}

use super::scanline::Scanline;

fn entry_art(terrain: u8) -> (&'static [u8], &'static [u8]) {
    macro_rules! art {
        ($name:literal) => {
            (
                &include_bytes!(concat!("../../../../assets/battle_entry/", $name, ".4bpp"))[..],
                &include_bytes!(concat!("../../../../assets/battle_entry/", $name, ".bin"))[..],
            )
        };
    }
    match terrain {
        0 => art!("grass"),
        1 => art!("longgrass"),
        2 => art!("sand"),
        3 => art!("underwater"),
        4 => art!("water"),
        5 => art!("pond"),
        6 => art!("mountain"),
        7 => art!("cave"),
        _ => art!("building"),
    }
}

fn cos2(angle: u16) -> i16 {
    const TABLE: &[u8; 360] = include_bytes!("../../../../assets/battle_entry/sine_degrees.u16le");
    let angle = angle.wrapping_add(90);
    let at = usize::from(angle % 180) * 2;
    let value = i16::from_le_bytes([TABLE[at], TABLE[at + 1]]);
    if angle / 180 & 1 != 0 {
        -value
    } else {
        value
    }
}

impl Host<'_> {
    /// The PrepareBackgroundSlide boundary follows original video setup.
    /// Entry graphics may differ from the location-derived animation terrain.
    pub fn prepare_intro_background(&mut self, entry: u8, frame: u8) {
        let bg = &mut self.state.backgrounds;
        bg.adopt_post_intro_bg0(frame, self.palettes)
            .expect("battle textbox setup");
        for plane in &mut bg.planes[..2] {
            plane.char_base = 1;
            plane.sync_gpu_config();
        }
        let (tiles, map) = entry_art(entry);
        assert!(tiles.len() <= 0x4000 && map.len() <= 0x1000);
        bg.vram[0x4000..0x4000 + tiles.len()].copy_from_slice(tiles);
        bg.vram[0xe000..0xe000 + map.len()].copy_from_slice(map);
        bg.dispcnt = 0xbf40;
        bg.window_registers = [0x00f0, 0x5051, 0, 0];
        bg.winin = 0;
        bg.winout = 0;
        bg.scanline = Some(Scanline::default());
    }

    /// PlayerHandleIntroSlide completes immediately. The task's flag gates
    /// trainer sprites independently of the controller exec bit.
    pub fn command_intro_slide(&mut self, terrain: u8) {
        assert!(terrain < 10 && self.state.flags.0 & 2 == 0 && !self.state.flags.multi());
        let id = self.create_task(TaskFunction::IntroSlide, 0);
        self.tasks.pool.slots[usize::from(id)].data[..7].fill(0);
        self.tasks.pool.slots[usize::from(id)].data[1] = i16::from(terrain);
        self.state.intro_slide_active = true;
    }

    pub(super) fn intro_slide_task(&mut self, id: u8) {
        let mut data = self.tasks.pool.slots[usize::from(id)].data;
        let terrain = data[1];
        let style = match terrain {
            2..=4 => 2,
            8 | 9 => 3,
            _ => 1,
        };
        let bg = &mut self.state.backgrounds;
        let scan = bg.scanline.as_mut().expect("intro DMA owner");
        let dx = if style == 1 || terrain == 3 { 6 } else { 8 };
        bg.planes[0].scroll[0] = bg.planes[0].scroll[0].wrapping_add(dx);
        if terrain == 4 {
            bg.planes[0].scroll[1] = cos2(data[6] as u16) / 512 - 8;
            data[6] += if data[6] < 180 { 4 } else { 6 };
            if data[6] == 360 {
                data[6] = 0;
            }
        }
        match data[0] {
            0 => {
                if style == 2 {
                    data[4] = 16;
                }
                if style == 3 {
                    bg.bldcnt = 0x1842;
                    bg.bldalpha = 0x0808;
                    bg.bldy = 0;
                    data[4] = 0x0808;
                }
                data[2] = 1;
                data[0] += 1;
            }
            1 => {
                data[2] -= 1;
                if data[2] == 0 {
                    data[0] += 1;
                    bg.winin = 0x003f;
                }
            }
            2 => {
                scan.win0v = scan.win0v.wrapping_sub(0xff);
                if scan.win0v & 0xff00 == 0x3000 {
                    data[0] += 1;
                    data[2] = 240;
                    data[3] = 32;
                    if style != 1 {
                        data[5] = 1;
                    }
                    self.state.intro_slide_active = false;
                }
            }
            3 => {
                if data[3] != 0 {
                    data[3] -= 1;
                    if style == 2 && data[3] == 0 {
                        bg.bldcnt = 0x1842;
                        bg.bldalpha = 15;
                        bg.bldy = 0;
                    }
                } else if style == 1 {
                    let (end, step) = if terrain == 1 { (-80, 2) } else { (-56, 1) };
                    if bg.planes[0].scroll[1] != end {
                        bg.planes[0].scroll[1] = bg.planes[0].scroll[1].wrapping_sub(step);
                    }
                } else if data[4] & if style == 2 { 31 } else { 15 } != 0 {
                    data[5] -= 1;
                    if data[5] == 0 {
                        data[4] += 255;
                        data[5] = if style == 2 { 4 } else { 6 };
                    }
                }
                if scan.win0v & 0xff00 != 0 {
                    scan.win0v = scan.win0v.wrapping_sub(0x3fc);
                }
                if data[2] != 0 {
                    data[2] -= 2;
                }
                for (y, value) in scan.buffers[scan.source].iter_mut().enumerate() {
                    *value = if y < 80 { data[2] } else { -data[2] };
                }
                if data[2] == 0 {
                    scan.state = 3;
                    data[0] += 1;
                    bg.vram[0xe000..0xe800].fill(0);
                    for (i, size) in [(0, 2), (1, 1)] {
                        bg.planes[i].char_base = 0;
                        // SetBgAttribute changes the saved character base;
                        // the explicit BGxCNT write sets hardware priority 0.
                        bg.planes[i].gpu = super::backgrounds::GpuPlane {
                            char_base: 0,
                            map_base: if i == 0 { 28 } else { 30 },
                            screen_size: size,
                            priority: 0,
                            mosaic: false,
                        };
                    }
                }
            }
            4 => {
                bg.planes[0].scroll = [0; 2];
                bg.planes[1].scroll = [0; 2];
                bg.bldcnt = 0;
                bg.bldalpha = 0;
                bg.bldy = 0;
                bg.winin = 0x3f3f;
                bg.winout = 0x3f3f;
                self.tasks.pool.destroy(id);
            }
            _ => {}
        }
        if style != 1 && data[0] != 4 {
            bg.bldalpha = data[4] as u16;
        }
        self.tasks.pool.slots[usize::from(id)].data = data;
    }
}
