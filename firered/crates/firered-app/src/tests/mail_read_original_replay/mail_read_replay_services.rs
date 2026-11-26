//! Bounded original-host response fixture, intentionally outside controller.rs.
use crate::mail_read::controller::*;
pub struct HostServices {
    pub allocation_bytes: u32,
    pub allocation_success: bool,
    pub windows_success: bool,
    pub dma_remaining: u16,
    pub queue_remaining: u16,
    pub link: bool,
    pub fade_busy: bool,
    pub fade_active: bool,
    pub icon_id: u8,
    pub from_width: i32,
    pub alternate: bool,
    pub seen: Vec<Request>,
    pub palettes: [[u16; 16]; 12],
    pub fade_begin_response: (bool, bool, bool),
}
impl HostServices {
    pub fn new(alternate: bool) -> Self {
        let raw = include_bytes!("../../../../../../assets/recreation-mailbox/drafts/mail-read-controller/stationery-palettes.bin");
        let palettes = std::array::from_fn(|t| {
            std::array::from_fn(|i| {
                u16::from_le_bytes([raw[t * 32 + i * 2], raw[t * 32 + i * 2 + 1]])
            })
        });
        Self {
            allocation_bytes: 8472,
            allocation_success: true,
            windows_success: true,
            dma_remaining: 0,
            queue_remaining: 0,
            link: false,
            fade_busy: false,
            fade_active: false,
            icon_id: if alternate { 7 } else { 5 },
            from_width: if alternate { 19 } else { 24 },
            alternate,
            seen: Vec::new(),
            palettes,
            fade_begin_response: (true, true, true),
        }
    }
    pub fn acknowledge_fade(&mut self) {
        self.fade_busy = false;
        self.fade_active = false;
    }
    fn remaining(n: &mut u16) -> bool {
        if *n == 0 {
            false
        } else {
            *n -= 1;
            true
        }
    }
    pub fn intl_label(&self) -> &'static str {
        if self.alternate {
            "mutation_leaf"
        } else {
            "identity_leaf"
        }
    }
}
impl ServiceAdapter for HostServices {
    fn observe(&mut self, r: &Request) {
        if matches!(r, Request::ResetFade) {
            self.fade_active = false;
        }
        self.seen.push(r.clone());
    }
    fn resource_allocation_bytes(&self) -> u32 {
        self.allocation_bytes
    }
    fn allocate_zeroed(&mut self) -> bool {
        self.allocation_success
    }
    fn init_windows(&mut self) -> bool {
        self.windows_success
    }
    fn dma_busy(&mut self) -> bool {
        Self::remaining(&mut self.dma_remaining)
    }
    fn receive_queue_busy(&mut self) -> bool {
        Self::remaining(&mut self.queue_remaining)
    }
    fn link_active(&mut self) -> bool {
        self.link
    }
    fn text_palette(&mut self, index: u8) -> [u16; 16] {
        assert_eq!(index, 0);
        std::array::from_fn(|i| {
            if self.alternate {
                0x2000 + i as u16
            } else {
                0x1000 + i as u16
            }
        })
    }
    fn stationery_palette(&mut self, t: u8) -> [u16; 16] {
        self.palettes[t as usize]
    }
    fn create_icon(&mut self, _species: u16, _x: i16, _y: i16, _priority: u8, _extra: bool) -> u8 {
        self.icon_id
    }
    fn begin_fade(
        &mut self,
        _selected: u32,
        _delay: i8,
        _start: u8,
        _end: u8,
        _color: u16,
    ) -> bool {
        let (accepted, busy, active) = self.fade_begin_response;
        self.fade_busy = busy;
        self.fade_active = active;
        accepted
    }
    fn update_fade(&mut self) -> bool {
        self.fade_active = self.fade_busy;
        self.fade_busy
    }
    fn fade_active(&self) -> bool {
        self.fade_active
    }
    fn word_invalid(&mut self, word: u16) -> Result<bool, Error> {
        if word <= 20 || word == 65534 || word == 65535 {
            Ok(word == 65534)
        } else {
            Err(Error::WordLeafOutOfDomain(word))
        }
    }
    fn lookup_word(&mut self, group: u8, index: u16) -> Result<Vec<u8>, Error> {
        if group != 0 || index > 20 {
            return Err(Error::WordLeafOutOfDomain((group as u16) * 512 + index));
        }
        Ok(if index == 20 {
            vec![0, if self.alternate { 0xe8 } else { 0xbc }, 255]
        } else if self.alternate {
            vec![0xd0 + index as u8, 0xe0 + (index % 5) as u8, 255]
        } else {
            vec![0xbb + (index % 26) as u8, 255]
        })
    }
    fn from_text(&self) -> Vec<u8> {
        vec![
            0xc0,
            if self.alternate { 0xe7 } else { 0xe6 },
            0xe3,
            0xe1,
            0,
            255,
        ]
    }
    fn invalid_word_text(&self) -> Vec<u8> {
        if self.alternate {
            vec![0xad, 0xad, 255]
        } else {
            vec![0xac, 0xac, 0xac, 255]
        }
    }
    fn internationalize(&mut self, language: u8, text: &[u8]) -> Result<Vec<u8>, Error> {
        assert_eq!(language, 1);
        let mut after = text.to_vec();
        if self.alternate && after[0] != 255 {
            after[0] = 0xd4;
        }
        Ok(after)
    }
    fn text_width(&mut self, font: u8, text: &[u8], spacing: i16) -> i32 {
        assert_eq!(font, 1);
        assert_eq!(text, self.from_text());
        assert_eq!(spacing, 0);
        self.from_width
    }
}
