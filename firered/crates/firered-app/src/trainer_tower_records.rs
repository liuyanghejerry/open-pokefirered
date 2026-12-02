//! The reachable lobby sign's `PrintTrainerTowerRecords` screen. This is a
//! separate full-screen BG from the unused `ShowResultsBoard` field window.
//! Layout: src/battle_records.c and src/trainer_tower.c in the native game.

use crate::fade::{FadeColor, PaletteFade};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    None,
    Select,
    ReloadField,
    BeginFieldFade,
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Setup(u8),
    FadeIn,
    Input,
    BeginFadeOut,
    FadeOut,
    Return(u8),
    FieldFade,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Content {
    Tower,
    Link {
        player_name: String,
        total_wins: u32,
        total_losses: u32,
        total_draws: u32,
        entries: [firered_data::save::LinkBattleRecord; 5],
    },
}

pub(crate) struct Screen {
    pub(crate) records: [u32; 4],
    pub(crate) content: Content,
    phase: Phase,
    fade: Option<PaletteFade>,
}

impl Screen {
    pub(crate) fn new(records: [u32; 4]) -> Self {
        Self {
            records,
            content: Content::Tower,
            phase: Phase::Setup(0),
            fade: None,
        }
    }

    pub(crate) fn new_link(
        player_name: String,
        total_wins: u32,
        total_losses: u32,
        total_draws: u32,
        entries: [firered_data::save::LinkBattleRecord; 5],
    ) -> Self {
        Self {
            records: [0; 4],
            content: Content::Link {
                player_name,
                total_wins,
                total_losses,
                total_draws,
                entries,
            },
            phase: Phase::Setup(0),
            fade: None,
        }
    }

    pub(crate) fn input_ready(&self) -> bool {
        self.phase == Phase::Input
    }

    pub(crate) fn phase_name(&self) -> String {
        format!("{:?}", self.phase)
    }

    /// One callback: task function changes do not run their successor until
    /// the next frame. RunTasks observes active before UpdatePaletteFade.
    pub(crate) fn tick(&mut self, input: &InputState) -> Event {
        let mut event = Event::None;
        let mut update_fade = false;
        match self.phase {
            Phase::Setup(stage) => {
                if stage == 6 {
                    self.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
                }
                self.phase = if stage == 7 {
                    Phase::FadeIn
                } else {
                    Phase::Setup(stage + 1)
                };
            }
            Phase::FadeIn => {
                if !self.fade.as_ref().unwrap().active() {
                    self.phase = Phase::Input;
                }
                update_fade = true;
            }
            Phase::Input => {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.phase = Phase::BeginFadeOut;
                    event = Event::Select;
                }
                update_fade = true;
            }
            Phase::BeginFadeOut => {
                self.fade = Some(PaletteFade::begin(0, 0, 16, FadeColor::Black, false));
                self.phase = Phase::FadeOut;
                update_fade = true;
            }
            Phase::FadeOut => {
                if !self.fade.as_ref().unwrap().active() {
                    self.phase = Phase::Return(0);
                }
                update_fade = true;
            }
            Phase::Return(stage) => {
                // ReturnToFieldLocal: resume/reload, empty frame, graphics,
                // field callback (music/fade), then switch to CB2_Overworld.
                if stage == 0 {
                    event = Event::ReloadField;
                }
                if stage == 3 {
                    self.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
                    event = Event::BeginFieldFade;
                }
                self.phase = if stage == 4 {
                    Phase::FieldFade
                } else {
                    Phase::Return(stage + 1)
                };
            }
            Phase::FieldFade => {
                if !self.fade.as_ref().unwrap().active() {
                    self.phase = Phase::Done;
                    event = Event::Finished;
                }
                update_fade = true;
            }
            Phase::Done => event = Event::Finished,
        }
        if update_fade {
            self.fade.as_mut().unwrap().tick();
        }
        event
    }

    pub(crate) fn draws_field(&self) -> bool {
        matches!(self.phase, Phase::FieldFade | Phase::Done)
    }
    pub(crate) fn field_coefficient(&self) -> u8 {
        self.fade.as_ref().map_or(16, PaletteFade::bg_coeff)
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        if matches!(self.phase, Phase::Setup(_) | Phase::Return(_)) {
            fb.clear(Rgba::BLACK);
            return;
        }
        match &self.content {
            Content::Tower => draw(fb, &self.records),
            Content::Link {
                player_name,
                total_wins,
                total_losses,
                total_draws,
                entries,
            } => draw_link(
                fb,
                player_name,
                *total_wins,
                *total_losses,
                *total_draws,
                entries,
            ),
        }
        let coeff = self.field_coefficient();
        for px in fb.data.chunks_exact_mut(4) {
            for c in &mut px[..3] {
                *c = crate::fade::blend5(*c, 0, coeff);
            }
        }
    }
}

const TILES: &[u8; 192] = include_bytes!("../../../assets/battle_records/tiles.4bpp");
const PALETTE: &[u8; 32] = include_bytes!("../../../assets/battle_records/palette.gbapal");
const TEXT_PALETTE: &[u8; 32] =
    include_bytes!("../../../assets/battle_records/text_palette.gbapal");
const TILEMAP: &[u8; 2048] = include_bytes!("../../../assets/battle_records/tilemap.bin");

fn rgb555(bytes: &[u8], index: usize) -> Rgba {
    let color = u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
    let expand = |v: u16| ((v << 3) | (v >> 2)) as u8;
    Rgba::rgb(
        expand(color & 31),
        expand((color >> 5) & 31),
        expand((color >> 10) & 31),
    )
}

/// Native PRINT_TOWER_TIME + gText_XMinYZSec. Minutes and seconds are
/// STR_CONV_MODE_RIGHT_ALIGN, two characters; hundredths are leading zeros.
pub fn format_time(frames: u32) -> String {
    format!(
        "{:>2}MIN. {:>2}.{:02}SEC.",
        frames / 3600,
        (frames / 60) % 60,
        (frames % 60) * 168 / 100
    )
}

fn draw_bg3(fb: &mut FrameBuffer) {
    for y in 0..160usize {
        for x in 0..240usize {
            let offset = ((y / 8) * 32 + x / 8) * 2;
            let entry = u16::from_le_bytes([TILEMAP[offset], TILEMAP[offset + 1]]);
            let tx = if entry & 0x400 != 0 { 7 - x % 8 } else { x % 8 };
            let ty = if entry & 0x800 != 0 { 7 - y % 8 } else { y % 8 };
            let pixel = TILES[(entry as usize & 0x3ff) * 32 + ty * 4 + tx / 2];
            let index = if tx % 2 == 0 { pixel & 15 } else { pixel >> 4 };
            fb.set_pixel(x as u32, y as u32, rgb555(PALETTE, index as usize));
        }
    }
}

/// Draw BG3 with its exact 32x32 tilemap, then the transparent BG0 window.
/// `records` are the four saved unencrypted counters, in challenge-type order.
/// ResetTrainerTowerResults initializes absent records to MAX_TIME, not dashes.
pub fn draw(fb: &mut FrameBuffer, records: &[u32; 4]) {
    draw_bg3(fb);
    // Window 0 starts at tile (2,1). Its palette is GetTextWindowPalette(0),
    // regardless of the player's selected frame. Background index 0 is
    // transparent; no generic panel or FillWindowPixelBuffer(1) goes here.
    let ink = rgb555(TEXT_PALETTE, 2);
    let shadow = rgb555(TEXT_PALETTE, 3);
    let mut text = |x, y, s: &str| {
        crate::battle::draw_text_shadow_ls(fb, 16 + x, 8 + y, s, ink, shadow, 1);
    };
    text(74, 0, "TIME BOARD");
    for (i, name) in ["SINGLE", "DOUBLE", "KNOCKOUT", "MIXED"].iter().enumerate() {
        text(24, 36 + 20 * i as i32, name);
        text(96, 36 + 20 * i as i32, &format_time(records[i]));
    }
}

pub fn format_total_record_line(wins: u32, losses: u32, draws: u32) -> String {
    format!(
        "TOTAL RECORD W:{:<4} L:{:<4} D:{:<4}",
        wins.min(9999),
        losses.min(9999),
        draws.min(9999)
    )
}

/// `PrintBattleRecords` (`src/battle_records.c:452-555`): renders `{PLAYER}'s BATTLE RESULTS`,
/// `TOTAL RECORD W:{w:<4} L:{l:<4} D:{d:<4}`, `WIN` / `LOSE` / `DRAW` headers, and 5 opponent rows.
pub fn draw_link(
    fb: &mut FrameBuffer,
    player_name: &str,
    total_wins: u32,
    total_losses: u32,
    total_draws: u32,
    entries: &[firered_data::save::LinkBattleRecord; 5],
) {
    draw_bg3(fb);
    let ink = rgb555(TEXT_PALETTE, 2);
    let shadow = rgb555(TEXT_PALETTE, 3);
    let mut text = |x, y, s: &str| {
        crate::battle::draw_text_shadow_ls(fb, 16 + x, 8 + y, s, ink, shadow, 0);
    };
    let pname = if player_name.is_empty() { "RED" } else { player_name };
    let title = format!("{pname}'s BATTLE RESULTS");
    let title_w: i32 = firered_data::font::LatinFont::expand_codes(&title)
        .iter()
        .map(|&c| firered_data::font::LatinFont::width(c) as i32)
        .sum();
    let left = (0xD0 - title_w).max(0) / 2;
    text(left, 4, &title);
    text(
        12,
        24,
        &format_total_record_line(total_wins, total_losses, total_draws),
    );
    text(0x54, 0x30, "WIN");
    text(0x84, 0x30, "LOSE");
    text(0xB4, 0x30, "DRAW");
    for (i, rec) in entries.iter().enumerate() {
        let y = 0x3D + 14 * (i as i32);
        if rec.wins == 0 && rec.losses == 0 && rec.draws == 0 {
            text(0, y, "-------");
            text(0x54, y, "----");
            text(0x84, y, "----");
            text(0xB4, y, "----");
        } else {
            let shown_name: String = rec.name.chars().take(7).collect();
            text(0, y, &shown_name);
            text(0x54, y, &format!("{:>4}", rec.wins.min(9999)));
            text(0x84, y, &format!("{:>4}", rec.losses.min(9999)));
            text(0xB4, y, &format!("{:>4}", rec.draws.min(9999)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    #[test]
    fn native_timer_strings_preserve_space_alignment_and_frame_hundredths() {
        assert_eq!(format_time(0), " 0MIN.  0.00SEC.");
        assert_eq!(format_time(59), " 0MIN.  0.99SEC.");
        assert_eq!(format_time(3810), " 1MIN.  3.50SEC.");
        assert_eq!(
            format_time(firered_data::trainer_tower::MAX_TIME),
            "59MIN. 59.99SEC."
        );
    }

    #[test]
    fn native_background_and_four_record_rows_render() {
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let records = [firered_data::trainer_tower::MAX_TIME; 4];
        draw(&mut fb, &records);
        // The upper-left screen entry is tile 1 (solid palette index 1).
        assert_eq!(&fb.data[..4], &[74, 74, 74, 255]);
        // Each time row is printed with the same two text colors, inside the
        // 216x144 transparent window, at the native baseline.
        let ink = [99, 99, 99];
        for y in [44, 64, 84, 104] {
            let count = (y..y + 16)
                .flat_map(|yy| (112..232).map(move |x| (yy, x)))
                .filter(|(yy, x)| {
                    let at = (yy * 240 + x) * 4;
                    fb.data[at..at + 3] == ink
                })
                .count();
            assert!(count > 100, "missing time at y={y}");
        }
        if let Ok(path) = std::env::var("FIRERED_TOWER_RECORDS_RGBA") {
            std::fs::write(path, &fb.data).unwrap();
        }
    }

    #[test]
    fn link_battle_records_screen_formats_totals_and_renders_empty_and_populated_rows() {
        assert_eq!(
            format_total_record_line(12, 3, 1),
            "TOTAL RECORD W:12   L:3    D:1   "
        );
        assert_eq!(
            format_total_record_line(12345, 9999, 0),
            "TOTAL RECORD W:9999 L:9999 D:0   "
        );
        let mut fb_empty = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let empty: [firered_data::save::LinkBattleRecord; 5] = Default::default();
        draw_link(&mut fb_empty, "RED", 0, 0, 0, &empty);

        let mut fb_pop = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let mut recs: [firered_data::save::LinkBattleRecord; 5] = Default::default();
        recs[0] = firered_data::save::LinkBattleRecord {
            name: "BLUE".into(),
            trainer_id: 1001,
            wins: 14,
            losses: 2,
            draws: 1,
            language: 2,
        };
        draw_link(&mut fb_pop, "RED", 14, 2, 1, &recs);
        assert_ne!(
            fb_empty.data, fb_pop.data,
            "populated link battle records must change rendered pixels"
        );
    }
}
