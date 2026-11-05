//! The one battle HBlank source: intro BG3 slide or a General-animation wave.
pub(super) struct Scanline {
    pub plane: usize,
    pub update_window: bool,
    pub wave: Option<[i16; 256]>,
    pub stop_wave: bool,
    pub buffers: [[i16; 160]; 2],
    pub source: usize,
    pub state: u8,
    pub win0v: u16,
    pub live: Option<[i16; 160]>,
}

impl Default for Scanline {
    fn default() -> Self {
        let rows = std::array::from_fn(|y| if y < 80 { 240 } else { -240 });
        Self {
            plane: 3,
            update_window: true,
            wave: None,
            stop_wave: false,
            buffers: [rows; 2],
            source: 0,
            state: 1,
            win0v: 0x5051,
            live: None,
        }
    }
}

impl Scanline {
    pub fn vblank(&mut self) {
        match self.state {
            0 => {}
            3 => {
                self.state = 0;
                self.live = None;
                self.stop_wave = true;
            }
            _ => {
                self.live = Some(self.buffers[self.source]);
                self.source ^= 1;
            }
        }
    }
}
