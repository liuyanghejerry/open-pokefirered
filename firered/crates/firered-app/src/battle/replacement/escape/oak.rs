//! PrintOakText_OakNoRunningFromATrainer, owned by the selection controller.
//! This warning is repeatable; it is not one of the once-per-battle lessons.
use super::Battle;
use crate::battle_sendout::backgrounds::Backgrounds;
use crate::fade::FadeColor;
use crate::mail_message::MailMessage;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

#[derive(Default)]
pub(super) struct Warning {
    state: u8,
    delay: u8,
    printer: Option<MailMessage>,
    copies: u64,
    frame_drawn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    Darken,
    DrawFrame,
    Print,
    Restore,
    RemoveAndAck,
}

impl Warning {
    fn step(
        &mut self,
        message_busy: bool,
        palette_busy: bool,
        voice_busy: bool,
    ) -> Option<Request> {
        match self.state {
            0 if !message_busy => {
                self.delay = 1;
                self.state = 1;
            }
            1 => {
                self.delay = self.delay.wrapping_sub(1);
                if self.delay == 0 {
                    self.state = 2;
                    return Some(Request::Darken);
                }
            }
            2 if !palette_busy => {
                self.state = 3;
                return Some(Request::DrawFrame);
            }
            3 => {
                self.state = 4;
                return Some(Request::Print);
            }
            4 if !voice_busy => {
                self.state = 5;
                return Some(Request::Restore);
            }
            5 if !palette_busy => {
                self.state = 6;
                return Some(Request::RemoveAndAck);
            }
            _ => {}
        }
        None
    }
}

impl Battle {
    pub(in crate::battle) fn start_oak_run_warning(&mut self) {
        assert!(self.has_first_battle_tutorial());
        self.single_replacement.escape.voice = Some(Warning::default());
        // Legacy first-battle openings do not load this native window yet.
        // Adopt the original LoadBattleMenuWindowGfx resources before the
        // controller starts; all later writes use the shared VRAM/palettes.
        let owner = &mut self.native_sendout.as_mut().unwrap().owner;
        if owner.state.backgrounds.windows.is_empty() {
            owner.state.backgrounds.allocate_window_buffers();
            owner
                .state
                .backgrounds
                .adopt_post_intro_bg0(0, &mut owner.palettes)
                .expect("first-battle message resources");
        }
        owner.state.backgrounds.planes[0].show();
        owner
            .state
            .backgrounds
            .queue_static_tiles(0x30 * 32, &firered_data::text_window_native::MESSAGE_FRAME);
        let mut colors = firered_data::text_codes::WINDOW_PALETTE
            .map(|c| u16::from(c[0] >> 3) | u16::from(c[1] >> 3) << 5 | u16::from(c[2] >> 3) << 10);
        colors[6] = 0;
        owner.palettes.load(7 * 16, &colors);
        owner.state.backgrounds.planes[0].scroll = [0, 0];
    }

    /// RunControllers follows the script pass and samples the preceding
    /// printer/palette callback. Some(false) retains the actual exec flag.
    pub(in crate::battle) fn oak_run_warning_controller(&mut self) -> Option<bool> {
        let voice = self.single_replacement.escape.voice.as_mut()?;
        let owner = &mut self.native_sendout.as_mut().unwrap().owner;
        let request = voice.step(
            self.native_text
                .as_ref()
                .is_some_and(|text| !text.complete()),
            owner.palettes.active(),
            voice.printer.as_ref().is_some_and(MailMessage::active),
        );
        match request {
            Some(Request::Darken) => {
                owner
                    .palettes
                    .begin_normal(0xffffff7e, 4, 0, 8, FadeColor::Black);
            }
            Some(Request::DrawFrame) => {
                frame(&mut owner.state.backgrounds, true);
                voice.frame_drawn = true;
            }
            Some(Request::Print) => {
                voice.printer = Some(
                    MailMessage::oak(
                        include_bytes!(
                            "../../../../../../assets/battle_native_text/oak_no_running.bin"
                        )
                        .to_vec(),
                        self.text_speed,
                    )
                    .expect("original OAK RUN warning"),
                );
                owner.state.backgrounds.put_window_map(24);
                owner.state.backgrounds.queue_anim_map(0, 0x800);
            }
            Some(Request::Restore) => {
                owner
                    .palettes
                    .begin_normal(0xffffff7e, 4, 8, 0, FadeColor::Black);
            }
            Some(Request::RemoveAndAck) => {
                frame(&mut owner.state.backgrounds, false);
                return Some(true);
            }
            None => {}
        }
        Some(false)
    }

    pub(in crate::battle) fn oak_run_warning_printer(
        &mut self,
        input: &InputState,
        se_playing: bool,
    ) {
        let Some(voice) = self.single_replacement.escape.voice.as_mut() else {
            return;
        };
        let Some(printer) = voice.printer.as_mut() else {
            return;
        };
        printer
            .run(input, se_playing)
            .expect("original OAK printer controls");
        self.native_text_audio.extend(printer.take_sounds());
        let bg = &mut self
            .native_sendout
            .as_mut()
            .unwrap()
            .owner
            .state
            .backgrounds;
        bg.windows[24].sync_printer(printer.cpu_window());
        if printer.copy_count() != voice.copies {
            voice.copies = printer.copy_count();
            bg.queue_window_tiles(24);
        }
    }

    pub(in crate::battle) fn finish_oak_run_warning(&mut self) {
        self.single_replacement.escape.voice = None;
    }

    pub(in crate::battle) fn has_oak_run_warning(&self) -> bool {
        self.single_replacement.escape.voice.is_some()
    }

    pub(in crate::battle) fn draw_oak_run_warning(&self, fb: &mut FrameBuffer) {
        if !self
            .single_replacement
            .escape
            .voice
            .as_ref()
            .is_some_and(|v| v.frame_drawn)
        {
            return;
        }
        let owner = &self.native_sendout.as_ref().unwrap().owner;
        // Consume only published native VRAM and palette data. The border
        // precedes the text by one controller frame; removal is also queued.
        for y in 112..160 {
            for x in 0..240 {
                if let Some((_, index)) = owner.state.backgrounds.pixel(0, x, y) {
                    let rgb = owner.palettes.rgb(index);
                    fb.set_pixel(x as u32, y as u32, Rgba::rgb(rgb[0], rgb[1], rgb[2]));
                }
            }
        }
    }

    pub(crate) fn oak_run_warning_debug(&self) -> Option<serde_json::Value> {
        self.single_replacement.escape.voice.as_ref().map(|v| {
            serde_json::json!({
                "state":v.state,"delay":v.delay,"frame":v.frame_drawn,
                "printer":v.printer.as_ref().map(MailMessage::battle_projection)
            })
        })
    }
}

/// The exact BG0 writes of BtlCtrl_{Draw,Remove}VoiceoverMessageFrame.
fn frame(bg: &mut Backgrounds, show: bool) {
    for row in 0..6 {
        for x in 0..30 {
            let column = match x {
                0 => 0,
                1 => 1,
                28 => 3,
                29 => 4,
                _ => 2,
            };
            let tile = if show {
                let source_row = row.min(5 - row);
                let ids = [
                    [0x30, 0x31, 0x32, 0x33, 0x34],
                    [0x35, 0x36, 0, 0x38, 0x39],
                    [0x3a, 0x3b, 0, 0x3c, 0x3d],
                ];
                let tile = ids[source_row][column];
                if tile == 0 {
                    continue;
                }
                0x7000 | tile | if row >= 3 { 0x800 } else { 0 }
            } else {
                let base = if row == 0 {
                    3
                } else if row == 5 {
                    13
                } else {
                    8
                };
                base + column as u16
            };
            bg.planes[0].cpu_map[(14 + row) * 32 + x] = tile;
        }
    }
    bg.queue_anim_map(0, 0x800);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oak_warning_controller_and_window_map_match_original_c() {
        let mut warning = Warning::default();
        let mut bg = Backgrounds::default();
        for line in include_str!("../../../../tests/fixtures/escape_ending/oak.csv").lines() {
            let row: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
            if row[1] == 0 {
                warning = Warning::default();
                bg = Backgrounds::default();
                bg.allocate_window_buffers();
            }
            let request = warning.step(row[2] != 0, row[3] != 0, row[4] != 0);
            let event = match request {
                Some(Request::Darken) => 1,
                Some(Request::DrawFrame) => {
                    frame(&mut bg, true);
                    2
                }
                Some(Request::Print) => {
                    bg.put_window_map(24);
                    4
                }
                Some(Request::Restore) => 8,
                Some(Request::RemoveAndAck) => {
                    frame(&mut bg, false);
                    48
                }
                None => 0,
            };
            let hash = bg.planes[0].cpu_map.iter().fold(2166136261u32, |h, &word| {
                (h ^ u32::from(word)).wrapping_mul(16777619)
            });
            assert_eq!(event, row[7], "{line}");
            let state = if event == 48 {
                0
            } else {
                u32::from(warning.state)
            };
            assert_eq!(
                [state, u32::from(warning.delay), event, hash],
                row[5..],
                "{line}"
            );
        }
    }
}
