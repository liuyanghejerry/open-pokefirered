//! Water Spout's launch and rain share the small orb, but only the launch
//! is relative to the user. Both tasks build their children after OAM.
use super::*;

const ORB: &str = "sWaterSpoutOrbSpriteTemplate";

fn orb(ctx: &mut AnimCtx, x: i32, y: i32, sub: i32) {
    ctx.spawned.push(AnimSprite::task_child(ORB, 10268, ANIM_ATTACKER, (x as i16, y as i16), sub,
        SpriteMachine::Fixed { total: 1, age: 0 }));
}

pub(super) struct Launch {
    pub slot: usize,
    origin: (i32, i32),
    sub: i32,
    height: i32,
    tick: i32,
    jets: Vec<(i32, i32, i32)>,
}

impl Launch {
    pub(super) fn new(anim: &MoveAnim) -> Self {
        let slot = anim.attacker_slot();
        let stride = (4 - anim.water_spout_power.min(3)) as usize;
        let mut jets: Vec<_> = (0..20).step_by(stride).enumerate().map(|(n, i)| {
            let angle = (172 + 2 * i) as u8;
            let vx = firered_data::trig::cos_scaled(angle, 64) + (i % 6) * 3;
            let vy = firered_data::trig::sin_scaled(angle, 64) + (i % 3) * 3;
            // Each second orb takes a movement step in its initializer.
            (vx, vy, (n & 1) as i32)
        }).collect();
        // SortSprites retains the order of the vacant sprite slots.
        // The two send-outs leave the middle group (7, 9..21) reversed
        // behind the three low slots in the opening single battle.
        if anim.double_participants.is_none() && jets.len() > 3 {
            let end = jets.len().min(17);
            jets[3..end].reverse();
        }
        Self {
            slot, height: 64 - 2 * anim.picture_y_delta(slot, false), tick: 0,
            sub: anim.picture_subpriority(ANIM_ATTACKER) - 1,
            origin: (anim.anchor(ANIM_ATTACKER).coord_x(), anim.pic_offset_y_side(ANIM_ATTACKER)),
            jets,
        }
    }

    pub(super) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        self.tick += 1;
        let t = self.tick;
        let (sx, sy) = if t <= 37 {
            let n = t.min(32);
            (256 - n, 256 + n * 8)
        } else if t <= 65 {
            let n = (t - 37).min(8);
            (224 + n * 20, 512 - n * 36)
        } else {
            let n = (t - 65).min(8);
            (384 - n * 16, 224 + n * 4)
        };
        ctx.picture_matrix[self.slot] = (t < 73).then_some((sx, 0, 0, sy));
        let mon = &mut ctx.battlers[self.slot];
        mon.x2 = if (2..32).contains(&t) { if t & 2 != 0 { 3 } else { -3 } } else { 0 };
        let sink = ((t + 2) / 4).min(8).min((73 - t).max(0));
        mon.y2 = sink + if (45..=65).contains(&t) {
            if (t - 45) & 2 != 0 { 2 } else { 0 }
        } else {
            battler_affine::grounded_y(self.height, sy)
        };
        if t > 46 {
            // Stable Y sort. When two drops meet, the preceding order
            // determines which one covers the other, even after a crossing.
            self.jets.sort_by_key(|&(_, vy, advance)| std::cmp::Reverse(vy * (t - 46 + advance) >> 4));
            let mut order = 0;
            self.jets.retain(|&(vx, vy, advance)| {
                let elapsed = t - 46 + advance;
                let x = vx * elapsed >> 4;
                let y = vy * elapsed >> 4;
                let visible = (-8..=248).contains(&(self.origin.0 + x)) && (-8..=120).contains(&(self.origin.1 + y));
                if visible {
                    ctx.spawned.push(AnimSprite::task_child(ORB, 10268, ANIM_ATTACKER, (x as i16, y as i16),
                        self.sub, SpriteMachine::WaterJet { order }));
                    order += 1;
                }
                visible
            });
        }
        t <= 73 || !self.jets.is_empty()
    }
}

/// Water Sport fires every other callback, waits for the first bounce to
/// finish, then sweeps the landing point across the field three times.
pub(super) struct Sport {
    origin: (i32, i32),
    aim: (i32, i32),
    sign: i32,
    delay: i32,
    state: u8,
    fire: bool,
    passes: u8,
    drops: Vec<SportDrop>,
}

struct SportDrop {
    path: ArcFlight,
    bounce: Option<(i32, i32)>,
}

impl SportDrop {
    fn position(&self) -> (i32, i32) {
        let (x, y) = self.bounce.unwrap_or_default();
        (x + self.path.flight.x2, y + self.path.flight.y2)
    }
}

impl Sport {
    pub(super) fn new(anim: &MoveAnim) -> Self {
        let x = anim.anchor(ANIM_ATTACKER).coord_x();
        let y = anim.pic_offset_y_side(ANIM_ATTACKER);
        let sign = if anim.attacker_slot() & 1 == 0 { 1 } else { -1 };
        Self {
            origin: (x, y), aim: (x + 8 * sign, y - 8 * sign), sign,
            delay: 0, state: 0, fire: false, passes: 0, drops: Vec::new(),
        }
    }

    pub(super) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        let mut landed = false;
        self.drops.retain_mut(|drop| {
            let path = &mut drop.path;
            if !path.step() {
                if drop.bounce.is_some() {
                    landed = true;
                    return false;
                }
                let landing = (path.flight.x2, path.flight.y2);
                drop.bounce = Some(landing);
                let delta = ((ctx.random() & 31) - 16, (ctx.random() & 31) - 16);
                let jump = -1 - (ctx.random() & 7);
                *path = ArcFlight::unstepped(6, (0, 0), delta, jump);
                // The callback commits x2/y2 into x/y, then initializes the
                // next arc without clearing the old offsets until it steps.
                path.flight.x2 = landing.0;
                path.flight.y2 = landing.1;
            }
            true
        });
        self.drops.sort_by_key(|drop| std::cmp::Reverse(drop.position().1));
        for (order, drop) in self.drops.iter().enumerate() {
            let (x, y) = drop.position();
            ctx.spawned.push(AnimSprite::task_child(ORB, 10268, ANIM_ATTACKER, (x as i16, y as i16), 10,
                SpriteMachine::WaterJet { order }));
        }
        if self.state < 6 {
            self.fire = !self.fire;
            if !self.fire {
                self.drops.push(SportDrop {
                    path: ArcFlight::unstepped(16, self.origin, self.aim, -32), bounce: None,
                });
            }
        }
        match self.state {
            0 => if landed {
                self.state = 1;
                self.delay = 17;
            },
            1 | 3 | 5 => {
                if self.state != 1 { self.aim.1 -= self.sign * 2; }
                self.delay -= 1;
                if self.delay == 0 { self.state = if self.state == 3 { 4 } else { 2 }; }
            }
            2 | 4 => {
                self.aim.0 += self.sign * if self.state == 2 { 6 } else { -6 };
                if !(-16..=256).contains(&self.aim.0) {
                    self.passes += 1;
                    self.delay = 8;
                    self.state = if self.passes == 3 { 6 } else { self.state + 1 };
                }
            }
            6 => if self.drops.is_empty() { self.state = 7; },
            _ => return false,
        }
        true
    }
}

/// Water Pulse's three rings fly at constant velocity. Each ring sheds a
/// pair of bubbles perpendicular to its path every fifteen callbacks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pulse {
    tick: i32,
    duration: i32,
    interval: i32,
    delta: (i32, i32),
    earlier: [i32; 2],
    sub: i32,
}

impl Pulse {
    pub(super) fn new(anim: &MoveAnim, duration: i32, interval: i32) -> Self {
        let dx = anim.anchor(ANIM_TARGET).coord_x() - anim.anchor(ANIM_ATTACKER).coord_x();
        let dy = anim.pic_offset_y_side(ANIM_TARGET) - anim.pic_offset_y_side(ANIM_ATTACKER);
        let mut earlier = [i32::MAX; 2];
        for (remaining, pulse) in earlier.iter_mut().zip(anim.sprites.iter().filter_map(|s| {
            if let SpriteMachine::WaterPulse(ring) = s.machine { Some(ring) } else { None }
        })) {
            // Rings occupy the low sprite slots in firing order. A drop
            // reusing an earlier ring's slot misses this pass over gSprites.
            *remaining = pulse.duration - pulse.tick + i32::from(!anim.native_frame_open);
        }
        Self {
            tick: i32::from(!anim.native_frame_open), delta: (dx, dy),
            duration: duration.max(1), interval: interval.max(1), earlier,
            sub: anim.picture_subpriority(ANIM_ATTACKER) - 1,
        }
    }

    pub(super) fn position(&self) -> (i32, i32) {
        let t = self.tick - 1;
        (self.delta.0 * t / self.duration, self.delta.1 * t / self.duration)
    }

    pub(super) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        self.tick += 1;
        if self.tick % self.interval == 0 && self.tick <= self.duration {
            let (x, y) = self.position();
            let vx = self.delta.1 + ctx.random() % 10 - 5;
            let vy = self.delta.0 - ctx.random() % 10 + 5;
            for (sign, remaining) in [1, -1].into_iter().zip(&mut self.earlier) {
                let deferred = self.tick > *remaining;
                if deferred { *remaining = i32::MAX; }
                ctx.spawned.push(AnimSprite::task_child("gWaterPulseBubbleSpriteTemplate", 10155, ANIM_ATTACKER,
                    (x as i16, (y + sign * ((self.tick - 1) / 2)) as i16), self.sub,
                    SpriteMachine::PulseDrop { tick: i32::from(!deferred), velocity: (vx, sign * vy) }));
            }
        }
        self.tick <= self.duration
    }
}

#[derive(Clone, Copy)]
enum RainSprite {
    Drop { x: i32, y: i32, floor: i32 },
    Impact { x: i32, y: i32, age: u8 },
}

pub(super) struct Rain {
    origin: (i32, i32),
    x_base: i32,
    y_base: i32,
    x: i32,
    phase: u8,
    left: u8,
    delay: u8,
    shook: bool,
    slots: Vec<Option<RainSprite>>,
}

impl Rain {
    pub(super) fn new(anim: &MoveAnim) -> Self {
        let (x_base, y_base) = if anim.attacker_slot() & 1 == 0 { (136, 40) } else { (16, 80) };
        Self {
            origin: (anim.anchor(ANIM_ATTACKER).coord_x(), anim.pic_offset_y_side(ANIM_ATTACKER)),
            x_base, y_base, x: x_base + 49, phase: 0, left: anim.water_spout_power * 5 + 5,
            delay: 0, shook: false, slots: Vec::new(),
        }
    }

    fn insert(&mut self, sprite: RainSprite) {
        if let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(sprite);
        } else {
            self.slots.push(Some(sprite));
        }
    }

    fn shake_targets(ctx: &mut AnimCtx) {
        let amp = i32::from(ctx.move_power) / 10 + 3;
        for side in [ANIM_TARGET, 3] {
            if side == 3 && ctx.battler_count != 4 { continue; }
            let mut shake = HorizontalShake::new(HShakeKind::Battlers { all: false, side },
                ctx.cpu_terrain_x, amp, 12);
            shake.delay = 1;
            *ctx.next_task_serial += 1;
            ctx.spawned_tasks.push(LiveTask {
                counted: true, priority: 80, serial: *ctx.next_task_serial,
                lifetime: shake.lifetime(), machine: TaskMachine::HorizontalShake(shake),
                name: "AnimTask_HorizontalShake".into(), default_lifetime: false,
            });
        }
    }

    pub(super) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        // CreateSprite runs before releasing the falling drop's slot. A
        // new impact in a later slot gets its first callback on this pass.
        let mut i = 0;
        while i < self.slots.len() {
            match self.slots[i] {
                Some(RainSprite::Drop { x, y, floor }) if y + 8 >= floor => {
                    self.insert(RainSprite::Impact { x, y: y + 8, age: 0 });
                    self.slots[i] = None;
                    if !self.shook {
                        self.shook = true;
                        Self::shake_targets(ctx);
                    }
                }
                Some(RainSprite::Drop { x, y, floor }) => {
                    self.slots[i] = Some(RainSprite::Drop { x, y: y + 8, floor });
                }
                Some(RainSprite::Impact { x, y, age }) => {
                    self.slots[i] = (age < 23).then_some(RainSprite::Impact { x, y, age: age + 1 });
                }
                None => {}
            }
            i += 1;
        }
        let (ox, oy) = self.origin;
        for &sprite in self.slots.iter().flatten() {
            match sprite {
                RainSprite::Drop { x, y, .. } => orb(ctx, x - ox, y - oy, 0),
                RainSprite::Impact { x, y, age } if age & 2 == 0 => {
                    ctx.spawned.push(AnimSprite::task_child("sWaterSpoutImpactSpriteTemplate", 10148, ANIM_ATTACKER,
                        ((x - ox) as i16, (y - oy) as i16), 1, SpriteMachine::WaterImpact { age }));
                }
                _ => {}
            }
        }
        if self.left != 0 {
            self.delay += 1;
            if self.delay == 3 {
                self.delay = 0;
                let floor = self.y_base + ((i32::from(firered_data::trig::sine_table()[self.phase as usize]) + 3) >> 4);
                self.insert(RainSprite::Drop { x: self.x, y: 0, floor });
                self.phase = self.phase.wrapping_add(39);
                // Signed remainder of the entire local LCG word, independent
                // of both Random() and the battle's VBlank RNG advancement.
                self.x = self.x_base + self.x.wrapping_mul(1_103_515_245).wrapping_add(12_345) % 98;
                self.left -= 1;
            }
        }
        self.left != 0 || self.slots.iter().any(Option::is_some)
    }
}
