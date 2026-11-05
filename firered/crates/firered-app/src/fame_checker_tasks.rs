//! Native Fame Checker task primitives. The screen host runs text printers
//! before Flavor input, and RunTasks before sprite callbacks, as in the ROM.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InfoBox {
    pub viewing: bool,
    pub active: bool,
    pub stage: i16,
    pub timer: i16,
    pub target: i16,
}
impl InfoBox {
    /// HandleFlavorTextModeSwitch: reverse an active animation by restarting
    /// its existing task; repeated requests for the same state do nothing.
    pub fn request(&mut self, viewing: bool) {
        if self.viewing != viewing {
            self.viewing = viewing;
            self.active = true;
            self.stage = 0;
            self.timer = 4;
            self.target = if viewing { 1 } else { 4 };
        }
    }
    /// One Task_FCOpenOrCloseInfoBox callback; returned state queues BG1 copy.
    pub fn step(&mut self) -> Option<i16> {
        if !self.active {
            return None;
        }
        self.timer -= 1;
        if self.timer != 0 {
            return None;
        }
        if self.stage == 0 {
            self.timer = 4;
            self.stage = 1;
            Some(0)
        } else {
            self.active = false;
            Some(self.target)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Slide {
    pub x: i16,
    pub state: i16,
}
impl Slide {
    pub fn entering() -> Self {
        Self { x: 240, state: 1 }
    }
    pub fn exit(&mut self) {
        self.state = 2;
        self.x += 10;
    }
    /// SpriteCB_FCSpinningPokeball, shared by the portrait and the ball.
    /// Strict comparisons preserve the extra terminal callback at both ends.
    pub fn animate(&mut self) {
        match self.state {
            1 if self.x - 10 < 0 => {
                self.x = 0;
                self.state = 0;
            }
            1 => self.x -= 10,
            2 if self.x > 240 => {
                self.x = 240;
                self.state = 0;
            }
            2 => self.x += 10,
            _ => (),
        }
    }
}

pub(super) const A: u16 = 1;
pub(super) const B: u16 = 2;
pub(super) const RIGHT: u16 = 16;
pub(super) const LEFT: u16 = 32;
pub(super) const UP: u16 = 64;
pub(super) const DOWN: u16 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FlavorEffect {
    Print(u8),
    Sound(u16),
    SetAllIconsNormal,
    WipeMessage,
    DestroyCursor,
    CloseInfo,
    ListCursorActive,
    HelpMain,
    CreateArrows,
    EmptyText,
    ReturnTop,
    MoveCursor(i16, i16),
    SetAllIconsBlend,
    ClearMessage,
    SelectIcon(u8),
    OpenInfo(u8),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Flavor {
    pub slot: u8,
}
impl Flavor {
    /// Runs after RunTextPrinters. `printer_active` must reflect that callback,
    /// not the previous frame. A-read is independent of B/directional input.
    pub fn input(
        &mut self,
        keys: u16,
        printer_active: bool,
        known: u8,
        info_open: bool,
    ) -> Vec<FlavorEffect> {
        use FlavorEffect::*;
        let mut effects = Vec::new();
        if keys & A != 0 && !printer_active && known & (1 << self.slot) != 0 {
            effects.push(Print(self.slot));
        }
        if keys & B != 0 {
            effects.extend([Sound(5), SetAllIconsNormal, WipeMessage, DestroyCursor]);
            if info_open {
                effects.push(CloseInfo);
            }
            effects.extend([
                ListCursorActive,
                HelpMain,
                CreateArrows,
                EmptyText,
                ReturnTop,
            ]);
            return effects;
        }
        let old = self.slot;
        if keys & (UP | DOWN) != 0 {
            self.slot = if old >= 3 { old - 3 } else { old + 3 };
        } else if keys & LEFT != 0 {
            self.slot = if old % 3 == 0 { old + 2 } else { old - 1 };
        } else if keys & RIGHT != 0 {
            self.slot = if old % 3 == 2 { old - 2 } else { old + 1 };
        } else {
            return effects;
        }
        let dx = (i16::from(self.slot % 3) - i16::from(old % 3)) * 47;
        let dy = (i16::from(self.slot / 3) - i16::from(old / 3)) * 27;
        effects.extend([
            Sound(187),
            MoveCursor(dx, dy),
            SetAllIconsBlend,
            ClearMessage,
            EmptyText,
            SelectIcon(self.slot),
        ]);
        if known & (1 << self.slot) != 0 {
            effects.extend([Print(self.slot), OpenInfo(self.slot)]);
        } else if info_open {
            effects.push(CloseInfo);
        }
        effects
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digest(mut h: u64, value: i16) -> u64 {
        for b in value.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
        h
    }
    #[test]
    fn fame_info_task_matches_original_restarts_and_terminal_callbacks() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/task-cases.json"
        ))
        .unwrap();
        let mut hash = 0xcbf29ce484222325;
        // Every 10-frame request/no-request schedule, including mid-animation reversal.
        for schedule in 0..59049u32 {
            let mut code = schedule;
            let mut info = InfoBox::default();
            for _ in 0..20 {
                let request = code % 3;
                code /= 3;
                if request != 0 {
                    info.request(request == 1);
                }
                let tile = info.step().unwrap_or(-1);
                for v in [
                    i16::from(info.viewing),
                    i16::from(info.active),
                    info.stage,
                    info.timer,
                    info.target,
                    tile,
                ] {
                    hash = digest(hash, v);
                }
            }
        }
        assert_eq!(format!("{hash:016x}"), oracle["info_digest"]);
    }
    #[test]
    fn fame_sprite_slide_matches_original_including_extra_end_frames() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/task-cases.json"
        ))
        .unwrap();
        let mut hash = 0xcbf29ce484222325;
        for state in 0..=3 {
            for x in -20..=270 {
                let mut slide = Slide { x, state };
                for _ in 0..32 {
                    slide.animate();
                    hash = digest(hash, slide.x);
                    hash = digest(hash, slide.state);
                }
            }
        }
        assert_eq!(format!("{hash:016x}"), oracle["slide_digest"]);
        let mut slide = Slide::entering();
        for _ in 0..24 {
            slide.animate();
        }
        assert_eq!(slide, Slide { x: 0, state: 1 });
        slide.animate();
        assert_eq!(slide.state, 0);
        slide.exit();
        for _ in 0..24 {
            slide.animate();
        }
        assert_eq!(slide, Slide { x: 250, state: 2 });
        slide.animate();
        assert_eq!(slide, Slide { x: 240, state: 0 });
    }
    #[test]
    fn fame_flavor_task_matches_all_original_key_and_unlock_combinations() {
        use FlavorEffect::*;
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/flavor-cases.json"
        ))
        .unwrap();
        let mut hash = 0xcbf29ce484222325;
        for slot in 0..6 {
            for known in 0..64 {
                for mask in 0..64 {
                    for busy in [false, true] {
                        for info in [false, true] {
                            let keys = [A, B, RIGHT, LEFT, UP, DOWN]
                                .into_iter()
                                .enumerate()
                                .filter(|(i, _)| mask & (1 << i) != 0)
                                .fold(0, |keys, (_, key)| keys | key);
                            let mut flavor = Flavor { slot };
                            let mut rows: Vec<[i16; 3]> = Vec::new();
                            let mut x = 114 + i16::from(slot % 3) * 47;
                            let mut y = 34 + i16::from(slot / 3) * 27;
                            let (mut destroy, mut top, mut info_state) =
                                (false, false, if info { 1 } else { 255 });
                            for effect in flavor.input(keys, busy, known, info) {
                                match effect {
                                    Print(s) => rows.push([1, i16::from(s), 0]),
                                    Sound(s) => rows.push([2, s as i16, 0]),
                                    SetAllIconsNormal => rows.extend((0..6).map(|i| [3, i, 0])),
                                    SetAllIconsBlend => rows.extend((0..6).map(|i| [3, i, 1])),
                                    SelectIcon(s) => rows.push([3, i16::from(s), 0]),
                                    WipeMessage => rows.push([4, 0, 0]),
                                    CloseInfo => {
                                        rows.push([5, 0, 0]);
                                        info_state = 255;
                                    }
                                    ListCursorActive => rows.push([6, 1, 0]),
                                    HelpMain => rows.push([7, 0, 0]),
                                    CreateArrows => rows.push([8, 0, 0]),
                                    EmptyText => rows.push([9, 0, 0]),
                                    ClearMessage => rows.push([10, 0, 0]),
                                    OpenInfo(s) => {
                                        rows.push([11, i16::from(s), 0]);
                                        info_state = 1;
                                    }
                                    DestroyCursor => destroy = true,
                                    ReturnTop => top = true,
                                    MoveCursor(dx, dy) => {
                                        x += dx;
                                        y += dy;
                                    }
                                }
                            }
                            hash = digest(hash, rows.len() as i16);
                            for row in rows {
                                for value in row {
                                    hash = digest(hash, value);
                                }
                            }
                            for value in [
                                i16::from(flavor.slot),
                                x,
                                y,
                                i16::from(destroy),
                                i16::from(top),
                                info_state,
                            ] {
                                hash = digest(hash, value);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(format!("{hash:016x}"), oracle["digest"]);
    }
}
