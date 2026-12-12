use super::{
    AnimCtx, AnimSprite, SpriteKind, SpriteMachine, ANIM_ATTACKER, ANIM_OAM_PRIORITY, DISPLAY_WIDTH,
};
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};

#[derive(Debug, Clone, Copy)]
enum Phase {
    Compress,
    Hold,
    Stretch,
    Shake,
    Restore,
    WaitForRocks,
}

#[derive(Debug, Clone)]
pub(super) struct Launch {
    actor: usize,
    picture_y: i32,
    anchor_y: i32,
    height: i32,
    phase: Phase,
    ticks: u8,
    squash: Squash,
    base_dy: i32,
    offset: [i32; 2],
    matrix: Option<(i32, i32, i32, i32)>,
    rocks: Arc<AtomicU8>,
}

impl Launch {
    pub(super) fn new(
        actor: usize,
        picture_y: i32,
        anchor_y: i32,
        height: i32,
        tick_now: bool,
    ) -> Self {
        let mut squash = Squash::default();
        squash.set(256, 256, 224, 512, 32);
        let mut task = Self {
            actor,
            picture_y,
            anchor_y,
            height,
            phase: Phase::Compress,
            ticks: 0,
            squash,
            base_dy: 0,
            offset: [0, 0],
            matrix: Some((256, 0, 0, 256)),
            rocks: Arc::new(AtomicU8::new(0)),
        };
        if tick_now {
            task.ticks = 1;
            task.compress();
        }
        task
    }

    fn next(&mut self, phase: Phase) {
        self.phase = phase;
        self.ticks = 0;
    }

    fn y_offset(&self) -> i32 {
        super::battler_affine::grounded_y(self.height, self.squash.y)
    }

    fn squash_picture(&mut self) -> bool {
        let moving = self.squash.run();
        self.matrix = Some((self.squash.x, 0, 0, self.squash.y));
        self.offset[1] = if moving { self.y_offset() } else { 0 };
        moving
    }

    fn compress(&mut self) {
        if self.ticks % 2 == 0 {
            self.offset[0] = if self.ticks / 2 % 2 == 1 { 3 } else { -3 };
        }
        if self.actor & 1 != 0 && self.ticks % 5 == 0 {
            self.base_dy += 1;
        }
        if !self.squash_picture() {
            self.offset = [0, self.y_offset()];
            self.next(Phase::Hold);
        }
    }

    pub(super) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        // BattleMainCB2 built OAM before RunTasks. The matrix and coordinates
        // that reach that buffer are the preceding task callback's pose.
        ctx.picture_matrix[self.actor] = self.matrix;
        ctx.shakes[self.actor] = [self.offset[0], self.base_dy + self.offset[1]];
        self.ticks = self.ticks.saturating_add(1);
        let stretch_y = if self.actor & 1 == 0 { 192 } else { 240 };
        match self.phase {
            Phase::Compress => self.compress(),
            Phase::Hold if self.ticks == 5 => {
                self.squash.set(224, 512, 384, stretch_y, 6);
                self.next(Phase::Stretch);
            }
            Phase::Stretch => {
                if !self.squash_picture() {
                    self.launch_rocks(ctx);
                    self.next(Phase::Shake);
                }
            }
            Phase::Shake => {
                self.offset[1] = if self.ticks / 2 % 2 == 1 { 3 } else { 0 };
                if self.ticks == 25 {
                    self.offset[1] = 0;
                    self.squash.set(384, stretch_y, 256, 256, 8);
                    self.next(Phase::Restore);
                }
            }
            Phase::Restore => {
                if self.actor & 1 != 0 {
                    self.base_dy -= 1;
                }
                if !self.squash_picture() {
                    self.base_dy = 0;
                    self.matrix = None;
                    self.next(Phase::WaitForRocks);
                }
            }
            Phase::WaitForRocks => return self.rocks.load(Ordering::Relaxed) != 0,
            _ => {}
        }
        true
    }

    fn launch_rocks(&mut self, ctx: &mut AnimCtx) {
        let player = self.actor & 1 == 0;
        let x_offset = if player { -12 } else { 16 };
        let x = ctx.battlers[self.actor].coord_x() + x_offset;
        // PrepareBattlerSpriteForRotScale expands a 64px OBJ to a 128px canvas.
        let y = self.picture_y + self.base_dy + self.offset[1] - 64 + if player { 74 } else { 44 };
        for (index, (vx, vy)) in ERUPTION_ROCK_SPEEDS.into_iter().enumerate() {
            self.rocks.fetch_add(1, Ordering::Relaxed);
            let rock = Rock {
                flight: RockFlight::new(x, y, if player { vx } else { -vx }, vy),
                origin: (x, y),
                tile: 64 + (index as i32 % 5) * 4,
                owner: self.rocks.clone(),
            };
            ctx.spawned.push(AnimSprite {
                template: "gEruptionLaunchRockSpriteTemplate".into(),
                kind: SpriteKind::Particle,
                side: ANIM_ATTACKER,
                anchor_override: Some(ANIM_ATTACKER),
                x: x_offset as i16,
                y: (y - self.anchor_y) as i16,
                tag: 0,
                variant: 0,
                flip: (false, false),
                subpriority: 2,
                oam_priority: ANIM_OAM_PRIORITY,
                oam_order: usize::MAX, sprite_palette_rotation: 0,
                age: 0,
                machine: SpriteMachine::EruptionRock(rock),
                default_lifetime: false,
                affine: None,
                counted: false,
            });
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Rock {
    flight: RockFlight,
    origin: (i32, i32),
    pub(super) tile: i32,
    owner: Arc<AtomicU8>,
}

impl Rock {
    pub(super) fn step(&mut self) -> bool {
        if self.flight.step() {
            return true;
        }
        self.owner.fetch_sub(1, Ordering::Relaxed);
        false
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (self.flight.x - self.origin.0, self.flight.y - self.origin.1)
    }
}

/// `BattleAnimHelper_SetSpriteSquashParams` / `RunSpriteSquash`
/// (src/battle_anim_mons.c:1831-1866): the sprite's x/y scale ramps linearly
/// from (x, y) to (x_end, y_end) over `duration` frames — the last frame
/// snaps to the end values — and `run` reports the remaining frames, so a
/// leg of `duration` ends on its duration-th call.
#[derive(Debug, Clone, Copy, Default)]
struct Squash {
    /// data[8]: frames left in the current leg.
    left: u32,
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
    x_end: i32,
    y_end: i32,
}

impl Squash {
    /// SetSpriteSquashParams: data[11]/data[12] are the per-frame steps.
    fn set(&mut self, x: i32, y: i32, x_end: i32, y_end: i32, duration: u32) {
        self.left = duration;
        self.x = x;
        self.y = y;
        self.x_end = x_end;
        self.y_end = y_end;
        self.dx = (x_end - x) / duration as i32;
        self.dy = (y_end - y) / duration as i32;
    }

    /// RunSpriteSquash; true while the leg is still running.
    fn run(&mut self) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        if self.left != 0 {
            self.x += self.dx;
            self.y += self.dy;
        } else {
            self.x = self.x_end;
            self.y = self.y_end;
        }
        self.left != 0
    }
}

/// `AnimEruptionLaunchRock` / `UpdateEruptionLaunchRockPos`
/// (src/battle_anim_fire.c:862-970): the rock flies on its speed-table entry
/// with a squared "extra launch speed" every third frame, and goes invisible
/// once it leaves x ∉ [-8, DISPLAY_WIDTH + 8] or y ∉ [-8, 120].  Positions
/// are kept in eighths of a pixel (the decomp's `sX`/`sY`).
#[derive(Debug, Clone, Copy, Default)]
struct RockFlight {
    x: i32,
    y: i32,
    sx: i32,
    sy: i32,
    vx: i32,
    vy: i32,
    speed_delay: i32,
    stage: i32,
}

impl RockFlight {
    /// InitEruptionLaunchRockCoordData + the sEruptionLaunchRockSpeeds entry.
    fn new(x: i32, y: i32, vx: i32, vy: i32) -> Self {
        Self {
            x,
            y,
            sx: x * 8,
            sy: y * 8,
            vx: vx * 8,
            vy: vy * 8,
            speed_delay: 0,
            stage: 0,
        }
    }

    /// UpdateEruptionLaunchRockPos; false once the sprite went invisible.
    fn step(&mut self) -> bool {
        self.speed_delay += 1;
        if self.speed_delay > 2 {
            self.speed_delay = 0;
            self.stage += 1;
            self.sy += self.stage * self.stage;
        }
        self.sx += self.vx;
        self.x = self.sx >> 3;
        self.sy += self.vy;
        self.y = self.sy >> 3;
        !(self.x < -8 || self.x > DISPLAY_WIDTH + 8 || self.y < -8 || self.y > 120)
    }
}

/// `sEruptionLaunchRockSpeeds` (src/battle_anim_fire.c:355-364): seven rocks,
/// (x, y) px a frame.
const ERUPTION_ROCK_SPEEDS: [(i32, i32); 7] = [
    (-2, -5),
    (-1, -1),
    (3, -6),
    (4, -2),
    (2, -8),
    (-5, -5),
    (4, -7),
];

/// AnimEruptionFallingRock writes absolute screen coordinates. After each
/// rock reaches its scripted floor it bounces for seventeen callbacks.
#[derive(Debug, Clone)]
pub(super) struct FallingRock {
    pub(super) init: (i16, i16),
    pub(super) tile: i32,
    start_y: i32,
    y: i32,
    target_y: i32,
    delay: i32,
    landed: bool,
    bounce_ticks: u8,
}

impl FallingRock {
    pub(super) fn new(
        init: (i16, i16),
        start_y: i32,
        target_y: i32,
        delay: i32,
        tile: i32,
    ) -> Self {
        Self {
            init,
            tile,
            start_y,
            y: start_y,
            target_y,
            delay,
            landed: false,
            bounce_ticks: 0,
        }
    }

    pub(super) fn step(&mut self) -> bool {
        if self.delay != 0 {
            self.delay = i32::from((self.delay as i16).wrapping_sub(1));
        } else if self.landed {
            self.bounce_ticks += 1;
            return self.bounce_ticks <= 16;
        } else {
            self.y = (self.y + 8).min(self.target_y);
            self.landed = self.y == self.target_y;
        }
        true
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        let dy = match self.bounce_ticks {
            0 | 1 => 0,
            n if n / 2 % 2 == 1 => -3,
            _ => 3,
        };
        (0, self.y - self.start_y + dy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// M572 squash framework: BattleAnimHelper_SetSpriteSquashParams /
    /// RunSpriteSquash (battle_anim_mons.c:1831-1866) ramp a scale leg over
    /// exactly `duration` frames and snap to the end values on the last one.
    #[test]
    fn squash_ramp_runs_its_duration() {
        let mut s = Squash::default();
        s.set(0x100, 0x100, 0xE0, 0x200, 32);
        assert_eq!((s.dx, s.dy), (-1, 8));
        let mut calls = 0;
        while s.run() {
            calls += 1;
        }
        assert_eq!(calls, 31, "the 32nd call ends the leg");
        assert_eq!((s.x, s.y), (0xE0, 0x200), "the last frame snaps");
        assert!(!s.run(), "a finished squash reports done");
    }
}
