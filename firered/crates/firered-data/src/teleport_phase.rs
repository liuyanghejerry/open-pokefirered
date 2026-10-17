//! Original TELEPORT scalar phases and arrival initialization. Does not run weather,
//! music, map loading, ObjectEventTurn animations, or the natural scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseState {
    pub data: [i16; 16],
    pub direction: u8,
    pub y: i16,
    pub y2: i16,
    pub priority: u8,
    pub subsprite: u8,
    pub ground_move: bool,
    pub active: bool,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Signals {
    pub rise_sound: bool,
    pub fade_out: bool,
    pub restored_ground: bool,
    pub finish: bool,
    /// Clear ObjectEvent.invisible when the weather gate opens.
    pub show_player: bool,
}
impl PhaseState {
    pub fn departure(direction: u8, subsprite: u8, y: i16) -> Self {
        assert!((1..=4).contains(&direction));
        assert!(subsprite <= 3);
        let mut data = [0; 16];
        data[0] = 1;
        data[15] = i16::from(direction);
        Self {
            data,
            direction,
            y,
            y2: 0,
            priority: 2,
            subsprite,
            ground_move: false,
            active: true,
        }
    }
    /// Inputs represent the state after TeleportInFieldEffectTask1. Native
    /// task[14] stores subspriteMode, not the original facing in task[15].
    pub fn arrival(direction: u8, subsprite: u8, y: i16, y2: i16) -> Self {
        let mut s = Self::departure(direction, subsprite, y);
        s.y2 = y2;
        s.data[1] = 8;
        s.data[2] = 1;
        s.data[14] = i16::from(subsprite);
        s
    }
    /// Fresh arrival task. Preserve the recreated Sprite's y2 while waiting.
    pub fn arrival_waiting(direction: u8, subsprite: u8, y: i16, y2: i16) -> Self {
        let mut state = Self::departure(direction, subsprite, y);
        state.data = [0; 16];
        state.y2 = y2;
        state
    }
    /// TeleportInFieldEffectTask1 uses weather palette state, independently
    /// of gPaletteFade.active. corner_y is signed Sprite.centerToCornerVecY;
    /// camera_offset_y is gSpriteCoordOffsetY. Base Sprite y stays unchanged.
    pub fn step_arrival_initialization(
        &mut self,
        weather_palette_state: u8,
        corner_y: i8,
        camera_offset_y: i16,
    ) -> Signals {
        if self.data[0] != 0 || weather_palette_state == 1 {
            return Signals::default();
        }
        self.y2 = self.y.wrapping_sub(i16::from(corner_y))
            .wrapping_add(camera_offset_y).wrapping_neg();
        self.data[0] = 1;
        self.data[1] = 8;
        self.data[2] = 1;
        self.data[14] = i16::from(self.subsprite);
        self.data[15] = i16::from(self.direction);
        Signals { rise_sound: true, show_player: true, ..Signals::default() }
    }
    fn turn(&mut self) {
        self.direction = [1, 3, 4, 2, 1][usize::from(self.direction)];
    }
    pub fn step_departure(&mut self) -> Signals {
        let mut out = Signals::default();
        match self.data[0] {
            1 => {
                if self.data[1] == 0 || {
                    self.data[1] = self.data[1].wrapping_sub(1);
                    self.data[1] == 0
                } {
                    self.turn();
                    self.data[1] = 8;
                    self.data[2] = self.data[2].wrapping_add(1);
                }
                if self.data[2] > 7 && self.data[15] == i16::from(self.direction) {
                    self.data[0] = self.data[0].wrapping_add(1);
                    self.data[1] = 4;
                    self.data[2] = 8;
                    self.data[3] = 1;
                    out.rise_sound = true;
                }
            }
            2 => {
                self.data[1] = self.data[1].wrapping_sub(1);
                if self.data[1] <= 0 {
                    self.data[1] = 4;
                    self.turn();
                }
                self.y = self.y.wrapping_sub(self.data[3]);
                self.data[4] = self.data[4].wrapping_add(self.data[3]);
                self.data[2] = self.data[2].wrapping_sub(1);
                if self.data[2] <= 0 {
                    self.data[2] = 4;
                    if self.data[3] < 8 {
                        self.data[3] = self.data[3].wrapping_mul(2);
                    }
                }
                if self.data[4] > 8 {
                    self.priority = 1;
                    if self.subsprite != 0 {
                        self.subsprite = 2;
                    }
                }
                if self.data[4] >= 0xa8 {
                    self.data[0] = self.data[0].wrapping_add(1);
                    out.fade_out = true;
                }
            }
            _ => {}
        }
        out
    }
    pub fn step_arrival(&mut self) -> Signals {
        let mut out = Signals::default();
        if !self.active {
            return out;
        }
        match self.data[0] {
            1 => {
                self.y2 = self.y2.wrapping_add(self.data[1]);
                if self.y2 >= -8 {
                    if self.data[13] == 0 {
                        self.data[13] = 1;
                        self.ground_move = true;
                        self.subsprite = self.data[14] as u8;
                        out.restored_ground = true;
                    }
                } else {
                    self.priority = 1;
                    if self.subsprite != 0 {
                        self.subsprite = 2;
                    }
                }
                if self.y2 >= -0x30 && self.data[1] > 1 && self.y2 & 1 == 0 {
                    self.data[1] = self.data[1].wrapping_sub(1);
                }
                self.data[2] = self.data[2].wrapping_sub(1);
                if self.data[2] == 0 {
                    self.data[2] = 4;
                    self.turn();
                }
                if self.y2 >= 0 {
                    self.y2 = 0;
                    self.data[0] = self.data[0].wrapping_add(1);
                    self.data[1] = 1;
                    self.data[2] = 0;
                }
            }
            2 => {
                self.data[1] = self.data[1].wrapping_sub(1);
                if self.data[1] == 0 {
                    self.turn();
                    self.data[1] = 8;
                    self.data[2] = self.data[2].wrapping_add(1);
                    // Preserve original BPRE task[14] comparison, even when
                    // mode0 never finishes. Do not replace it with task[15].
                    if self.data[2] > 4 && self.data[14] == i16::from(self.direction) {
                        self.active = false;
                        out.finish = true;
                    }
                }
            }
            _ => {}
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_cpu_arrival_initialization_and_weather_gate_match() {
        let mut count = 0;
        for line in include_str!("../../../docs/regression-teleport-phase-rom/initialization.csv")
            .lines().skip(1)
        {
            let r: Vec<&str> = line.split(',').collect();
            let v: Vec<i32> = r[..9].iter().map(|x| x.parse().unwrap()).collect();
            let mut state = PhaseState::arrival_waiting(v[1] as u8, v[2] as u8, v[3] as i16, 37);
            let signals = state.step_arrival_initialization(v[0] as u8, v[4] as i8, v[5] as i16);
            assert_eq!(signals.show_player, v[6] != 0, "{line}");
            assert_eq!(signals.rise_sound, signals.show_player, "{line}");
            assert_eq!(state.y2, v[7] as i16, "{line}");
            assert_eq!(!signals.show_player, v[8] != 0, "{line}");
            let expected: Vec<u8> = r[9].as_bytes().chunks(2)
                .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap()).collect();
            let bytes: Vec<u8> = state.data.into_iter().flat_map(i16::to_le_bytes).collect();
            assert_eq!(bytes, expected, "{line}");
            assert_eq!(state.y, v[3] as i16, "base y must not change");
            count += 1;
        }
        assert_eq!(count, 764);
    }
    #[test]
    fn arrival_wait_keeps_hidden_then_initializes_once() {
        let mut state = PhaseState::arrival_waiting(2, 1, 64, 37);
        let original = state;
        for _ in 0..120 {
            assert_eq!(state.step_arrival_initialization(1, -16, 0), Signals::default());
            assert_eq!(state, original);
        }
        let signal = state.step_arrival_initialization(0, -16, 0);
        assert!(signal.show_player && signal.rise_sound);
        assert_eq!(state.y2, -80);
        let initialized = state;
        assert_eq!(state.step_arrival_initialization(0, -32, 200), Signals::default());
        assert_eq!(state, initialized);
        state.step_arrival();
        assert_eq!(state.y2, -72);
    }
    #[test]
    fn all_original_cpu_teleport_task_scalar_records_match() {
        let mut last = None;
        let mut state = PhaseState::departure(1, 0, 64);
        let mut count = 0;
        for line in include_str!("../../../docs/regression-teleport-phase-rom/trace.csv")
            .lines()
            .skip(1)
        {
            let r: Vec<&str> = line.split(',').collect();
            let v: Vec<i32> = r[..12].iter().map(|x| x.parse().unwrap()).collect();
            let key = (v[0], v[1], v[2]);
            if last != Some(key) {
                state = if v[0] == 0 {
                    PhaseState::departure(v[1] as u8, v[2] as u8, 64)
                } else {
                    PhaseState::arrival(v[1] as u8, v[2] as u8, 64, -160)
                };
                last = Some(key);
            }
            assert_eq!(i32::from(state.data[0]), v[4], "input phase {line}");
            if v[0] == 0 {
                state.step_departure();
            } else {
                state.step_arrival();
            }
            assert_eq!(
                [
                    i32::from(state.direction),
                    i32::from(state.y),
                    i32::from(state.y2),
                    i32::from(state.priority),
                    i32::from(state.subsprite),
                    state.ground_move as i32,
                    state.active as i32
                ],
                v[5..12],
                "{line}"
            );
            let bytes: Vec<u8> = state.data.into_iter().flat_map(i16::to_le_bytes).collect();
            let expected: Vec<u8> = r[12]
                .as_bytes()
                .chunks(2)
                .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap())
                .collect();
            assert_eq!(bytes, expected, "task data {line}");
            count += 1;
        }
        assert_eq!(count, 3048);
    }
}
