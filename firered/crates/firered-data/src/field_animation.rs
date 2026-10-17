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

// Field-move banner settings. Defaults preserve the native frame sequence.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub toss_frames: i32,
    pub hold_frames: i32,
    pub mon_speed: i32,
    pub scroll_speed: i32,
    pub mon_stop_x: i32,
    pub mon_y: i32,
    pub outdoor_top: i32,
    pub outdoor_bottom: i32,
    pub outdoor_center: i32,
    pub open_x_speed: i32,
    pub open_y_speed: i32,
    pub close_y_speed: i32,
    pub indoor_top: i32,
    pub indoor_bottom: i32,
    pub banner_speed: i32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            toss_frames: 24,
            hold_frames: 30,
            mon_speed: 20,
            scroll_speed: 16,
            mon_stop_x: 120,
            mon_y: 80,
            outdoor_top: 40,
            outdoor_bottom: 120,
            outdoor_center: 80,
            open_x_speed: 16,
            open_y_speed: 2,
            close_y_speed: 6,
            indoor_top: 40,
            indoor_bottom: 120,
            banner_speed: 2,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        (0..=180).contains(&self.toss_frames)
            && (0..=300).contains(&self.hold_frames)
            && (1..=64).contains(&self.mon_speed)
            && (0..=64).contains(&self.scroll_speed)
            && (0..=176).contains(&self.mon_stop_x)
            && (0..=96).contains(&self.mon_y)
            && (0..=158).contains(&self.outdoor_top)
            && (1..=159).contains(&self.outdoor_bottom)
            && (0..=158).contains(&self.outdoor_center)
            && (1..=64).contains(&self.open_x_speed)
            && (1..=32).contains(&self.open_y_speed)
            && (1..=32).contains(&self.close_y_speed)
            && (0..=158).contains(&self.indoor_top)
            && (1..=159).contains(&self.indoor_bottom)
            && (1..=32).contains(&self.banner_speed)
            && self.outdoor_top <= self.outdoor_center
            && self.outdoor_center < self.outdoor_bottom
            && self.indoor_top < self.indoor_bottom
    }
}
#[cfg(feature = "studio-preview")]
static PREVIEW: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();

/// One immutable snapshot in a disposable preview process; never alters game assets.
#[cfg(feature = "studio-preview")]
pub fn configure_preview(value: Settings) -> Result<(), &'static str> {
    if !value.valid() {
        return Err("invalid field animation settings");
    }
    PREVIEW
        .set(value)
        .map_err(|_| "field animation already initialized")
}

pub fn settings() -> &'static Settings {
    #[cfg(feature = "studio-preview")]
    if let Some(value) = PREVIEW.get() {
        return value;
    }
    #[derive(serde::Deserialize)]
    struct File {
        settings: Settings,
    }
    static VALUE: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();
    VALUE.get_or_init(|| {
        let parsed = serde_json::from_str::<File>(include_str!(
            "../../../assets/editor/field-animation.json"
        ));
        parsed
            .ok()
            .map(|f| f.settings)
            .filter(Settings::valid)
            .unwrap_or_default()
    })
}
