use super::super::*;
use crate::mail_message::{Error, MailMessage, TextFlags};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum Route {
    Center,
    Home,
    Authored,
}

/// Task_RushInjuredPokemonToCenter's window and its own text printer.
/// `text` is a diagnostic projection; only the encoded stream draws the window.
pub struct RecoveryText {
    pub frame: u32,
    pub text: String,
    pub(super) route: Route,
    state: u8,
    raw: Vec<u8>,
    printer: Option<MailMessage>,
}

pub(super) enum Progress {
    Continue,
    Registered,
    TurnNorth,
    Fade,
}

impl RecoveryText {
    pub(super) fn new(route: Route, text: String, raw: Vec<u8>) -> Self {
        Self {
            frame: 0,
            text,
            route,
            state: 0,
            raw,
            printer: None,
        }
    }

    pub(super) fn tick(
        &mut self,
        input: &InputState,
        flags: TextFlags,
        playback: bool,
        se_playing: bool,
    ) -> Result<Progress, Error> {
        self.frame += 1;
        match self.state {
            0 => {
                // AddWindow/Fill/Put/Copy: the initially transparent window
                // is empty for this pass, before printer registration.
                self.state = if self.route == Route::Home { 4 } else { 1 };
            }
            1 | 4 => {
                if let Some(printer) = &mut self.printer {
                    if printer.run(input, se_playing)? {
                        self.state += 1;
                        return Ok(Progress::TurnNorth);
                    }
                } else {
                    let mut printer = MailMessage::whiteout(self.raw.clone())?;
                    printer.inherited_flags(
                        TextFlags {
                            can_ab_speed_up: false,
                            ..flags
                        },
                        playback,
                    );
                    self.printer = Some(printer);
                    return Ok(Progress::Registered);
                }
            }
            2 | 5 => return Ok(Progress::Fade),
            _ => unreachable!("whiteout text task state"),
        }
        Ok(Progress::Continue)
    }

    pub(in crate::game) fn vblank(&mut self) {
        if let Some(printer) = &mut self.printer {
            printer.vblank();
        }
    }

    pub(in crate::game) fn draw(&self, fb: &mut FrameBuffer) {
        let Some(window) = self.printer.as_ref().and_then(MailMessage::visible) else {
            return;
        };
        for y in 0..window.height() {
            for x in 0..window.width() {
                let index = usize::from(window.at(x, y));
                if index != 0 {
                    let rgb = firered_data::text_codes::WINDOW_PALETTE[index];
                    fb.set_pixel(x as u32, (40 + y) as u32, Rgba::rgb(rgb[0], rgb[1], rgb[2]));
                }
            }
        }
    }

    pub(in crate::game) fn debug(&self) -> serde_json::Value {
        serde_json::json!({ "frame": self.frame, "text": self.text,
            "task_state": self.state, "route": format!("{:?}", self.route),
            "printer": self.printer.as_ref().map(MailMessage::debug_snapshot) })
    }

    pub(super) fn take_sounds(&mut self) -> Vec<crate::mail_message::Sound> {
        self.printer
            .as_mut()
            .map(MailMessage::take_sounds)
            .unwrap_or_default()
    }
}
