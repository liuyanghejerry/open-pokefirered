//! Linear field-effect animations from native BeginAnim / ContinueAnim.
//! Callbacks read `ended` before `advance`; the end command does not destroy
//! the sprite until its next callback. Runtime scheduler integration is separate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldAnimation {
    command: u8,
    delay: u8,
    beginning: bool,
    ended: bool,
    commands: u8,
    durations: [u8;6],
}

impl FieldAnimation {
    pub fn grass(spawn: bool) -> Self {
        let mut animation = Self::new(5, 10);
        if spawn {
            // SeekSpriteAnim(4) runs ContinueAnim then increments its delay.
            animation.command = 4;
            animation.delay = 10;
            animation.beginning = false;
        }
        animation
    }

    pub fn jump_grass() -> Self { Self::new(4, 8) }

    pub fn jump_big_splash() -> Self { Self::new(4,8) }
    pub fn jump_small_splash() -> Self { Self::new(3,4) }
    pub fn jump_long_grass() -> Self {
        let mut clock=Self::new(6,8);clock.durations=[4,4,8,8,8,8];clock
    }

    pub fn dust() -> Self {
        Self::new(3, 8)
    }

    fn new(commands: u8, duration: u8) -> Self {
        Self {
            command: 0,
            delay: 0,
            beginning: true,
            ended: false,
            commands,
            durations: [duration;6],
        }
    }

    pub fn command(self) -> u8 {
        self.command
    }
    pub fn delay(self) -> u8 {
        self.delay
    }
    pub fn beginning(self) -> bool {
        self.beginning
    }
    pub fn ended(self) -> bool {
        self.ended
    }

    /// AnimateSprite after the effect callback, if the sprite remains alive.
    pub fn advance(&mut self) {
        if self.beginning {
            self.beginning = false;
            self.delay = self.durations[usize::from(self.command)] - 1;
        } else if self.delay != 0 {
            self.delay -= 1;
        } else if self.command + 1 < self.commands {
            self.command += 1;
            self.delay = self.durations[usize::from(self.command)] - 1;
        } else {
            // AnimCmd_end decrements the just-incremented command index.
            self.ended = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clocks_match_native_callback_then_animation_lifecycles() {
        for (mut clock, csv) in [
            (
                FieldAnimation::grass(false),
                include_str!("../../../docs/regression-field-effect-animation-rom/grass.csv"),
            ),
            (
                FieldAnimation::grass(true),
                include_str!("../../../docs/regression-field-effect-animation-rom/grass_seek.csv"),
            ),
            (
                FieldAnimation::dust(),
                include_str!("../../../docs/regression-field-effect-animation-rom/dust.csv"),
            ),
        ] {
            let mut alive = true;
            for line in csv.lines().skip(1) {
                let row: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
                if row[0] != 0 && alive {
                    if clock.ended() {
                        alive = false;
                    } else {
                        clock.advance();
                    }
                }
                let actual = if alive {
                    [
                        1,
                        clock.command(),
                        clock.delay(),
                        u8::from(clock.beginning()),
                        u8::from(clock.ended()),
                    ]
                } else {
                    [0; 5]
                };
                assert_eq!(&actual[..], &row[1..], "native frame {}", row[0]);
            }
        }
    }
}
