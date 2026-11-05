use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealEffect {
    Pokecenter,
    HallOfFame,
}

#[derive(Debug, Clone, Copy)]
enum AnimCommand {
    Frame(u8, u8),
    Jump(u8),
    Loop(u8),
    End,
}
use AnimCommand::{End, Frame, Jump, Loop};
const STATIC: [AnimCommand; 2] = [Frame(0, 1), Jump(0)];
const FLICKER: [AnimCommand; 8] = [
    Frame(1, 5),
    Frame(2, 5),
    Frame(3, 7),
    Frame(2, 5),
    Frame(1, 5),
    Frame(0, 5),
    Loop(3),
    End,
];
const HOF: [AnimCommand; 10] = [
    Frame(3, 8),
    Frame(2, 8),
    Frame(1, 8),
    Frame(0, 8),
    Frame(1, 8),
    Frame(2, 8),
    Loop(2),
    Frame(1, 8),
    Frame(0, 8),
    End,
];

#[derive(Debug, Clone, Copy)]
struct Monitor {
    alive: bool,
    invisible: bool,
    start: bool,
    table: &'static [AnimCommand],
    beginning: bool,
    image: u8,
    index: u8,
    delay: u8,
    loops: u8,
    ended: bool,
}
impl Default for Monitor {
    fn default() -> Self {
        Self {
            alive: false,
            invisible: true,
            start: false,
            table: &STATIC,
            beginning: true,
            image: 0,
            index: 0,
            delay: 0,
            loops: 0,
            ended: false,
        }
    }
}
impl Monitor {
    fn frame_command(&mut self, image: u8, duration: u8) {
        self.image = image;
        self.delay = duration.saturating_sub(1);
    }
    // Original callback runs before AnimateSprite. ANIMCMD_END retains its
    // last image for this pass; the NEXT callback frees the sprite.
    fn sprite_callback(&mut self, kind: HealEffect) {
        if !self.alive {
            return;
        }
        if self.start {
            self.start = false;
            self.invisible = false;
            self.table = &FLICKER;
            self.beginning = true;
            self.ended = false;
        }
        if self.ended {
            self.alive = false;
            return;
        }
        if self.beginning {
            self.beginning = false;
            self.index = 0;
            self.loops = 0;
            if let Frame(image, duration) = self.table[0] {
                self.frame_command(image, duration);
            }
        } else if self.delay > 0 {
            self.delay -= 1;
        } else {
            loop {
                self.index = self.index.wrapping_add(1);
                match self.table[usize::from(self.index)] {
                    Frame(image, duration) => {
                        self.frame_command(image, duration);
                        break;
                    }
                    Jump(target) => {
                        self.index = target;
                        let Frame(image, duration) = self.table[usize::from(target)] else {
                            unreachable!()
                        };
                        self.frame_command(image, duration);
                        break;
                    }
                    Loop(count) => {
                        self.loops = if self.loops == 0 {
                            count
                        } else {
                            self.loops - 1
                        };
                        // Both original tables' first loop starts at command0.
                        if self.loops != 0 {
                            self.index = u8::MAX;
                        }
                    }
                    End => {
                        self.index -= 1;
                        self.ended = true;
                        break;
                    }
                }
            }
        }
        debug_assert!(kind == HealEffect::Pokecenter || !self.invisible);
    }
}

/// Original healing task and its separate glow/ball/monitor sprite callbacks.
/// `frame` is the zero-based sprite-pass index; the pending initial owner also
/// reports zero. Tasks read the preceding sprite state, never a predicted time.
#[derive(Debug, Clone, Copy)]
pub struct PokeHeal {
    pub frame: u32,
    pub placed: usize,
    pub total: usize,
    pub kind: HealEffect,
    started: bool,
    task: u8,
    task_alive: bool,
    glow_alive: bool,
    glow_state: u8,
    timer: i16,
    counter: u8,
    flashed: u8,
    remaining: i16,
    monitor: Monitor,
    // Palette writes persist after their callback, including the shared Center
    // monitor palette. `writes` only reports this pass's source writes.
    phases: [Option<u8>; 16],
    writes: [Option<u8>; 16],
}

#[derive(Default)]
pub(super) struct HealSounds {
    pub ball: bool,
    pub fanfare: bool,
}

impl PokeHeal {
    pub const BALL_EVERY: u32 = 25;
    pub const BEAT: u32 = 32;
    pub const BALL_OFFSETS: [(i32, i32); 6] = [(0, 0), (6, 0), (0, 4), (6, 4), (0, 8), (6, 8)];
    pub const BALL_ORIGIN: (i32, i32) = (93, 36);
    pub const HOF_BALL_ORIGIN: (i32, i32) = (117, 60);
    pub const MONITOR_AT: (i32, i32) = (128, 24);
    pub const HOF_MONITOR_AT: (i32, i32) = (120, 25);
    pub const GLOW_PHASES: [u8; 4] = [16, 12, 8, 0];
    pub const GLOW_ENTRIES: [(u8, u32); 5] = [(8, 3), (6, 2), (2, 1), (5, 0), (3, 0)];
    pub const MONITOR_STEPS: [(usize, u32); 6] = [(1, 5), (2, 5), (3, 7), (2, 5), (1, 5), (0, 5)];
    pub const MONITOR_LOOPS: u32 = 4;
    pub(super) const MONITOR_LOOP: u32 = 32;

    pub(super) fn new(kind: HealEffect, total: usize) -> Option<Self> {
        if !(1..=6).contains(&total) {
            return None;
        }
        Some(Self {
            frame: 0,
            placed: 0,
            total,
            kind,
            started: false,
            task: 0,
            task_alive: true,
            glow_alive: false,
            glow_state: 0,
            timer: 0,
            counter: 0,
            flashed: 0,
            remaining: total as i16,
            monitor: Monitor::default(),
            phases: [None; 16],
            writes: [None; 16],
        })
    }
    pub fn ball_origin(&self) -> (i32, i32) {
        match self.kind {
            HealEffect::Pokecenter => Self::BALL_ORIGIN,
            HealEffect::HallOfFame => Self::HOF_BALL_ORIGIN,
        }
    }
    pub fn plays_fanfare(&self) -> bool {
        self.kind == HealEffect::Pokecenter
    }
    pub fn last_ball_frame(&self) -> u32 {
        (self.total as u32 - 1) * Self::BALL_EVERY
    }
    pub fn fanfare_frame(&self) -> u32 {
        self.last_ball_frame() + Self::BEAT
    }
    pub fn effect_active(&self) -> bool {
        self.task_alive
    }
    pub fn balls_visible(&self) -> bool {
        self.placed != 0 && self.glow_state <= 4
    }
    pub fn monitor_art(&self) -> Option<usize> {
        (self.monitor.alive && !self.monitor.invisible).then_some(usize::from(self.monitor.image))
    }
    pub fn glow_phase(&self, entry: u8) -> Option<u32> {
        self.writes
            .get(usize::from(entry))
            .copied()
            .flatten()
            .map(u32::from)
    }
    /// MultiplyInvertedPaletteRGBComponents with the original R/G/B tables.
    /// Blues are all zero; the effect never brightens the blue channel.
    pub(super) fn palette_color(&self, entry: u8, base: [u8; 3]) -> Rgba {
        let Some(phase) = self.phases.get(usize::from(entry)).copied().flatten() else {
            return Rgba::rgb(base[0], base[1], base[2]);
        };
        let amount = u32::from(Self::GLOW_PHASES[usize::from(phase)]);
        let ch = |color: u8| {
            let c = u32::from(color >> 3);
            let n = c + ((31 - c) * amount >> 4);
            ((n << 3) | (n >> 2)) as u8
        };
        Rgba::rgb(ch(base[0]), ch(base[1]), base[2])
    }
    pub(super) fn task_callback(&mut self) {
        if self.started {
            self.frame += 1;
        } else {
            self.started = true;
        }
        if !self.task_alive {
            return;
        }
        match self.task {
            0 => {
                self.glow_alive = true;
                if self.kind == HealEffect::Pokecenter {
                    self.monitor.alive = true;
                }
                self.task = 1;
            }
            1 if self.glow_state >= 2 => {
                if self.kind == HealEffect::Pokecenter {
                    self.monitor.start = true;
                } else {
                    self.monitor = Monitor {
                        alive: true,
                        invisible: false,
                        table: &HOF,
                        ..Monitor::default()
                    };
                }
                self.task = 2;
            }
            2 if self.glow_state > 4 => self.task = 3,
            3 if self.glow_state > 6 => {
                self.glow_alive = false;
                self.task_alive = false;
            }
            _ => (),
        }
    }
    fn palette_write(&mut self, together: bool) {
        for (entry, offset) in Self::GLOW_ENTRIES {
            let phase = if together {
                self.counter
            } else {
                (self.counter + offset as u8) & 3
            };
            self.phases[usize::from(entry)] = Some(phase);
            self.writes[usize::from(entry)] = Some(phase);
        }
    }
    pub(super) fn sprite_callbacks(&mut self, fanfare_inactive: bool) -> HealSounds {
        self.writes.fill(None);
        let mut sounds = HealSounds::default();
        if self.glow_alive {
            match self.glow_state {
                0 => {
                    if self.timer == 0 || {
                        self.timer -= 1;
                        self.timer == 0
                    } {
                        self.timer = 25;
                        self.placed += 1;
                        self.counter += 1;
                        self.remaining -= 1;
                        sounds.ball = true;
                    }
                    if self.remaining == 0 {
                        self.timer = 32;
                        self.glow_state = 1;
                    }
                }
                1 => {
                    self.timer -= 1;
                    if self.timer == 0 {
                        self.glow_state = 2;
                        self.timer = 8;
                        self.counter = 0;
                        self.flashed = 0;
                        sounds.fanfare = self.plays_fanfare();
                    }
                }
                2 => {
                    self.timer -= 1;
                    if self.timer == 0 {
                        self.timer = 8;
                        self.counter = (self.counter + 1) & 3;
                        if self.counter == 0 {
                            self.flashed += 1;
                        }
                    }
                    self.palette_write(false);
                    if self.flashed >= 3 {
                        self.glow_state = 3;
                        self.timer = 8;
                        self.counter = 0;
                    }
                }
                3 => {
                    self.timer -= 1;
                    if self.timer == 0 {
                        self.timer = 8;
                        self.counter = (self.counter + 1) & 3;
                        if self.counter == 3 {
                            self.glow_state = 4;
                            self.timer = 30;
                        }
                    }
                    self.palette_write(true);
                }
                4 => {
                    self.timer -= 1;
                    if self.timer == 0 {
                        self.glow_state = 5;
                    }
                }
                5 => self.glow_state = 6,
                6 if !self.plays_fanfare() || fanfare_inactive => self.glow_state = 7,
                _ => (),
            }
        }
        // Ball callbacks retire on the same sprite pass that advances to 5.
        // Monitor's own animation can remain after the task/glow are retired.
        self.monitor.sprite_callback(self.kind);
        sounds
    }
    pub(super) fn owns_resources(&self) -> bool {
        self.task_alive || self.glow_alive || self.balls_visible() || self.monitor.alive
    }
    pub(super) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": format!("{:?}", self.kind), "frame": self.frame,
            "started": self.started, "task": self.task, "active": self.task_alive,
            "glow": self.glow_state, "timer": self.timer,
            "placed": self.placed, "total": self.total, "balls": self.balls_visible(),
            "palette_phases": self.phases,
            "monitor": {"alive": self.monitor.alive, "image": self.monitor_art(),
                "command": self.monitor.index, "delay": self.monitor.delay,
                "loops": self.monitor.loops, "ended": self.monitor.ended},
        })
    }
    #[cfg(test)]
    fn observation(&self, ball_sounds: u32, heal_sounds: u32, palette: &[[u8; 3]; 16]) -> Vec<u32> {
        let m = self.monitor;
        let mut row = vec![
            self.frame,
            u32::from(self.task_alive),
            u32::from(self.task),
            u32::from(self.glow_alive),
            u32::from(self.glow_state),
            self.timer as u32,
            u32::from(self.counter),
            u32::from(self.flashed),
            0,
            u32::from(self.plays_fanfare()),
            self.remaining as u32,
            0,
            self.placed as u32,
            if self.balls_visible() {
                self.placed as u32
            } else {
                0
            },
            u32::from(m.alive),
            u32::from(m.invisible),
            u32::from(m.image),
            u32::from(m.index),
            u32::from(m.delay),
            u32::from(m.loops),
            u32::from(m.ended),
            u32::from(self.effect_active()),
            ball_sounds,
            heal_sounds,
        ];
        row.extend(palette.iter().enumerate().map(|(i, c)| {
            let c = self.palette_color(i as u8, *c);
            u32::from(c.r >> 3) | (u32::from(c.g >> 3) << 5) | (u32::from(c.b >> 3) << 10)
        }));
        row
    }
}

impl FireRedGame {
    pub(super) fn tick_healing_task(&mut self) {
        if let Some(h) = &mut self.poke_heal {
            h.task_callback();
        }
    }
    pub(super) fn tick_healing_sprites(&mut self) {
        if let Some(mut h) = self.poke_heal.take() {
            let inactive = self
                .sfx
                .fanfare_busy_until()
                .is_none_or(|end| end <= self.sfx.frame());
            let sound = h.sprite_callbacks(inactive);
            if sound.ball {
                self.sfx.play(firered_data::sfx::SE_BALL);
            }
            if sound.fanfare {
                self.sfx.fanfare(firered_data::sfx::MUS_HEAL);
            }
            if h.owns_resources() {
                self.poke_heal = Some(h);
            }
        }
    }
}

#[cfg(test)]
mod original_tests {
    use super::*;
    #[test]
    fn healing_tasks_sprites_animations_and_palette_match_original_callbacks() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../assets/healing_native/healing-cases.json"
        ))
        .unwrap();
        let palette = firered_data::field_art::heal_ball().palette;
        for case in cases.as_array().unwrap() {
            let kind = if case["kind"] == 0 {
                HealEffect::Pokecenter
            } else {
                HealEffect::HallOfFame
            };
            let mode = case["sound_mode"].as_u64().unwrap() as usize;
            let mut h = PokeHeal::new(kind, case["party"].as_u64().unwrap() as usize).unwrap();
            let (mut balls, mut heals, mut heal_frame) = (0, 0, None);
            let frames = case["frames"].as_array().unwrap();
            for (frame, raw) in frames.iter().enumerate() {
                let inactive =
                    heal_frame.map_or(mode != 2, |start| frame >= start + [0, 160, 300][mode]);
                h.task_callback();
                let sounds = h.sprite_callbacks(inactive);
                balls += u32::from(sounds.ball);
                heals += u32::from(sounds.fanfare);
                if sounds.fanfare {
                    heal_frame = Some(frame);
                }
                let expected: Vec<u32> = serde_json::from_value(raw.clone()).unwrap();
                assert_eq!(
                    h.observation(balls, heals, palette),
                    expected,
                    "{kind:?} party{} mode{mode} frame{frame}",
                    h.total
                );
                assert_eq!(h.owns_resources(), frame + 1 < frames.len());
            }
        }
    }
}
