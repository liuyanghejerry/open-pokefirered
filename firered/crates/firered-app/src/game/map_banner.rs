use super::*;

use crate::field_tasks::Function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Phase {
    Create = 0,
    SlideIn = 1,
    Hold = 3,
    SlideOut = 4,
    Clear = 6,
    Remove = 7,
    Destroy = 8,
}

/// Task_MapNamePopup writes BG0VOFS during the field callback. VBlank services
/// the queued window copies independently of drawing.
#[derive(Debug)]
pub(crate) struct MapNamePopup {
    phase: Phase,
    pub(super) text: String,
    pub(super) width: i32,
    pub(super) text_area: i32,
    hold: u8,
    position: i16,
    published_scroll: i16,
    queued_scroll: Option<i16>,
    reshow: Option<(String, i32)>,
    copy_vblanks: u8,
    initial_copy_vblanks: u8,
    from_continue: bool,
    map_loading: bool,
    mapped: bool,
    pub(super) visible: bool,
    pub(super) age: u32,
}

impl MapNamePopup {
    fn new(text: String, width: i32) -> Self {
        Self {
            phase: Phase::Create,
            text,
            width,
            text_area: width,
            hold: 0,
            position: 0,
            published_scroll: 0,
            queued_scroll: None,
            reshow: None,
            copy_vblanks: 0,
            initial_copy_vblanks: 1,
            from_continue: false,
            map_loading: true,
            mapped: false,
            visible: false,
            age: 0,
        }
    }

    pub(super) fn map_load_callback_finished(&mut self) {
        self.map_loading = false;
    }

    pub(super) fn wait_for_resume_tiles(&mut self) {
        // ReturnToFieldLocal rebuilds both field tilesets before creating
        // the popup. Its first COPYWIN_FULL shares the outstanding DMA queue.
        self.initial_copy_vblanks = 2;
        self.from_continue = true;
    }

    pub(super) fn vblank(&mut self) {
        if let Some(scroll) = self.queued_scroll.take() {
            self.published_scroll = scroll;
        }
        if self.copy_vblanks > 0 {
            self.copy_vblanks -= 1;
            if self.copy_vblanks == 0 {
                self.visible = self.mapped;
            }
        }
    }

    pub(super) fn screen_y(&self) -> i32 {
        // tilemapTop 29 on a 32-row BG, scrolled by BG0VOFS.
        -24 - i32::from(self.published_scroll)
    }

    pub(super) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "frame": self.age, "phase": self.phase as u8, "hold": self.hold,
            "position": self.position, "reshow": self.reshow.is_some(),
            "published_scroll": self.published_scroll, "visible": self.visible
        })
    }

    pub(super) fn server_debug_fields(&self) -> (&str, i32, i32, Option<&str>) {
        (&self.text, self.width, self.screen_y(), self.reshow.as_ref().map(|(t, _)| t.as_str()))
    }
}

impl FireRedGame {
    fn map_name_label(map: &GameMap) -> (String, i32) {
        let text = match map.preview_display_name() {
            Some(Some(name)) => name.to_owned(),
            Some(None) => default_banner_text(map.name()),
            None => banner_text(map.name()),
        };
        (text, banner_window_width(map.name()))
    }

    pub(super) fn show_map_name_popup(&mut self) {
        self.request_map_name_popup(Self::map_name_label(&self.map));
    }

    pub(super) fn show_connected_map_name(&mut self, destination: &str) {
        let target = self.registry.get(destination);
        let different = match (
            firered_data::dex_area::map_section(self.map.name()),
            firered_data::dex_area::map_section(destination),
        ) {
            (Some(from), Some(to)) => from != to,
            _ => target.show_map_name(),
        };
        if different {
            self.request_map_name_popup(Self::map_name_label(target));
        }
    }

    fn request_map_name_popup(&mut self, label: (String, i32)) {
        if self.has_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP") || matches!(self.quest_log_state(), 2 | 3)
        {
            return;
        }
        if let Some(popup) = &mut self.native_field_tasks.map_name_popup {
            popup.phase = Phase::SlideOut;
            popup.reshow = Some(label);
            popup.map_loading = true;
            return;
        }
        let id = self
            .native_field_tasks
            .pool
            .create(Function::MapNamePopup, 90);
        if self.native_field_tasks.pool.slots[usize::from(id)].function == Function::MapNamePopup {
            self.native_field_tasks.map_name_popup = Some(MapNamePopup::new(label.0, label.1));
        }
    }

    pub(super) fn dismiss_map_name_popup(&mut self) {
        if let Some(popup) = &mut self.native_field_tasks.map_name_popup {
            if !matches!(popup.phase, Phase::Clear | Phase::Remove | Phase::Destroy) {
                popup.phase = Phase::Clear;
            }
        }
    }

    pub(super) fn reset_map_name_popup(&mut self) {
        if let Some(id) = self
            .native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == Function::MapNamePopup)
        {
            self.native_field_tasks.pool.destroy(id as u8);
        }
        self.native_field_tasks.map_name_popup = None;
    }

    pub(super) fn run_map_name_popup(&mut self, id: u8) {
        let Some(mut popup) = self.native_field_tasks.map_name_popup.take() else {
            self.native_field_tasks.pool.destroy(id);
            return;
        };
        // Both LoadMap and a CameraUpdate across a connection cross a VBlank
        // before the field starts running this newly requested task.
        if std::mem::take(&mut popup.map_loading) {
            self.native_field_tasks.map_name_popup = Some(popup);
            return;
        }
        popup.age = popup.age.saturating_add(1);
        let mut request_scroll = false;
        match popup.phase {
            Phase::Create => {
                popup.mapped = true;
                popup.copy_vblanks = popup.initial_copy_vblanks;
                popup.phase = Phase::SlideIn;
                request_scroll = true;
            }
            Phase::SlideIn if popup.copy_vblanks == 0 => {
                popup.position -= 2;
                request_scroll = true;
                if popup.position <= -24 {
                    popup.hold = 0;
                    popup.phase = Phase::Hold;
                }
            }
            Phase::Hold => {
                popup.hold += 1;
                if popup.hold > 120 {
                    popup.hold = 0;
                    popup.phase = Phase::SlideOut;
                }
                request_scroll = true;
            }
            Phase::SlideOut => {
                popup.position += 2;
                if popup.position < 0 {
                    request_scroll = true;
                } else if let Some((text, text_area)) = popup.reshow.take() {
                    // COPYWIN_GFX keeps the first window's dimensions and map.
                    popup.text = text;
                    popup.text_area = text_area;
                    popup.mapped = true;
                    // The replacement graphics still occupy the DMA queue on the next callback.
                    popup.copy_vblanks = 2;
                    popup.phase = Phase::SlideIn;
                    request_scroll = true;
                } else {
                    // The original returns before its last SetGpuReg.
                    popup.phase = Phase::Clear;
                }
            }
            Phase::Clear => {
                popup.mapped = false;
                popup.copy_vblanks = 1;
                popup.phase = Phase::Remove;
            }
            Phase::Remove if popup.copy_vblanks == 0 => {
                popup.published_scroll = 0;
                popup.queued_scroll = None;
                popup.phase = Phase::Destroy;
            }
            Phase::Destroy => {
                self.native_field_tasks.pool.destroy(id);
                return;
            }
            Phase::SlideIn | Phase::Remove => {
                if popup.phase == Phase::SlideIn {
                    request_scroll = true;
                }
            }
        }
        if request_scroll {
            let dma_lines = u16::from(self.native_field_tasks.vblank_bg_dma_lines);
            let sound_lines = self.sfx.last_sound_scanlines();
            let cb_base: u16 = if popup.copy_vblanks > 0 {
                120
            } else if self.native_field_tasks.cb1_walking && popup.reshow.is_none() {
                14
            } else if popup.reshow.is_some() {
                7
            } else if popup.from_continue {
                9
            } else {
                11
            };
            let slice_lines: u16 = if self.native_field_tasks.cb1_camera_slice { 18 } else { 0 };
            let scanline = (166 + dma_lines + sound_lines + cb_base + slice_lines) % 228;
            if (161..=225).contains(&scanline) {
                popup.published_scroll = popup.position;
                popup.queued_scroll = None;
            } else {
                popup.queued_scroll = Some(popup.position);
            }
        }
        self.native_field_tasks.map_name_popup = Some(popup);
    }
}

/// `MapNamePopupCreateWindow`'s window template (map_name_popup.c:147): bg 0,
/// tile (1, 29), 14x2 tiles — 112x16 px. Measured on the ROM's own popup
/// frame (docs/regression-m628): once settled the window's *content* sits at
/// (8, 0) — the frame's top edge is off-screen, its bottom rings land on rows
/// 16..21, and the name's pen (content y + 2) puts the first ink row at 5.
pub(super) const BANNER_WINDOW_X: i32 = 8;

pub(super) const BANNER_WINDOW_W: i32 = 112;

pub(super) const BANNER_WINDOW_H: i32 = 16;

/// MapNamePopupCreateWindow expands the original 14-tile window by five
/// tiles for ordinary floors and eight for the roof (floorNum == 127).
pub(super) fn banner_window_width(name: &str) -> i32 {
    match GameMap::floor_number(name) {
        0 => BANNER_WINDOW_W,
        127 => BANNER_WINDOW_W + 8 * 8,
        _ => BANNER_WINDOW_W + 5 * 8,
    }
}

/// Original region name plus the signed floor byte. Custom maps outside the
/// original header table retain their readable asset-name fallback.
pub(super) fn banner_text(name: &str) -> String {
    if let Some(label) = GameMap::display_name(name) {
        return label.to_owned();
    }
    // GetMapName(regionMapSectionId, 0), then MapNamePopupAppendFloorNum.
    // A room/floor suffix in the asset identifier is not a native floor byte.
    if let Some(section) = firered_data::region_map::native_section_name(name) {
        let floor = GameMap::floor_number(name);
        return match floor {
            0 => section.to_owned(),
            127 => format!("{section} ROOFTOP"),
            n if n < 0 => format!("{section} B{}F", -(n as i16)),
            n => format!("{section} {n}F"),
        };
    }

    default_banner_text(name)
}

pub(super) fn default_banner_text(name: &str) -> String {
    let name = name.strip_prefix("Johto_").unwrap_or(name);
    let clean = name.replace('_', " ");
    let cs: Vec<char> = clean.chars().collect();
    let mut out = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            let prev = cs[i - 1];
            if (prev.is_lowercase() && c.is_uppercase()) || (prev.is_alphabetic() && c.is_numeric())
            {
                out.push(' ');
            }
        }
        out.push(*c);
    }
    out.to_uppercase()
}
