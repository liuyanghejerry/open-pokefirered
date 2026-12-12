use super::*;

/// The decomp's shared linear-translation state (`sTransl_*` on `data[0..4]`,
/// include/battle_anim.h:70-76): `data[0]` is the speed, counted down a call,
/// `data[1]`/`data[2]` are the per-frame deltas of `InitAnimLinearTranslation`
/// (8.8, with bit 0 carrying the direction) and `data[3]`/`data[4]` the
/// accumulators whose `>> 8` is what `x2`/`y2` show.  `AnimTranslateStinger`
/// and `AnimWaterGunDroplet` both hand their flight to
/// `StartAnimLinearTranslation`; `AnimThrowProjectile` adds the arc on top.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::move_anim) struct LinearFlight {
    /// The fast translation callback uses four fractional bits; the normal one uses eight.
    pub(in crate::move_anim) fractional_bits: u8,
    /// The sprite's own anchor-relative x/y *after* its init callback placed
    /// it: `InitSpritePosToAnimAttacker`/`…Target` + `SetAnimSpriteInitialXOffset`.
    /// The renderer adds this to the anchor instead of the raw createsprite
    /// argv (the two differ whenever the attacker sits right of its target).
    pub(in crate::move_anim) init: (i16, i16),
    /// data[0]: the speed, which is also the flight's own length.
    pub(in crate::move_anim) left: i32,
    /// data[1]/data[2]: the per-frame deltas (`|d| << 8 / speed`, bit 0 = sign).
    pub(in crate::move_anim) dx: i32,
    pub(in crate::move_anim) dy: i32,
    /// data[3]/data[4]: the accumulators (`x2 = ±(data[3] >> 8)`).
    pub(in crate::move_anim) acc_x: i32,
    pub(in crate::move_anim) acc_y: i32,
    /// The live `sprite->x2`/`y2` the renderer reads.
    pub(in crate::move_anim) x2: i32,
    pub(in crate::move_anim) y2: i32,
    /// The sprite's OAM rotation, for the one callback that sets one by hand
    /// (`TrySetSpriteRotScale` in AnimTranslateStinger); the renderer samples
    /// the sheet through the hardware's affine matrix instead of blitting it
    /// square.
    pub(in crate::move_anim) rot: Option<u16>,
}

impl LinearFlight {
    /// InitAnimLinearTranslation (battle_anim_mons.c:988-1014): the deltas are
    /// `(|destination - start| << 8) / speed`, both truncations the ROM's own
    /// (the shifted value is a u16 and the quotient lands back in one), and the
    /// accumulator halves start empty.  `start` is where the sprite's init
    /// callback left it.
    pub(in crate::move_anim) fn new(speed: i32, start: (i32, i32), dest: (i32, i32)) -> LinearFlight {
        Self::with_fractional_bits(speed, start, dest, 8)
    }

    pub(in crate::move_anim) fn with_fractional_bits(speed: i32, start: (i32, i32), dest: (i32, i32), fractional_bits: u8) -> Self {
        let speed = (speed as i16) as i32;
        Self {
            left: speed,
            fractional_bits,
            dx: linear_delta(dest.0 - start.0, speed, fractional_bits),
            dy: linear_delta(dest.1 - start.1, speed, fractional_bits),
            ..Default::default()
        }
    }

    /// The moving half of `AnimTranslateLinear`: the accumulators take the
    /// deltas, x2/y2 follow their `>> 8`, and the speed counts down.
    pub(in crate::move_anim) fn advance(&mut self) {
        self.acc_x = (self.acc_x + self.dx) & 0xFFFF;
        self.acc_y = (self.acc_y + self.dy) & 0xFFFF;
        self.x2 = if self.dx & 1 != 0 {
            -(self.acc_x >> self.fractional_bits)
        } else {
            self.acc_x >> self.fractional_bits
        };
        self.y2 = if self.dy & 1 != 0 {
            -(self.acc_y >> self.fractional_bits)
        } else {
            self.acc_y >> self.fractional_bits
        };
        self.left -= 1;
    }

    /// `AnimTranslateLinear_WithFollowup`'s call — what
    /// `StartAnimLinearTranslation` installs: the call that finds data[0]
    /// empty only swaps the callback stored in data[6] in
    /// (`SetCallbackToStoredInData6`), so the sprite is still on screen for
    /// that frame and the destroy lands on the *next* call.  The ROM's own
    /// needle dump shows it: data[0] reads 0 for two frames, x2/y2 frozen
    /// (docs/regression-m857).
    pub(in crate::move_anim) fn step(&mut self) -> bool {
        if self.left < 0 {
            return false;
        }
        if self.left == 0 {
            self.left = -1;
            return true;
        }
        self.advance();
        true
    }

    /// The same call from a caller that destroys the sprite itself
    /// (`TranslateAnimHorizontalArc`): there is no stored callback, so the
    /// call that finds data[0] empty is already the last one.
    pub(in crate::move_anim) fn step_direct(&mut self) -> bool {
        if self.left <= 0 {
            return false;
        }
        self.advance();
        true
    }

    /// The sprite's placement plus the spawn frame's chained callback call:
    /// `CreateSpriteAndAnimate` runs the init callback and then one
    /// `AnimateSprite`, which is the call that lands on
    /// `StartAnimLinearTranslation` and its own immediate step
    /// (src/sprite.c:598-601).
    pub(in crate::move_anim) fn spawned(mut self, init: (i16, i16)) -> LinearFlight {
        self.init = init;
        self.step();
        self
    }
}

/// Feather Dance alternates between the near and far sides of an ellipse.
/// A quadrant transition can consume a callback without moving vertically.
#[derive(Clone, Copy, Debug)]
pub(super) struct Feather {
    pub init: (i16, i16),
    pub x: i32,
    pub fall: i32,
    pub behind: bool,
    angle: u8,
    speed: u8,
    step_y: i32,
    limit: i32,
    radii: [i32; 2],
    radius: usize,
    pause: bool,
}

impl Feather {
    pub(super) fn new(init: (i16, i16), angle: u8, speed: u8, step_y: i32, radii: i32, distance: i32) -> Self {
        Self {
            init, x: 0, fall: 0, behind: (64..192).contains(&angle),
            angle, speed, step_y, limit: distance * 256,
            radii: [radii & 255, (radii >> 8) & 255], radius: 0, pause: false,
        }
    }

    pub(super) fn step(&mut self) -> bool {
        if self.fall >= self.limit { return false; }
        if std::mem::take(&mut self.pause) { return true; }
        let a = self.angle;
        if self.fall != 0 && a & 63 == 0 {
            self.pause = a != 192;
            if a == 0 { self.radius ^= 1; }
        }
        if a & 63 != 0 { self.behind = (64..192).contains(&a); }
        self.x = firered_data::trig::sin_scaled(a, self.radii[self.radius]);
        self.fall += self.step_y;
        self.angle = a.wrapping_add(self.speed);
        true
    }
}

/// Superpower's rocks rise independently at 8.8 speed before being swept
/// along the attack vector. The second leg stores screen positions in 12.4.
#[derive(Clone, Copy, Debug)]
pub(super) struct PowerRock {
    pub start: (i32, i32),
    pub init: (i16, i16),
    pub tile: i32,
    pub left: i32,
    pub speed: i32,
    pub delta: (i32, i32),
    pub pos: (i32, i32),
}
impl PowerRock {
    pub(super) fn step(&mut self) -> bool {
        if self.left > 0 {
            self.pos.1 -= self.speed;
        } else if self.left == 0 {
            self.pos.1 = (self.pos.1 >> 8) * 16;
        } else {
            self.pos.0 += self.delta.0;
            self.pos.1 += self.delta.1;
        }
        self.left -= 1;
        (-8..=248).contains(&(self.pos.0 >> 4)) && (-8..=120).contains(&self.y())
    }

    fn y(&self) -> i32 { self.pos.1 >> if self.left >= 0 { 8 } else { 4 } }

    pub(super) fn offset(&self) -> (i32, i32) {
        ((self.pos.0 >> 4) - self.start.0, self.y() - self.start.1)
    }
}

/// Air Cutter's three projectiles follow the same path a few frames apart.
/// The first leg moves at constant speed. The next reverses acceleration
/// halfway through, overshoots, then stays on the last sample for 30 ticks.
#[derive(Debug, Clone, Copy)]
pub(super) struct AirWave {
    pub first_leg: i16,
    pub init_y: i16,
    pub subpriority: i32,
    speed: [i32; 2],
    turn: [i32; 2],
    acceleration: [i32; 2],
    age: i16,
}

impl AirWave {
    pub(super) fn new(first_leg: i16, init_y: i16, subpriority: i32, distance: [i32; 2], speed: [i32; 2]) -> Self {
        let travel = i32::from(first_leg) + 1;
        let turn = speed.map(|delta| delta.signum() * (delta.abs() * travel >> 8));
        // Q8.8 reciprocal of 1.75, applied after dividing the remaining
        // distance by sixteen. Keep the two integer truncations separate.
        let acceleration = std::array::from_fn(|i| {
            let dx = distance[i] - turn[i];
            dx.signum() * ((dx.abs() * 16 * (0x10000 / 448)) >> 8)
        });
        Self { first_leg, init_y, subpriority, speed, turn, acceleration, age: 0 }
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        let component = |i: usize| {
            if self.age <= self.first_leg {
                let speed = self.speed[i];
                return speed.signum() * (speed.abs() * i32::from(self.age) >> 8);
            }
            let t = (self.age - self.first_leg - 1).min(9);
            let rising = i32::from(t.min(4));
            let falling = i32::from(t.saturating_sub(4).max(0));
            let steps = rising * (rising + 1) / 2 + falling * (7 - falling) / 2;
            let delta = self.acceleration[i];
            self.turn[i] + delta.signum() * (delta.abs() * steps >> 8)
        };
        (component(0), component(1))
    }

    pub(super) fn lifetime(&self) -> i16 { self.first_leg + 41 }
}

/// The magnifier visits four corners, crosses the picture diagonally and
/// returns to the centre. Each new leg starts at the *rounded* previous end.
#[derive(Debug, Clone, Copy)]
pub(super) struct Magnifier {
    size: (i32, i32),
    leg: u8,
    base: (i32, i32),
    flight: LinearFlight,
    wait: u8,
    pub fade: u8,
}

impl Magnifier {
    pub(super) fn new((width, height): (i32, i32)) -> Self {
        let mut lens = Self {
            size: (width / 2 - 4, height / 2 - 4), leg: 0, base: (0, 0),
            flight: LinearFlight::default(), wait: 0, fade: 0,
        };
        lens.aim();
        lens
    }

    fn aim(&mut self) {
        let (x, y) = self.size;
        let (duration, target) = match self.leg {
            0 => (12, (x, y)),
            1 => (12, (x, -y)),
            2 => (12, (-x, y)),
            3 => (12, (-x, -y - 8)),
            4 => (24, (x, y)),
            _ => (6, (0, 0)),
        };
        self.flight = LinearFlight::new(duration, self.base, target);
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (self.base.0 + self.flight.x2, self.base.1 + self.flight.y2)
    }

    fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        if self.leg == 6 {
            self.fade += 1;
            if self.fade > 32 { return false; }
            *ctx.blend_eva = Some(16 - (self.fade + 1) / 2);
            *ctx.blend_evb = Some(self.fade / 2);
        } else if self.wait != 0 {
            self.wait -= 1;
            if self.wait == 0 { self.aim(); }
        } else if !self.flight.step_direct() {
            self.base = self.offset();
            self.flight = LinearFlight::default();
            self.leg += 1;
            self.wait = if self.leg < 5 { 5 } else { 1 };
        }
        true
    }
}

/// Shadow Ball uses signed 12.4 coordinates. It stops halfway, then
/// recalculates its velocity from the stopping point for the final leg.
#[derive(Debug, Clone, Copy)]
pub(in crate::move_anim) struct ShadowBall {
    delta: [i32; 2],
    position: [i32; 2],
    velocity: [i32; 2],
    travel: i32,
    pause: i32,
    finish: i32,
}

impl ShadowBall {
    pub(super) fn new(delta: [i32; 2], travel: i32, pause: i32, finish: i32) -> Self {
        let velocity = delta.map(|v| (v << 3) / travel.max(1));
        Self { delta, position: [0; 2], velocity, travel, pause, finish }
    }

    pub(super) fn step(&mut self) -> bool {
        if self.travel > 0 {
            self.travel -= 1;
        } else if self.pause > 0 {
            self.pause -= 1;
            if self.pause == 0 {
                for i in 0..2 {
                    self.velocity[i] = ((self.delta[i] << 4) - self.position[i]) / self.finish.max(1);
                }
            }
            return true;
        } else if self.finish > 0 {
            self.finish -= 1;
        } else {
            return false;
        }
        for i in 0..2 { self.position[i] += self.velocity[i]; }
        true
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (self.position[0] >> 4, self.position[1] >> 4)
    }
}

/// Bubble and Petal Dance add an ellipse to a linear path. The phase
/// accumulator keeps eight fractional bits even for integer increments.
#[derive(Debug, Clone, Copy)]
pub(super) struct OrbitFlight {
    pub flight: LinearFlight,
    radius: (i32, i32),
    phase: u16,
    speed: u16,
}

impl OrbitFlight {
    pub(super) fn launch(flight: LinearFlight, radius: (i32, i32), angle: u8,
                         speed: u16, native_frame_open: bool) -> Self {
        let mut path = Self { flight, radius, phase: u16::from(angle) << 8, speed };
        path.step();
        if !native_frame_open { path.step(); }
        path
    }

    fn step(&mut self) -> bool {
        if !self.flight.step_direct() { return false; }
        let angle = (self.phase >> 8) as u8;
        self.flight.x2 += firered_data::trig::sin_scaled(angle, self.radius.0);
        self.flight.y2 += firered_data::trig::cos_scaled(angle, self.radius.1);
        self.phase = self.phase.wrapping_add(self.speed);
        true
    }

    pub(super) fn petal_flipped(&self) -> bool {
        !(64..192).contains(&(self.phase >> 8))
    }
}

/// Each projectile samples the shared sine timer once at birth. Its half-wave
/// then advances independently, discarding overshoot on each sign change.
#[derive(Debug, Clone, Copy)]
pub(in crate::move_anim) struct WaveFlight {
    pub(in crate::move_anim) flight: LinearFlight,
    phase: u8,
    amplitude: i32,
}

impl WaveFlight {
    pub(in crate::move_anim) const DURATION: i32 = 30;

    pub(in crate::move_anim) fn image_age(&self) -> u32 {
        // The first flight step and BeginAnim share the initializer.
        (Self::DURATION - self.flight.left - 1) as u32
    }

    pub(in crate::move_anim) fn new(flight: LinearFlight, phase: u8, amplitude: i32) -> Self {
        let (phase, amplitude) = if phase > 127 {
            (phase - 127, -amplitude)
        } else {
            (phase, amplitude)
        };
        Self { flight, phase, amplitude }
    }

    pub(in crate::move_anim) fn step(&mut self) -> bool {
        if !self.flight.step_direct() {
            return false;
        }
        self.flight.y2 += firered_data::trig::sin_scaled(self.phase, self.amplitude);
        self.phase += 7;
        if self.phase > 127 {
            self.phase = 0;
            self.amplitude = -self.amplitude;
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::move_anim) struct FlashingSpark {
    pub(super) flight: Option<LinearFlight>,
    pub(in crate::move_anim) init: (i16, i16),
    pub(in crate::move_anim) left: i32,
    pub(in crate::move_anim) radius: i32,
    pub(in crate::move_anim) angle: u8,
    pub(in crate::move_anim) increment: u8,
    pub(in crate::move_anim) blink_divisor: u16,
    pub(in crate::move_anim) tile: i32,
    pub(in crate::move_anim) offset: (i32, i32),
    pub(in crate::move_anim) hidden: bool,
}

impl FlashingSpark {
    pub(in crate::move_anim) fn step(&mut self) -> bool {
        self.offset = (firered_data::trig::sin_scaled(self.angle, self.radius),
                       firered_data::trig::cos_scaled(self.angle, self.radius));
        if let Some(flight) = &mut self.flight {
            flight.advance();
            self.offset.0 += flight.x2;
            self.offset.1 += flight.y2;
        }
        self.angle = self.angle.wrapping_add(self.increment);
        // The retail signed remainder helper returns zero on division by zero.
        if self.blink_divisor == 0 || u16::from(self.angle) % self.blink_divisor == 0 {
            self.hidden = !self.hidden;
        }
        self.left -= 1;
        self.left >= 0
    }
}

/// AnimThrowProjectile's state (battle_anim_mons.c:1463-1480): the linear
/// flight plus `TranslateAnimHorizontalArc`'s own angle and sine.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::move_anim) struct ArcFlight {
    pub(in crate::move_anim) flight: LinearFlight,
    /// data[5]: the arc's amplitude in pixels (negative arcs upward).
    pub(in crate::move_anim) amplitude: i32,
    /// data[6]: `0x8000 / speed`, the per-call angle advance.
    pub(in crate::move_anim) angle_step: i32,
    /// data[7]: the running angle, s16 like the ROM's own field.
    pub(in crate::move_anim) angle: i32,
}

impl ArcFlight {
    /// Pin Missile samples the following point to face along the tangent.
    /// Only x2/y2 and the rotation survive the lookahead. The translation
    /// accumulators and the arc phase still advance once per callback.
    pub(super) fn face_next_point(&mut self) {
        let mut next = *self;
        if next.step() {
            let dx = next.flight.x2 - self.flight.x2;
            let dy = next.flight.y2 - self.flight.y2;
            self.flight.rot = Some(arc_tan2_neg(dx, dy).wrapping_add(0xC000));
            self.flight.x2 = next.flight.x2;
            self.flight.y2 = next.flight.y2;
        }
    }

    pub(in crate::move_anim) fn new(
        speed: i32,
        init: (i16, i16),
        start: (i32, i32),
        dest: (i32, i32),
        amplitude: i32,
    ) -> ArcFlight {
        Self::unstepped(speed, start, dest, amplitude).spawned(init)
    }

    pub(super) fn unstepped(speed: i32, start: (i32, i32), dest: (i32, i32), amplitude: i32) -> Self {
        let flight = LinearFlight::new(speed, start, dest);
        ArcFlight {
            flight,
            amplitude,
            angle_step: 0x8000 / speed.max(1),
            angle: 0,
        }
    }

    /// InitAnimArcTranslation's own two words (`data[6] = 0x8000 / speed`,
    /// `data[7] = 0`) hold from the start: `AnimThrowProjectile` sets them
    /// before the spawn frame's chained step runs.
    pub(in crate::move_anim) fn spawned(mut self, init: (i16, i16)) -> ArcFlight {
        self.flight.init = init;
        self.step();
        self
    }

    /// One `AnimThrowProjectile_Step` call: `TranslateAnimHorizontalArc` runs
    /// the linear half first — whose "done" destroys the sprite with no arc
    /// update — then advances the angle and adds the sine to y2.
    pub(in crate::move_anim) fn step(&mut self) -> bool {
        if !self.flight.step_direct() {
            return false;
        }
        self.angle = (self.angle as i16).wrapping_add(self.angle_step as i16) as i32;
        let sine = firered_data::trig::sin_scaled((self.angle >> 8) as u8, self.amplitude);
        self.flight.y2 = (self.flight.y2 as i16).wrapping_add(sine as i16) as i32;
        true
    }
}

/// `AnimSlidingKick` / `AnimSlidingKick_Step` (battle_anim_fight.c:547-577):
/// LOW KICK's and ROLLING KICK's foot.  Unlike the `SlideMon` family — whose
/// sprites are invisible utilities that push a *battler* around — this one flies
/// itself: the init lays an `InitAnimLinearTranslation` walk over the sprite's
/// own `x` (`data[1]` is `sprite->x` and `data[2]` `sprite->x + args[2]`, while
/// `data[3]` and `data[4]` are *both* `sprite->y`, so the flight is horizontal
/// only) and every step then waves the sprite's `y2` by
/// `Sin(data[7] >> 8, args[5])`, the phase advancing `args[4]` a call.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::move_anim) struct SlidingKick {
    pub(in crate::move_anim) flight: LinearFlight,
    /// data[5]: the wave's amplitude (`args[5]`; both call sites pass 0).
    pub(in crate::move_anim) amplitude: i32,
    /// data[6]: the phase's per-call step (`args[4]`).
    pub(in crate::move_anim) wave: i32,
    /// data[7]: the running phase, s16 like the ROM's own field.
    pub(in crate::move_anim) angle: i32,
    /// This call's `Sin(data[7] >> 8, data[5])`, which the ROM *adds* to the
    /// `y2` the walk has just written (`sprite->y2 += …`, not an assignment).
    /// The walk leaves 0 there — its y delta is empty — so what rides the
    /// sprite is this term alone, but it is still an add on top of the walk.
    pub(in crate::move_anim) sine: i32,
}

impl SlidingKick {
    pub(in crate::move_anim) fn new(flight: LinearFlight, amplitude: i32, wave: i32) -> SlidingKick {
        SlidingKick {
            flight,
            amplitude,
            wave,
            angle: 0,
            sine: 0,
        }
    }

    /// The placement plus the creation frame's own callback call:
    /// `CreateSpriteAndAnimate` runs one `AnimateSprite` right after the init
    /// callback, which is why the ROM's dump has the foot at `x2 = 5` (its
    /// first write of LOW KICK's 40 px) on the very frame it is made, with
    /// `data[0]` already 7 and `data[7]` already 160 (M1032 §1).
    pub(in crate::move_anim) fn spawned(mut self, init: (i16, i16)) -> SlidingKick {
        self.flight.init = init;
        self.call();
        self
    }

    /// One `AnimSlidingKick_Step` call.  The ROM's order is the walk first —
    /// `AnimTranslateLinear` writes `x2`/`y2` and decrements `data[0]`, and
    /// returns TRUE when `data[0]` was already empty, with no write at all —
    /// and only *then* the wave, so the call that destroys the sprite is also
    /// the one that does not touch `y2` or the phase.
    pub(in crate::move_anim) fn call(&mut self) -> bool {
        if self.flight.left <= 0 {
            return false;
        }
        self.flight.advance();
        // `data[7] >> 8` is an arithmetic shift on the ROM's *s16* field; the
        // table index is the low byte of that, like `sprite_rot`'s own read.
        let index = ((self.angle as i16) >> 8) as u8;
        let sine = firered_data::trig::sin_scaled(index, self.amplitude);
        self.sine = (self.flight.y2 as i16).wrapping_add(sine as i16) as i32;
        self.angle = (self.angle as i16).wrapping_add(self.wave as i16) as i32;
        true
    }
}

/// C's integer division on s16 sprite data: it truncates toward zero, where
/// Rust's `/` floors.  `AnimSleepLetterZ_Step`'s `data[4] / 10` is the ported
/// caller (a foe attacker's Z walks `data[4]` down through the negatives).
pub(in crate::move_anim) fn div_trunc(a: i32, b: i32) -> i32 {
    let q = a.abs() / b.abs();
    if (a < 0) == (b < 0) {
        q
    } else {
        -q
    }
}

/// `Random()` (src/random.c:10-14): the global LCG's high halfword.  Both the
/// script side (`MoveAnim::random`) and the sprite callbacks (`AnimMiniTwinkling
/// Star`'s two draws) take it from the same stream, so the state is shared —
/// `AnimCtx::random` reaches the same word.
pub(in crate::move_anim) fn lcg_random(state: &mut u32) -> i32 {
    *state = state.wrapping_mul(1_103_515_245).wrapping_add(24_691);
    ((*state >> 16) & 0xFFFF) as i32
}

/// `InitAnimLinearTranslation`'s `u16 xDelta = abs(x) << 8; xDelta /= speed;`
/// then `if (movingLeft) xDelta |= 1` (battle_anim_mons.c:994-1008) — both
/// truncations matter, the low bit is the direction, not precision.
pub(in crate::move_anim) fn linear_delta(delta: i32, speed: i32, fractional_bits: u8) -> i32 {
    let shifted = ((delta.abs() << fractional_bits) as u16) as i32;
    let quotient = if speed == 0 { 0 } else { shifted / speed };
    let quotient = (quotient as u16) as i32;
    if delta < 0 {
        quotient | 1
    } else {
        quotient & !1
    }
}

/// `InitSpriteDataForLinearTranslation`'s own quotient
/// (battle_anim_mons.c:977-987): `s16 x = (dest - start) << 8;` then
/// `data[1] = x / data[0]`.  Both truncations are the ROM's — the *s16* on the
/// shifted difference and C's division toward zero — and both show up in the
/// real machine: SLAM's foe leg ((32 << 8) / 3 = 2730) lands on 31 px after
/// three calls, and MUD_SLAP's ((-10 << 8) / 3 = -853) floors its way back
/// (-4, -7, -10) because `>> 8` rounds *down* while the quotient rounds toward
/// zero (M1031 §1).
pub(in crate::move_anim) fn linear_step(delta: i32, frames: i32) -> i32 {
    let quotient = ((delta << 8) as i16 as i32) / frames.max(1);
    (quotient as i16) as i32
}

/// One `TranslateSpriteLinearByIdFixedPoint` call's accumulator half
/// (battle_anim_mons.c:635-649): `data[3] += data[1]` in the ROM's own *s16*
/// `data[]`, and the value written onto the mon is `data[3] >> 8` — an
/// arithmetic shift, so a negative accumulator rounds down (that is what makes
/// DOUBLE_EDGE's `y2` walk 9, 7, 4, 2, 0 rather than 10, 8, 5, 3, 0).
pub(in crate::move_anim) fn slide_accumulate(acc_x: &mut i32, acc_y: &mut i32, dx: i32, dy: i32) -> (i32, i32) {
    *acc_x = (*acc_x + dx) as i16 as i32;
    *acc_y = (*acc_y + dy) as i16 as i32;
    (*acc_x >> 8, *acc_y >> 8)
}

/// What a [`SpriteMachine::SlideMon`] sprite does once its `data[0]` runs out
/// — the three members of the family differ here (and only here and in the
/// accumulator's seed).
#[derive(Debug, Clone, Copy)]
pub(in crate::move_anim) enum SlideEnd {
    /// `SlideMonToOffset` (:525): `StoreSpriteCallbackInData6(sprite,
    /// DestroyAnimSprite)`, so the call that finds `data[0]` empty only
    /// installs it (no write, the mon stays where the walk left it) and the
    /// one after it destroys the sprite.
    Offset,
    /// `SlideMonToOffsetAndBack` (:555-558): the same two calls, the second
    /// of them `SlideMonToOffsetAndBack_End` — which snaps the mon's sub-pixel
    /// back to zero, but only when `args[5]` asked for it (`data[6]`).
    Back { back: bool },
    /// `SlideMonToOriginalPos_Step` (:470-490): its own callback clears the
    /// axes `args[1]` names (`data[7]`'s low byte: 0 both, 1 x only, 2 y
    /// only) and destroys the sprite on the *same* call.
    OriginalPos { dir: i32 },
}

/// AnimGreenStar's three native sprites share only visibility and the final
/// join. Parent/children still receive independent callbacks in sprite order.
#[derive(Debug,Clone,Copy)]
pub(in crate::move_anim) struct GreenStarParticle {pub(in crate::move_anim) left:i16,pub(in crate::move_anim) frac:i16,pub(in crate::move_anim) y2:i16,pub(in crate::move_anim) hidden:bool,pub(in crate::move_anim) dummy:bool}
impl GreenStarParticle {
    pub(in crate::move_anim) fn advance(&mut self,speed:i16) {
        let delta=self.frac.wrapping_add(speed);
        self.y2=self.y2.wrapping_sub(delta>>8);
        self.frac=delta&0xff;
        self.left=self.left.wrapping_sub(1);
        if self.left == -1 {self.hidden=true;self.dummy=true;}
    }
}
#[derive(Debug,Clone)]
pub(in crate::move_anim) struct GreenStarGroup {pub(in crate::move_anim) parts:[GreenStarParticle;3],pub(in crate::move_anim) speed:i16,pub(in crate::move_anim) revealed:u8,pub(in crate::move_anim) waiting:bool,pub(in crate::move_anim) freed:bool}
impl GreenStarGroup {
    pub(in crate::move_anim) fn new(left:i16,speed:i16)->Self {
        let p=GreenStarParticle {left,frac:0,y2:0,hidden:true,dummy:false};
        let mut parts=[p;3];parts[0].hidden=false;
        Self {parts,speed,revealed:0,waiting:false,freed:false}
    }
    pub(in crate::move_anim) fn step(&mut self,part:usize)->bool {
        if self.freed {return false;}
        if part==0 {
            if self.waiting {
                if self.parts[1].dummy&&self.parts[2].dummy {self.freed=true;return false;}
            } else {
                self.parts[0].advance(self.speed);
                if self.revealed==0&&self.parts[0].y2 < -8 {self.parts[1].hidden=false;self.revealed=1;}
                if self.revealed==1&&self.parts[0].y2 < -16 {self.parts[2].hidden=false;self.revealed=2;}
                self.waiting=self.parts[0].dummy;
            }
        } else if !self.parts[part].hidden&&!self.parts[part].dummy {
            self.parts[part].advance(self.speed);
        }
        true
    }
}

/// The native image runner for the finite image tables used by PRESENT.
/// The extracted frame words are the original ANIMCMD_FRAME operands;
/// ObjectAnimation preserves BeginAnim/ContinueAnim's previous-frame END flag.
#[derive(Debug, Clone)]
pub(in crate::move_anim) struct SpriteImage {
    pub(in crate::move_anim) state: firered_data::object_animation::ObjectAnimation,
    pub(in crate::move_anim) commands: Vec<[i16; 2]>,
}
impl SpriteImage {
    pub(in crate::move_anim) fn new(template: &str) -> Self {
        Self::new_variant(template, 0)
    }
    pub(in crate::move_anim) fn new_variant(template: &str, variant: usize) -> Self {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared()
            .template(template).expect("native sprite template");
        let frames = gfx.variants.get(variant).unwrap_or(&gfx.variants[0]);
        let mut commands: Vec<_> = frames.iter().map(|f|
            [f.off as i16, (f.dur | (i32::from(f.hf) << 6) | (i32::from(f.vf) << 7)) as i16]
        ).collect();
        commands.push([if gfx.loops { -2 } else { -1 }, 0]);
        let mut image = Self {state: Default::default(), commands};
        // CreateSpriteAndAnimate calls the initializer, then AnimateSprite.
        image.advance();
        image
    }
    pub(in crate::move_anim) fn advance(&mut self) {
        self.state.advance(&self.commands, false).expect("native sprite image program");
    }
}

/// Item bag callbacks from battle_anim_effects_1.c:3009-3103. The path's
/// packed bytes, truncating signed division, and last (59/60) position are
/// observable; a generic linear flight does not have these semantics.
#[derive(Debug, Clone)]
pub(in crate::move_anim) struct PresentBag {
    pub(in crate::move_anim) data: [i16; 8],
    pub(in crate::move_anim) position: (i16, i16),
    pub(in crate::move_anim) origin: (i16, i16),
    pub(in crate::move_anim) y2: i16,
    pub(in crate::move_anim) landed: bool,
    pub(in crate::move_anim) restart_affine: bool,
    pub(in crate::move_anim) init: (i16, i16),
}
impl PresentBag {
    pub(in crate::move_anim) fn new(start: (i16, i16), target: (i16, i16), partner: bool, init: (i16, i16)) -> Self {
        let mut data = [0; 8];
        data[3] = if partner {1} else {3};
        data[4] = 60;
        data[5] = ((i32::from(start.0) << 8) | i32::from(start.1)) as i16;
        data[6] = ((i32::from(target.0) << 8) | i32::from(target.1)) as i16;
        data[7] = 60 << 8;
        Self {data,position:start,origin:start,y2:0,landed:false,restart_affine:false,init}
    }
    pub(in crate::move_anim) fn step(&mut self) -> bool {
        self.restart_affine = false;
        if self.landed {
            // AnimItemSteal_Step2 starts the second affine table before ++.
            self.restart_affine = self.data[0] == 10;
            self.data[0] += 1;
            return self.data[0] <= 50;
        }
        self.data[0] += self.data[3] * 128 / self.data[4];
        if self.data[0] >= 128 {self.data[1] += 1; self.data[0] = 0;}
        self.y2 = firered_data::trig::sin_scaled((self.data[0] + 128) as u8, i32::from(30 - self.data[1] * 8)) as i16;
        let start_x = i32::from((self.data[5] >> 8) as u8);
        let start_y = i32::from(self.data[5] as u8);
        let end_x = match (self.data[6] >> 8) as u8 {0 => -32, 255 => DISPLAY_WIDTH + 32, x => i32::from(x)};
        let end_y = i32::from(self.data[6] as u8);
        let total = self.data[7] >> 8;
        let current = self.data[7] & 255;
        self.position = (((end_x-start_x) as i16 as i32 * i32::from(current) / i32::from(total) + start_x) as i16,
            ((end_y-start_y) as i16 as i32 * i32::from(current) / i32::from(total) + start_y) as i16);
        if current + 1 == total {
            self.y2 = 0; self.data[0] = 0; self.landed = true;
        } else {self.data[7] = (total << 8) | (current + 1);}
        true
    }
}

/// Sprite destroy-decision machines (decomp sprite callback ports).
/// `step()` is one callback invocation; it runs once per frame starting the
/// frame after spawn (CreateSpriteAndAnimate runs the init callback and
/// `immediate` machines one first step on the spawn frame itself).
#[derive(Debug, Clone)]
pub(in crate::move_anim) enum SpriteMachine {
    SpitUpOrb { delta: (i16, i16), age: i16, duration: i16 },
    FlashingHitSplat { age: u8, hidden: bool, init: (i16, i16) },
    SwallowOrb { init: (i16, i16), velocity: i16, y2: i16 },
    Recycle { age: u8, top_offset: i16 },
    /// AnimLightWall fades the wall in, rotates palette entries 1..8
    /// sixteen times and holds the visual count through the cleanup.
    LightWall { age: u8, init: (i16, i16), first_eva: u8 },
    TrickBag(trick_bag::Bag),
    CuttingSlice(cutting_slice::Slice),
    BatonPass(baton_pass::Ball),
    SafariProjectile(safari::Projectile),
    AffineOnMon { init: (i16, i16), store_destroy: bool },
    FallingAngerMark { init: (i16, i16), wait: u8, falling: u8, y2: i16, direction: i16 },
    Conversion { init: (i16, i16) },
    Conversion2 { sprite: conversion2::Sprite, image: SpriteImage, init: (i16, i16), actor_pic_delta: i16 },
    PresentBag(PresentBag),
    /// AnimPresentHealParticle's init is itself its first upward callback.
    PresentHeal {count:i16,velocity:i16,y2:i16,image:SpriteImage,init:(i16,i16)},
    /// AnimSpriteOnMonPos, used by PRESENT's explosion and blue-star tails.
    PresentOnMon {image:SpriteImage,init:(i16,i16)},
    /// effects_3.c:2405-2492. One counted parent, two uncounted children;
    /// children skip the random initializer and wait for the parent reveals.
    GreenStar {
        group: std::sync::Arc<std::sync::Mutex<GreenStarGroup>>,
        part: usize,
        init: (i16, i16),
        oam: Option<GreenStarParticle>,
    },
    ConstrictBinding {released:bool,repeats:i32,restart:bool,init:(i16,i16)},
    DizzyDuck { init: (i16, i16), tick: i32, speed: i32, height: i32 },
    WeatherBallUp { start_y: i32, dx: i32, dy: i32, vx: i32, vy: i32 },
    /// DoHorizontalLunge/DoVerticalDip: TranslateSpriteLinearById adds vel
    /// to the anchor mon's x2/y2 for `leg` frames, then the
    /// Reverse*Direction callback flips vel and mirrors back.
    Lunge {
        leg: i32,
        left: i32,
        reversed: bool,
        stored_callback: bool,
        vel: i32,
        vertical: bool,
        /// Which mon the decomp moves: attacker for Lunge, args[2] for Dip.
        target_side: i32,
    },
    /// AnimWavyMusicNotes_Step: a note flies from the attacker's anchor at a
    /// fixed velocity (sixteenths of a pixel a frame) and dies once it leaves
    /// the screen — x outside [-16, 256], y outside [-16, 128]
    /// (battle_anim_effects_1.c:5381-5410).
    MusicNote { x: i32, y: i32, vx: i32, vy: i32, tick: i32, palette: i32, delay: i32 },
    Barrage { arc: ArcFlight, tick: u8 },
    Hailstone { tick: i16, steps: i16, impact: Option<(i16, i16)> },
    HailImpact { tick: u8 },
    HelpingHand { tick: i32, direction: i32, init: (i16, i16) },
    BouncingRock { tick: u8, drift: i32, init: (i16, i16) },
    /// Affine/anim-table terminated templates (RunStoredCallbackWhenAffine
    /// AnimEnds / AnimSpriteOnMonPos) — fixed table durations.
    Fixed { total: u32, age: u32 },
    PlacedFixed { total: u32, age: u32, init: (i16, i16) },
    FlyBall(takeoff::Ball),
    Tornado(takeoff::Tornado),
    DiveSplash { tick: i32, init: (i16, i16) },
    RisingBubble { samples: u32, age: u32, init: (i16, i16) },
    Bite {
        dx: i16,
        dy: i16,
        steps: i16,
        count: i16,
        outward: bool,
        acc_x: i16,
        acc_y: i16,
        x2: i32,
        y2: i32,
        init: (i16, i16),
    },
    Lick {
        anim_left: u8,
        stage: u8,
        timer: u8,
        flashes: u8,
        hidden: bool,
        init: (i16, i16),
    },
    HornHit {
        x_q7: i32,
        y_q7: i32,
        dx_q7: i32,
        dy_q7: i32,
        left: i32,
        x2: i32,
        y2: i32,
        init: (i16, i16),
    },
    BowMon {
        slot: usize,
        player: bool,
        phase: u8,
        d0: i32,
        rot: i32,
    },
    ViceGrip {
        flight: LinearFlight,
        age: u32,
        total: u32,
    },
    SlashSlice {
        anim_left: u8,
        d0: u8,
        d1: u8,
        hidden: bool,
        init: (i16, i16),
    },
    StompFoot {
        phase: u8,
        wait: i32,
        flight: LinearFlight,
    },
    Raindrop {
        steps: u8,
        x2: i32,
        y2: i32,
    },
    /// AnimFlatterConfetti: data[3] hits 31.
    Confetti { init: (i16, i16), tile: i32, dir: i32, vx: i32, vy: i32, tick: i32 },
    /// AnimSimplePaletteBlend: invisible sprite destroyed by its step the
    /// first frame it observes !gPaletteFade.active.
    FadeBound,
    /// AnimComplexPaletteBlend: args[1] frames between args[2] palette
    /// toggles, then Step2 waits for the fade singleton to go idle.
    ComplexBlend(battle_palette::ComplexBlend),
    /// AnimEruptionLaunchRock: the launched rock, destroyed once it leaves
    /// the screen (battle_anim_fire.c:862-970).  EruptionLaunchRocks spawns
    /// these from its task.
    EruptionRock(eruption::Rock),
    FallingRock(eruption::FallingRock),
    /// Task-created Skill Swap orb: no init-time translation callback.
    SkillSwapOrb(ArcFlight),
    PinMissile(ArcFlight),
    Bonemerang { arc: ArcFlight, origin: (i32, i32), base: (i32, i32), returning: bool },
    Sharpen { timer: u8, period: u8, hidden: bool, init: (i16, i16) },
    Spikes { arc: ArcFlight, resting: u8 },
    Magnifier(Magnifier),
    AirWave(AirWave),
    BlockX { tick: u8 },
    WhirlwindLine { tick: u16, duration: u16, phase: u16, direction: i32, init: (i16, i16) },
    LeechSeed { arc: ArcFlight, landed: u8 },
    SwirlingDirt { tick: i32, duration: i32, rise: i32, spin: i32, radius: i32, init: (i16, i16) },
    NeedleArm { origin: (i32, i32), velocity: (i32, i32), left: i32, rotation: u16 },
    KnockOff { tick: u8, direction: i32 },
    FallingCoin { tick: u8, direction: i32, init: (i16, i16) },
    Sword { tick: u8, init: (i16, i16) },
    DriftingBubble { speed: (i32, i32), ticks: i32 },
    SprayDroplet { velocity: (i32, i32), offset: (i32, i32), ticks: u8, init: (i16, i16) },
    SludgeSplinter(poison::Splinter),
    Ingrain { init: (i16, i16), tick: i32, duration: i32, orbit: Option<(i32, i32)> },
    Gas(poison::Gas),
    Smog(poison::Cloud),
    /// AnimVoltTackleBolt (battle_anim_electric.c:1078-1086): the bolt lives
    /// thirteen callbacks and then frees its slot in the task's live count.
    VoltBolt { left: u32 },
    /// AnimRoarNoiseLine (battle_anim_effects_3.c:1036-1054): the roar/growl
    /// noise line drifts `data[0]`/256 px a frame in x and `data[1]`/256 in y
    /// from the attacker's own coordinates, and is destroyed when its
    /// fourteen-frame counter runs out (`if (++data[5] == 14)`).
    NoiseLine {
        frac_x: i32,
        frac_y: i32,
        vx: i32,
        vy: i32,
        x2: i32,
        y2: i32,
        left: u32,
    },
    /// `StartAnimLinearTranslation`'s own flight (AnimTranslateStinger,
    /// AnimWaterGunDroplet): the sprite walks `data[0]` calls of its deltas
    /// to the destination its init callback parked in data[2]/data[4] and
    /// then runs the callback stored in data[6] (`DestroyAnimSprite`).
    BellNote { flight: LinearFlight, tile: i32, palette: usize },
    VoiceRing(LinearFlight),
    LinearFlight(LinearFlight),
    HyperBeam { flight: LinearFlight, angle: u8, priority: i32 },
    PowerRock(PowerRock),
    SuperpowerOrb { hold: u8, flight: LinearFlight },
    PsychoBoost { init: (i16, i16), rise: u8 },
    RockScatter {
        init: (i16, i16),
        amplitude: i32,
        tick: u8,
        offset: (i32, i32),
    },
    ChargingParticle { delay: u8, flight: LinearFlight },
    ElectricBoltSegment { tile: i32, wide: bool, ticks: u8 },
    ThunderWave { ticks: u8, right_half: bool },
    Electricity { init: (i16, i16), tile: i32, remaining: i32 },
    ElectricOrb { init: (i16, i16), left: i32, period: i32, blink: i32, hidden: bool },
    FlashingSpark(FlashingSpark),
    StaticSpark { init: (i16, i16), rotation: u8, remaining: i32 },
    Gust(gust::Gust),
    LeafParticle(razor_leaf::LeafParticle),
    WebThread { flight: LinearFlight, angle: u8, amplitude: i32 },
    WaveFlight(WaveFlight),
    BubbleFlight { path: OrbitFlight, burst: u8 },
    Petal { path: OrbitFlight, priority: Option<i32> },
    ShadowBall(ShadowBall),
    AuroraRing(LinearFlight),
    StartFlight(LinearFlight),
    InwardSpiral { start_angle: u8, tick: u8 },
    TriAttack { flight: LinearFlight, tick: i32 },
    Snow(snow::Snow),
    IceCrystalHit { flash: Option<u8>, init: (i16, i16) },
    SineWaveProjectile {
        arc: ArcFlight, origin: (i32, i32), same_side: bool, blink: u8, hidden: bool,
    },
    /// AnimCrossChopHand / `AnimCrossChopHand_Step`
    /// (battle_anim_fight.c:512-536): the hand starts on the *target* (every
    /// anim sprite is created there, src/battle_anim.c:395-399), sets off 20 px
    /// to the side args[2] picks (`sprite->hFlip = 1` for the second one) and
    /// 20 up, flies that leg over thirty callbacks, holds eleven, and then
    /// flies the last eight across to the *mirror* of where it started:
    /// `AnimCrossChopHand_Step` lays the second flight from `x + x2` to
    /// `x - x2`, so it covers `-2 * x2` and swings the hand over the mon to
    /// its far side, with `DestroyAnimSprite` stored behind it.
    CrossChop {
        /// 0 = the flight out, 1 = the eleven-call hold, 2 = the flight across.
        phase: u8,
        /// Phase 1's own `++data[5] == 11` counter.
        hold: i32,
        flight: LinearFlight,
        /// Where the first leg left the *base*: `AnimCrossChopHand_Step` folds
        /// `sprite->x2` into `sprite->x` before laying the second leg, and the
        /// port's renderer keeps the creation-time base, so the move has to ride
        /// here (the sprite's `x` is a snapshot).
        carry: (i16, i16),
    },
    /// `gSlidingKickSpriteTemplate` — AnimSlidingKick / `_Step`
    /// (battle_anim_fight.c:547-577): LOW KICK's and ROLLING KICK's foot rides
    /// the target (the sprite is created on its X_2/Y_PIC_OFFSET and
    /// `InitSpritePosToAnimTarget(sprite, TRUE)` only adds args[0]/args[1]) and
    /// slides *itself* `args[2]` px over `args[3]` calls, `args[2]` negated for
    /// a foe attacker, with its `y2` waving on `Sin(data[7] >> 8, args[5])`.
    SlidingKick(SlidingKick),
    /// AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510): the
    /// fist or foot lands somewhere inside args[0]'s battler picture (the
    /// random draw plus args[2]'s anim frame, which is `Random() % 5` when the
    /// script passes a negative) and counts args[1] callbacks down before
    /// destroying itself.  The `gBasicHitSplatSpriteTemplate` it also creates
    /// (data[7]) is not in `gAnimVisualTaskCount` — it cannot hold a
    /// `waitforvisualfinish` — and it sits behind the fist
    /// (`subpriority + 1`), where the ROM's own frames show no ink of its
    /// own; the port draws the fist only.
    FistFootRandomPos {
        left: i32,
        /// The placement's random x/y jitter (`x2`/`y2` on the ROM's sprite).
        jitter: (i16, i16),
    },
    /// AnimThrowProjectile (battle_anim_mons.c:1463-1480): the linear flight
    /// above plus `TranslateAnimHorizontalArc`'s own sine.
    ArcFlight(ArcFlight),
    /// AnimEndureEnergy_Step (battle_anim_effects_1.c:4827-4840): the Endure
    /// spark sits on its battler and rises — `data[0]` counts frames, resets
    /// once it passes `data[1]` (= args[3]) and drops the base a pixel, and
    /// the sprite dies once its own anim table has ended (24 frames plus the
    /// `ANIMCMD_END` call, :1652-1659).  `dy` is the pixels it has risen (the
    /// ROM moves `sprite->y`).
    Endure {
        count: i32,
        period: i32,
        dy: i32,
        anim_left: u32,
        /// The placement its init callback left (`sprite->x/y`).
        init: (i16, i16),
    },
    /// The `SlideMonToOffset*` / `SlideMonToOriginalPos` family: an invisible
    /// utility sprite walks its *battler* along
    /// `TranslateSpriteLinearByIdFixedPoint` (battle_anim_mons.c:635-649) —
    /// `data[0]` calls of the `data[1]`/`data[2]` sub-pixel deltas that
    /// `InitSpriteDataForLinearTranslation` (:977-987) computed, each of them
    /// writing the accumulator's high half onto the mon's `x2`/`y2`.
    ///
    /// One machine covers all three templates because the ROM's own bodies are
    /// the same walk with two knobs: where the accumulator starts (0 for
    /// `...ToOffset`, the mon's `x2 << 8` for `...AndBack` — which is why the
    /// two agree frame for frame on the *step* and disagree on where they
    /// begin) and what `data[0]` running out does.  `...ToOriginalPos` is the
    /// third shape: its accumulator starts at 0 too, but its own `_Step` adds
    /// the mon's starting `x2`/`y2` back on (`data[5]`/`data[6]`) and clears
    /// the axes `args[1]` names instead of installing a stored callback.
    SlideMon {
        /// Which of the script's two sprites slides (ANIM_ATTACKER/…_TARGET).
        side: i32,
        /// data[0]: the calls left before the end call (see [`SlideEnd`]).
        left: i32,
        /// data[1]/data[2]: `InitSpriteDataForLinearTranslation`'s per-call
        /// deltas (its s16 quotient).
        dx: i32,
        dy: i32,
        /// data[3]/data[4]: the sub-pixel accumulators, s16 like the ROM's.
        acc_x: i32,
        acc_y: i32,
        /// data[5]/data[6]: what `...ToOriginalPos` adds back onto the
        /// accumulator's high half — the mon's own `x2`/`y2` as they stood
        /// when the sprite was made.  Zero for the other two, whose walk is
        /// absolute.
        base_x: i32,
        base_y: i32,
        end: SlideEnd,
    },
    /// AnimFlyingSandCrescent (battle_anim_rock.c:484-523): the crescent
    /// crosses the screen at args[1]/256 px a frame (dropping args[2]/256)
    /// and dies at x + x2 outside [-32, DISPLAY_WIDTH + 32].
    FlyingSand { init: (i16, i16), vx: i32, vy: i32, tick: i32 },
    /// `RunStoredCallbackWhenAffineAnimEnds` (battle_anim_mons.c:701-705) with
    /// a stored destroy: the hit-splat family's four affine-driven callbacks
    /// (battle_anim_normal.c:911-969) leave the sprite's life to its own affine
    /// animation, whose variant an argument picked at creation.  The call that
    /// finds `affineAnimEnded` only installs the stored callback, so the
    /// destroy lands one call later — or `timer` calls later for
    /// `AnimHitSplatPersistent`'s `DestroyAnimSpriteAfterTimer`.
    SplatAffine {
        swapped: bool,
        /// `InitSpritePosToAnimAttacker`/`…Target`'s placement (args[0]
        /// through `SetAnimSpriteInitialXOffset`, args[1] on top) relative to
        /// the anchor the sprite renders from.
        init: (i16, i16),
        /// `AnimHitSplatRandom`'s own `x2`/`y2` (`Random() % 48 - 24` and
        /// `Random() % 24 - 12`): the sprite's `offset()`.  Zero for the other
        /// three.
        jitter: (i16, i16),
        /// `AnimHitSplatPersistent`'s `data[0]` (`args[4]`): with the timer
        /// stored, `DestroyAnimSpriteAfterTimer` (battle_anim_flying.c:533-545)
        /// destroys on the call that finds it `<= 0`.
        timer: Option<i32>,
    },
    /// AnimCrossImpact (battle_anim_normal.c:971-981): the cross-impact art is
    /// placed like a splat and then hands the sprite to `WaitAnimForDuration`
    /// with `data[0] = args[3]` — destroyed on the call that finds the counter
    /// 0, like `Countdown`, but it carries the placement its own init callback
    /// left.
    CrossImpact {
        left: i32,
        init: (i16, i16),
    },
    /// `AnimMovePowderParticle` / `_Step` (battle_anim_effects_1.c:2227-2261):
    /// Sleep Powder, Stun Spore and Poison Powder share this one particle.  It
    /// keeps the position `Cmd_createsprite` gave it (the target's own origin)
    /// plus args[0]/args[1], falls by `data[2] >> 8` a call while `data[2]`
    /// takes args[3] (a sub-pixel speed, s16 like the ROM's own `data[]`), and
    /// waves on `Sin(data[5], args[4])` with the angle advancing args[5] a call
    /// (`& 0xFF`) — the amplitude goes *negative* when the attacker is on the
    /// enemy side.  `data[0] = args[2]` counts the calls down; the call that
    /// finds it 0 destroys the sprite.
    PowderParticle {
        left: i32,
        speed: i32,
        /// data[2]: the sub-pixel y accumulator (s16).
        acc: i32,
        /// data[3]: `args[4]`, mirrored by the attacker's side.
        amplitude: i32,
        /// data[4]: the per-call angle step (`args[5]`).
        wave: i32,
        /// data[5]: the running angle, 0..255.
        angle: i32,
        /// The last reported `sprite->x2` / `sprite->y2` (the ROM writes both
        /// *before* stepping their own state).
        x2: i32,
        y2: i32,
    },
    /// `AnimStringWrap` / `_Step` (battle_anim_bug.c:283-307): String Shot's
    /// string ball sits on the target (`SetAverageBattlerPositions(target, 0,
    /// …)`, i.e. `BATTLER_COORD_X`/`Y` — the *centre* — with args[0] mirrored
    /// by the attacker's side, args[1] and 8 more for a player target), blinks
    /// (every third call flips `invisible`) and dies on its 51st call.
    StringWrap {
        /// data[0]: the blink counter (`++ … == 3`).
        blink: i32,
        /// data[1]: the call counter (`++ … == 51` destroys).
        age: i32,
        hidden: bool,
        init: (i16, i16),
    },
    /// `TranslateSpriteLinearFixedPoint` (battle_anim_mons.c:576-590) with the
    /// state `AnimGrantingStars` leaves it (battle_anim_effects_1.c:4159-4171):
    /// the star walks by a *constant* per-call delta — the delta came from
    /// args[3]/args[4] into `data[1]`/`data[2]` (eighths of a pixel), so Cosmic
    /// Power's two stars (`…, 0, 0, 32, 60`) only rise 1px every eight calls —
    /// for `data[0]` = args[5] calls.  The call that finds the counter empty
    /// installs the destroy `AnimGrantingStars` stored in `data[6]` and the one
    /// after it runs: the sprite is on screen for one more call, the same
    /// two-call tail `LinearFlight` has.
    LinearFixedPoint {
        image: SpriteImage,
        /// data[0]: the calls left before the stored callback is installed.
        left: i32,
        /// data[1]/data[2]: the per-call deltas (s16, like the ROM's `data[]`).
        vx: i32,
        vy: i32,
        /// data[3]/data[4]: the sub-pixel accumulators.
        acc_x: i32,
        acc_y: i32,
        swapped: bool,
        x2: i32,
        y2: i32,
        init: (i16, i16),
    },
    /// `AnimVoltTackleOrbSlide` / `_Step` (battle_anim_electric.c:900-926): Volt
    /// Tackle's orb lands on the attacker (`BATTLER_COORD_X_2` /
    /// `Y_PIC_OFFSET`) and grows in place — `case 0`'s `++data[1] > 40` — and
    /// then slides `data[7]` = ±16px a call (the attacker's *own mon sprite*
    /// slides with it, which the port carries as the anchor's `x2`), destroyed
    /// the call `(u16)(x + 80) > 400`: the player's orb leaves the right edge at
    /// +320, a foe's the left at -80.
    VoltOrbSlide {
        /// data[0]: 0 while the orb grows, 1 while it slides.
        state: i32,
        /// data[1]: the growth's counter.
        gate: i32,
        /// data[7]: the slide's step, negative for a foe attacker.
        step: i32,
        /// The orb's live x, starting on the attacker's `X_2`.
        x: i32,
        /// That starting x — the anchor the renderer adds to the sprite's own
        /// offsets, so the drift is measured from here.
        start_x: i32,
    },
    /// `AnimSleepLetterZ` / `_Step` (battle_anim_effects_1.c:4242-4273): REST's
    /// letter Z is planted on the attacker (args[0] to the right for a player
    /// attacker, to the left for a foe's, args[1] down) and drifts: `y2 =
    /// -(data[0] / 40)` with `data[0]` accumulating `data[1]` = 1, 2, 3 … a call
    /// (the Z rises, ever faster) and `x2 = data[4] / 10` with `data[4]` taking
    /// `data[3] * 2` a call — +1 for a player attacker, -1 for a foe's, whose
    /// copy also starts the mirrored affine anim.  `++data[1] > 60` destroys
    /// the sprite on its 61st call.
    SleepLetterZ {
        /// data[0]: the rise accumulator (the call numbers' own run-sum).
        rise: i32,
        /// data[1]: the call counter.
        age: i32,
        /// data[3]: +1 (player attacker) or -1 (foe), the drift's direction.
        drift: i32,
        /// data[4]: the drift accumulator.
        acc: i32,
        x2: i32,
        y2: i32,
        /// `SetSpriteCoordsToAnimAttackerCoords` + args[0]/args[1]: the anchor
        /// offset the two of them leave (args[0] flips for a foe attacker).
        init: (i16, i16),
    },
    /// `AnimYawnCloud` / `_Step` (battle_anim_effects_3.c:3459-3486) over its
    /// two position helpers (:3441-3457): the cloud starts on the *attacker*
    /// and walks to the *target* — the spot `Cmd_createsprite` planted it on —
    /// over a fixed 64 calls with `x`/`y` read back from the sixteenths-of-a-
    /// pixel accumulators, while `y2 = Sin(angle, 8)` waves it (`angle =
    /// data[0] * 8 & 0xFF`, an eight-pixel wave with a 32-call period).  Past
    /// its 58th call it flashes: every second call bumps `data[2]`, sets
    /// `invisible = data[2] & 1`, and the call that takes it past 3 destroys
    /// the sprite.
    YawnCloud {
        /// data[0]: the call counter.
        age: i32,
        /// data[1]: the two-call gate the flash runs on.
        flash: i32,
        /// data[2]: the flash counter.
        count: i32,
        /// data[4]/data[5]: the position accumulators (1/16 px).
        acc_x: i32,
        acc_y: i32,
        /// data[6]/data[7]: the per-call steps (`(dest - start) << 4 / 64`).
        step_x: i32,
        step_y: i32,
        /// `sprite->x` / `y` as `UpdateYawnCloudPosition` leaves them.
        x: i32,
        y: i32,
        y2: i32,
        hidden: bool,
        /// `InitYawnCloudPosition`'s startX/startY (the attacker's own coords),
        /// the origin the renderer's anchor-relative placement is measured from.
        start: (i16, i16),
        /// The anchor-relative placement that start leaves (`start` minus the
        /// anchor the sprite renders from).
        init: (i16, i16),
    },
    /// `AnimWishStar` / `_Step` (battle_anim_effects_3.c:2077-2113): the star
    /// enters from the edge *opposite* the attacker — `x = -16` for a foe
    /// attacker, `DISPLAY_WIDTH + 16` for the player's — at y = 0, then flies
    /// by `data[0] += 72` → `x2 = ∓(data[0] >> 4)` and `data[1] += 16` →
    /// `y2 += data[1] >> 8`, dropping a mini twinkling star every third call,
    /// and dies once `x + x2 + 32` leaves the screen.  That test is on a `u32`,
    /// so the player's star — whose `x2` walks *past* the left edge — is
    /// destroyed the call the sum goes negative, while a foe's crosses
    /// `DISPLAY_WIDTH + 64` the ordinary way.
    WishStar {
        /// data[0]: the x accumulator (72 a call).
        acc_x: i32,
        /// data[1]: the y accumulator (16 a call).
        acc_y: i32,
        /// data[2]: the call counter (a mini star every third).
        age: i32,
        x2: i32,
        y2: i32,
        /// The sprite's own absolute x/y (`AnimWishStar`'s edge, and 0).
        x: i32,
        y: i32,
        /// A foe attacker's star walks `x2` *positive* (in from the left
        /// edge); the player's walks it negative, in from the right one.
        mirrored: bool,
        /// What the mini stars are born from: this sprite's own anchor-relative
        /// placement, its side, and its sheet tag.
        init: (i16, i16),
        side: i32,
        tag: i32,
    },
    /// `AnimMiniTwinklingStar` / `_Step` (battle_anim_effects_3.c:2115-2160):
    /// the starlets `AnimWishStar_Step` drops every third call.  Their init
    /// draws one of the gold-stars sheet's two 8x8 bottom tiles (`oam.tileNum
    /// += 4`, or 5 unless `Random() & 3 == 0`) and sets `y2` to `Random() & 7`,
    /// negated when that is above 3; the step blinks them every second call for
    /// their first 30, flips the blink the other way through 30-60, and
    /// `DestroySprite` — not `DestroyAnimSprite`: `CreateSpriteAndAnimate` never
    /// counted them in `gAnimVisualTaskCount` — ends it on the 61st call.
    MiniStar {
        /// data[0]: the call counter.
        age: i32,
        /// data[1]: the blink's own counter.
        blink: i32,
        hidden: bool,
        /// The `Random() & 7` (negated above 3) `AnimMiniTwinklingStar` parks
        /// in `sprite->y2`.
        y2: i32,
    },
    /// `AnimRockTomb` / `AnimRockTomb_Step` (battle_anim_rock.c:715-744): ROCK
    /// TOMB's four falling rocks.  `Cmd_createsprite` plants each of them on
    /// the target's own `X_2`/`Y_PIC_OFFSET` (src/battle_anim.c:397-400) and
    /// the init callback only writes `x2` = args[0]; args[1] is *not* a
    /// placement — the ROM parks it in `data[2]` as the parabola's base y,
    /// `data[3]` launches from `-args[2]`, `data[0]` accelerates it by 3, 4,
    /// 5 … a call and `data[1]` = args[3] is how many calls the landed rock
    /// then stays up.  The creation frame's own call (`CreateSpriteAndAnimate`
    /// chains an `AnimateSprite` behind the init) already runs the first
    /// `…_Step`, so `sprite_machine` seeds the state one call in.
    RockTomb {
        /// data[2]: the base y the parabola rides on (args[1]).
        base: i32,
        /// data[3]: the running offset — `y2 = base + acc` while it is *not*
        /// zero (s16 like the ROM's own `data[]`).
        acc: i32,
        /// data[0]: the per-call acceleration, `++`'d every parabola call.
        accel: i32,
        /// data[1]: the frames counted down once `acc` has been clamped to 0;
        /// the call that takes it to 0 destroys the sprite.
        hold: i32,
        /// `sprite->y2` as the last parabola call left it (the hold leaves it
        /// where the clamp put it).
        y2: i32,
        /// The placement the init callback leaves: `sprite->x` is the raw
        /// `X_2` the renderer's anchor already supplies, `sprite->y` the raw
        /// `Y_PIC_OFFSET` — with args[0] riding `x2` and args[1] only entering
        /// through `y2`, i.e. `(args[0], 0)` here.
        init: (i16, i16),
    },
    /// `AnimRedX` / `AnimRedX_Step` (src/battle_anim_psychic.c:781-800):
    /// `gRedXSpriteTemplate`, the red X IMPRISON stamps on its user and ROCK
    /// TOMB leaves over its target.  The init callback only re-places the
    /// sprite when args[0] is 0 (the attacker's own `X_2`/`Y_PIC_OFFSET`;
    /// `Cmd_createsprite` plants every sprite on the *animation target*,
    /// src/battle_anim.c:397-400) and parks args[1] in `data[0]`; the step then
    /// blinks `invisible` on `data[1] & 1` over the last ten calls and destroys
    /// the sprite when `data[1] == data[0]`, so it is on screen `args[1]` frames
    /// and the call after them destroys it (M1051).
    RedX {
        /// data[0]: args[1], the call the sprite dies on.
        timer: i32,
        /// data[1]: the call counter, 0 on the creation frame's own call.
        age: i32,
        /// `sprite->invisible` as the last step left it.
        hidden: bool,
    },
    FistFoot {
        left: i32,
        init: (i16, i16),
    },
    TerrainOrMonShake {
        delta: i32,
        timer: i32,
        delay: i32,
        left: i32,
        kind: i32,
        who: i32,
        val: i32,
    },
    Pencil { age: i32, strokes: i32, init: (i16, i16) },
    ThoughtBubble { tick: u32, wait: u32, init: (i16, i16), task_child: bool },
    ReversalOrb { tick: i32, start: i32, duration: i32, priority: i32, wait_signal: bool },
    OrbScatter { tick: i32, start: (i32, i32), velocity: (i32, i32) },
    ScentPetal { init: (i16, i16), tick: i32, right: bool },
    Spore { init: (i16, i16), tick: i32, start: i32, duration: i32 },
    PinkHeart { tick: i32, speed: i32, arc: i32, phase: i32 },
    SweatDrop { tick: i32, dx: i32 },
    FirePlume { tick: i32, lifetime: i32, travel: i32, dx: i32, dy: i32 },
    FireOrbit(fire::Flame),
    Outrage { tick: i32, duration: i32, vx: i32, vy: i32, blink: i32 },
    PainSplit { age: u8, y: i32, vy: i32, bounced: bool, height: i32 },
    DestinyShadow { tick: i32, velocity: (i32, i32) },
    Whirlpool { init: (i16, i16), tick: i32, lifetime: i32, phase_step: i32, radius: i32, speed: i32 },
    RapidSpin { init: (i16, i16), tick: i32, phase_step: i32, start: i32, end: i32, speed: i32 },
    DanceOrb { tick: i32, angle: u8 },
    WindDrift { tick: i32, init: (i16, i16), phase: i32, speed: i32, amplitude: i32, delta: i32 },
    Moonlight { tick: i32, sparkle: bool, init: (i16, i16), released: bool },
    DancingNote { tick: i32, x: i32, vx: i32, dy: i32 },
    MilkBottle { tick: i32 },
    SoftBoiled { tick: i32, init: (i16, i16), y: i32, upper: bool, released: bool },
    IceBall { arc: ArcFlight, impact: u8 },
    IceShard { tick: i32, vx: i32, vy: i32 },
    BlackSmoke { tick: i32, speed: i32, duration: i32 },
    DrumNote { tick: i32, dir: i32, phase: i32, palette: i32 },
    DrumHand { tick: i32, x: i16 },
    LockOn(lock_on::Reticle),
    Protect { tick: i32, hold: i32, init: (i16, i16), dir: i32 },
    FalseSwipe { tick: i32, init: (i16, i16), moving: bool },
    Guillotine { tick: i32, reverse: bool },
    MeanLookEye { tick: i32 },
    CurseNail { tick: i32, dir: i32 },
    CurseGhost { tick: i32, dir: i32 },
    Meteor { init: (i16, i16), delta: (i32, i32), duration: i32, tick: i32 },
    BulletSeed { flight: LinearFlight, tick: i32, bounce: i32, speed: i32, pan: i32 },
    Twister { init: (i16, i16), tick: i32, duration: i32, rise: i32, angle: u8,
              speed: u8, radius: i32, accelerate: i32 },
    WaterPulse(water::Pulse),
    PulseDrop { tick: i32, velocity: (i32, i32) },
    PulseBubble { tick: i32, duration: i32, rise: i32, speed: i32, radius: i32, init: (i16, i16) },
    WaterJet { order: usize },
    WaterImpact { age: u8 },
    SpeedDust { age: u8, phase: u8 },
    Feather(Feather),
    Overheat { init: (i16, i16), velocity: (i32, i32), tick: i32, duration: i32 },
    LeafTrail { age: u8 },
    MudSport { init: (i16, i16), tick: i32, y: i32, dir: i32 },
    WispOrb { init: (i16, i16), tick: i32, dir: i32, flight: LinearFlight, lead: bool },
    WispFire { tick: i32, start: i32 },
    ConfuseRayBounce { init: (i16, i16), flight: LinearFlight, tick: i32, travel: i32 },
    ConfuseRaySpiral { tick: i32 },
    Spotlight { init: (i16, i16), tick: i32, hold: i32, sway: bool },
    PerishNote { init: (i16, i16), tick: i32, phase: i32, drop: i32, velocity: i32, bounces: i32 },
    Hands { init: (i16, i16), dir: i32, tick: i32, cycles: i32, clap: bool },
    Exclamation { init: (i16, i16), tick: i32, interval: i32, count: i32 },
    SpinningLimb { tick: i32, spin: i32 },
    GrudgeFlame { angle: i32, bob: i32, tick: u8 },
    JaggedNote { tick: i32, delta: (i32, i32), tile: i32 },
    MimicOrb { age: i32, flight: LinearFlight },
    LetterZ {
        age: i32,
        dx: i32,
        dy: i32,
        acc_x: i32,
        acc_y: i32,
        x0: i32,
        x2: i32,
        y2: i32,
        init: (i16, i16),
    },
    RedHeartProjectile {
        flight: LinearFlight,
        angle: u8,
    },
    ParticleBurst {
        vx: i32,
        amp: i32,
        angle: i32,
        acc_x: i32,
        x2: i32,
        y2: i32,
        hidden: bool,
    },
    RedHeartRising {
        wait: i32,
        swapped: bool,
        speed: i32,
        acc_y: i32,
        angle: i32,
        x2: i32,
        y2: i32,
        hidden: bool,
        init: (i16, i16),
    },
    ElectricPuff {
        image: SpriteImage,
        swapped: bool,
        init: (i16, i16),
    },
}

impl SpriteMachine {
    /// Runs one callback step; returns false when DestroyAnimSprite fired.
    /// `affine_ended` is the sprite's own affine runner's flag as of the *start*
    /// of this frame (the ROM's `AnimateSprites` calls the callback before
    /// `AnimateSprite`, so a callback only ever sees the previous frame's
    /// result).
    pub(in crate::move_anim) fn step(&mut self, ctx: &mut AnimCtx, affine_ended: bool) -> bool {
        match self {
            Self::SpitUpOrb { age, duration, .. } => {
                *age += 1;
                *age <= *duration
            }
            Self::FlashingHitSplat { age, hidden, .. } => {
                *hidden = !*hidden;
                let prev = *age;
                *age = age.saturating_add(1);
                prev <= 12
            }
            Self::SwallowOrb { init, velocity, y2 } => {
                *y2 -= *velocity >> 8;
                *velocity -= 96;
                i32::from(init.1) + i32::from(*y2) <= 0
            }
            Self::LightWall { age, first_eva, .. } => {
                *age += 1;
                let eva = if *age == 1 { *first_eva } else {
                    (*age + 1).min(13).min(58u8.saturating_sub(*age))
                };
                *ctx.blend_eva = Some(eva);
                *ctx.blend_evb = Some(16 - eva);
                if (14..=44).contains(age) && *age % 2 == 0 {
                    *ctx.sprite_palette_rotation = (*ctx.sprite_palette_rotation + 1) & 7;
                }
                // The BG clear spans two extra VBlanks. Concurrent sparkles
                // retain their OAM and animation counters through both.
                if *age == 58 {
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 3 });
                }
                *age < 60
            }
            Self::Recycle { age, .. } => {
                *age += 1;
                // AnimRecycle_Step changes one coefficient every two callbacks.
                // Each fade takes 64 callbacks, with ten at full opacity between them.
                let (eva, evb) = match *age {
                    1..=64 => {
                        let change = *age / 2;
                        (change.div_ceil(2), 16 - change / 2)
                    }
                    65..=74 => (16, 0),
                    75..=138 => {
                        let change = (*age - 74) / 2;
                        (16 - change.div_ceil(2), change / 2)
                    }
                    _ => return false,
                };
                *ctx.blend_eva = Some(eva);
                *ctx.blend_evb = Some(evb);
                true
            }
            SpriteMachine::BatonPass(ball) =>
                ball.step(&mut ctx.picture_matrix[ctx.attacker_slot], &mut ctx.picture_alpha[ctx.attacker_slot]),
            SpriteMachine::TrickBag(bag) => bag.step(affine_ended),
            SpriteMachine::SafariProjectile(projectile) => projectile.step(ctx.safari.as_mut().expect("Safari projectile owner")),
            // RunStoredCallbackWhenAffineAnimEnds installs DestroySpriteAndMatrix.
            // AnimSpriteOnMonPos calls it directly on the first END observation.
            SpriteMachine::AffineOnMon {store_destroy,..} => !affine_ended || std::mem::take(store_destroy),
            SpriteMachine::FallingAngerMark { wait, falling, y2, .. } => {
                if *wait != 0 {
                    *wait -= 1;
                } else {
                    *falling += 1;
                    *y2 += i16::from(*falling) * 128 >> 8;
                }
                *y2 <= 64
            }
            SpriteMachine::Conversion { .. } => *ctx.arg7 as i16 != -1,
            SpriteMachine::Conversion2 {sprite,image,actor_pic_delta,..} => {
                let actor = &ctx.battlers[ctx.attacker_slot];
                let alive = sprite.step([actor.coord_x() as i16, (actor.coord_y() as i16).wrapping_add(*actor_pic_delta)]);
                if alive {
                    image.state.paused = sprite.paused;
                    image.state.advance(&image.commands, true).expect("native Conversion 2 image program");
                }
                alive
            }
            SpriteMachine::PresentBag(bag) => bag.step(),
            SpriteMachine::PresentHeal {count,velocity,y2,image,..} => {
                *count = count.wrapping_add(1);
                *y2 = velocity.wrapping_mul(*count);
                if image.state.ended {false} else {image.advance(); true}
            }
            SpriteMachine::PresentOnMon {image,..} => {
                if image.state.ended || affine_ended {false} else {image.advance(); true}
            }
            SpriteMachine::GreenStar {group,part,..}=>group.lock().unwrap().step(*part),
            SpriteMachine::DizzyDuck { tick, .. } => {
                *tick += 1;
                *tick <= 40
            }
            SpriteMachine::WeatherBallUp { start_y, dx, dy, vx, vy } => {
                *dx += *vx;
                *dy += *vy;
                *vy = (*vy + 1).min(-20);
                *start_y + *dy / 10 >= -32
            }
            SpriteMachine::Lunge {
                leg,
                left,
                reversed,
                stored_callback,
                vel,
                vertical,
                target_side,
            } => {
                if *left > 0 {
                    *left -= 1;
                    let anchor = ctx.anchor_mut(*target_side);
                    if *vertical {
                        anchor.y2 += *vel;
                    } else {
                        anchor.x2 += *vel;
                    }
                    true
                } else if !*stored_callback {
                    // TranslateSpriteLinearById installs the stored callback;
                    // ReverseHorizontalLungeDirection or Destroy runs next time.
                    *stored_callback = true;
                    true
                } else if !*reversed {
                    *reversed = true;
                    *stored_callback = false;
                    *left = *leg;
                    *vel = -*vel;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::Endure {
                count,
                period,
                dy,
                anim_left,
                ..
            } => {
                *count += 1;
                if *count > *period {
                    *count = 0;
                    *dy -= 1;
                }
                *dy -= *count;
                *anim_left = anim_left.saturating_sub(1);
                *anim_left > 0
            }
            SpriteMachine::SlideMon {
                side,
                left,
                dx,
                dy,
                acc_x,
                acc_y,
                base_x,
                base_y,
                end,
            } => {
                if *left > 0 {
                    *left -= 1;
                    let (x, y) = slide_accumulate(acc_x, acc_y, *dx, *dy);
                    let anchor = ctx.anchor_mut(*side);
                    anchor.x2 = x + *base_x;
                    anchor.y2 = y + *base_y;
                    true
                } else {
                    match end {
                        // SlideMonToOriginalPos_Step's own `data[0] == 0` half:
                        // the same call clears the axes args[1] picked and
                        // destroys the sprite.
                        SlideEnd::OriginalPos { dir } => {
                            let anchor = ctx.anchor_mut(*side);
                            if *dir == 0 || *dir == 1 {
                                anchor.x2 = 0;
                            }
                            if *dir == 0 || *dir == 2 {
                                anchor.y2 = 0;
                            }
                            false
                        }
                        SlideEnd::Offset | SlideEnd::Back { .. } => {
                            if *left == 0 {
                                // TranslateSpriteLinearByIdFixedPoint's own
                                // else branch: the call that finds data[0]
                                // empty only installs the stored callback
                                // (`SetCallbackToStoredInData6`), so the destroy
                                // still waits a frame.
                                *left = -1;
                                true
                            } else {
                                if let SlideEnd::Back { back: true } = end {
                                    // SlideMonToOffsetAndBack_End: the battler
                                    // returns to its resting sub-pixel.
                                    let anchor = ctx.anchor_mut(*side);
                                    anchor.x2 = 0;
                                    anchor.y2 = 0;
                                }
                                false
                            }
                        }
                    }
                }
            }
            SpriteMachine::SplatAffine { swapped, timer, .. } => {
                if *swapped {
                    // The stored callback is in place: `DestroyAnimSprite`
                    // (Basic/Random/OnMonEdge) or `DestroyAnimSpriteAfterTimer`
                    // (Persistent — `if (sprite->data[0]-- <= 0)`), whose
                    // post-decrement means the call that finds the counter 0 is
                    // the one that destroys the sprite.
                    return match timer {
                        None => false,
                        Some(left) => {
                            if *left <= 0 {
                                false
                            } else {
                                *left -= 1;
                                true
                            }
                        }
                    };
                }
                if affine_ended {
                    // RunStoredCallbackWhenAffineAnimEnds: install the stored
                    // callback and stay up this frame.
                    *swapped = true;
                }
                true
            }
            // AnimCrossImpact: `WaitAnimForDuration` with `data[0] = args[3]`,
            // destroyed on the call that finds the counter 0 — the same
            // machine as `Countdown`, but its init callback left the sprite at
            // `InitSpritePosToAnim…(sprite, TRUE)`'s placement.
            SpriteMachine::CrossImpact { left, .. } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::PowderParticle {
                left,
                speed,
                acc,
                amplitude,
                wave,
                angle,
                x2,
                y2,
            } => {
                if *left > 0 {
                    *left -= 1;
                    // The ROM writes the two offsets *first*, from the state as
                    // it stands, and only then advances the accumulator and the
                    // angle (`data[2] += data[1]`, `data[5] = (data[5] +
                    // data[4]) & 0xFF`).
                    *y2 = ((*acc as i16) >> 8) as i32;
                    *acc = (*acc as i16).wrapping_add(*speed as i16) as i32;
                    *x2 = firered_data::trig::sin_scaled((*angle & 0xFF) as u8, *amplitude);
                    *angle = (*angle + *wave) & 0xFF;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::StringWrap {
                blink,
                age,
                hidden,
                ..
            } => {
                *blink += 1;
                if *blink == 3 {
                    *blink = 0;
                    *hidden = !*hidden;
                }
                *age += 1;
                *age != 51
            }
            SpriteMachine::LinearFixedPoint {
                image, left,
                vx,
                vy,
                acc_x,
                acc_y,
                swapped,
                x2,
                y2,
                ..
            } => {
                image.advance();
                if *left > 0 {
                    *left -= 1;
                    // `data[3] += data[1]` on s16 fields, then `>> 8`: the
                    // accumulators wrap like the ROM's own `data[]`.
                    *acc_x = (*acc_x as i16).wrapping_add(*vx as i16) as i32;
                    *acc_y = (*acc_y as i16).wrapping_add(*vy as i16) as i32;
                    *x2 = *acc_x >> 8;
                    *y2 = *acc_y >> 8;
                    true
                } else if !*swapped {
                    // SetCallbackToStoredInData6 — the stored destroy runs on
                    // the next call, so this one keeps the sprite up.
                    *swapped = true;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::VoltOrbSlide {
                state,
                gate,
                step,
                x,
                ..
            } => match *state {
                0 => {
                    *gate += 1;
                    if *gate > 40 {
                        *state += 1;
                    }
                    true
                }
                _ => {
                    *x += *step;
                    ctx.anchor_mut(ANIM_ATTACKER).x2 += *step;
                    // `(u16)(sprite->x + 80) > 400`: the sum is truncated to a
                    // u16 *before* the compare, so a foe's orb, whose x runs
                    // negative, trips it on the wrap like the player's does on
                    // the far edge.
                    ((*x + 80) as u16) <= 400
                }
            },
            SpriteMachine::SleepLetterZ {
                rise,
                age,
                drift,
                acc,
                x2,
                y2,
                ..
            } => {
                // The ROM assigns both offsets from the state as it stands and
                // only then advances it, and the divisions truncate toward zero
                // (C's `/`, unlike Rust's `/` for negatives — `drift` is -1 for
                // a foe attacker's Z).
                *y2 = -div_trunc(*rise, 0x28);
                *x2 = div_trunc(*acc, 10);
                *acc += *drift * 2;
                *rise += *age;
                *age += 1;
                *age <= 60
            }
            SpriteMachine::YawnCloud {
                age,
                flash,
                count,
                acc_x,
                acc_y,
                step_x,
                step_y,
                x,
                y,
                y2,
                hidden,
                ..
            } => {
                *age += 1;
                let angle = (*age * 8) & 0xFF;
                *acc_x = (*acc_x as i16).wrapping_add(*step_x as i16) as i32;
                *acc_y = (*acc_y as i16).wrapping_add(*step_y as i16) as i32;
                *x = *acc_x >> 4;
                *y = *acc_y >> 4;
                *y2 = firered_data::trig::sin_scaled(angle as u8, 8);
                if *age > 58 {
                    *flash += 1;
                    if *flash > 1 {
                        *flash = 0;
                        *count += 1;
                        *hidden = *count & 1 == 1;
                        if *count > 3 {
                            return false;
                        }
                    }
                }
                true
            }
            SpriteMachine::WishStar {
                acc_x,
                acc_y,
                age,
                x2,
                y2,
                x,
                y: _,
                mirrored,
                init,
                side,
                tag,
            } => {
                *acc_x += 72;
                *x2 = if *mirrored { *acc_x >> 4 } else { -(*acc_x >> 4) };
                *acc_y += 16;
                *y2 = (*y2 as i16).wrapping_add((*acc_y >> 8) as i16) as i32;
                *age += 1;
                if *age % 3 == 0 {
                    // CreateSpriteAndAnimate(&gMiniTwinklingStarSpriteTemplate,
                    // x + x2, y + y2, subpriority + 1) — the starlet is drawn
                    // from the same anchor as this sprite, so its own
                    // placement is this one's plus the drift, and its rank is
                    // one behind the parent's (battle_anim_effects_3.c:2103-2107).
                    let mut child = AnimSprite::mini_star(*side, *tag,
                        (init.0 + *x2 as i16, init.1 + *y2 as i16), ctx.sprite_subpriority + 1);
                    child.init_mini_star(ctx.random(), ctx.random(), true);
                    ctx.spawned.push(child);
                }
                (*x + *x2 + 32) as u32 <= (DISPLAY_WIDTH + 64) as u32
            }
            SpriteMachine::MiniStar { age, blink, hidden, .. } => {
                *age += 1;
                if *age < 30 {
                    *blink += 1;
                    if *blink == 2 {
                        *hidden = !*hidden;
                        *blink = 0;
                    }
                } else {
                    if *blink == 2 {
                        *hidden = false;
                    }
                    if *blink == 3 {
                        *hidden = true;
                        *blink = -1;
                    }
                    *blink += 1;
                }
                *age <= 60
            }
            SpriteMachine::RedX { timer, age, hidden } => red_x_step(timer, age, hidden),
            SpriteMachine::FistFoot { left, .. } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::TerrainOrMonShake { delta, timer, delay, left, kind, who, val } => {
                if *left > 0 {
                    *left -= 1;
                    if *timer > 0 {
                        *timer -= 1;
                    } else {
                        *timer = *delay;
                        *val += *delta;
                        *delta = -*delta;
                        if *kind == 1 {
                            ctx.bg_scroll[1] = *val as i16;
                        } else if *kind >= 2 {
                            let apply = |b: &mut BattlerAnchor, v: i32, k: i32| {
                                if k == 2 { b.x2 = v; } else { b.y2 = v; }
                            };
                            if *who == 2 || *who == 0 { apply(&mut ctx.battlers[ctx.attacker_slot], *val, *kind); }
                            if *who == 2 || *who != 0 { apply(&mut ctx.battlers[ctx.target_slot], *val, *kind); }
                        }
                    }
                    true
                } else {
                    *val = 0;
                    if *kind == 1 {
                        ctx.bg_scroll[1] = 0;
                    } else if *kind >= 2 {
                        let apply = |b: &mut BattlerAnchor, k: i32| {
                            if k == 2 { b.x2 = 0; } else { b.y2 = 0; }
                        };
                        if *who == 2 || *who == 0 { apply(&mut ctx.battlers[ctx.attacker_slot], *kind); }
                        if *who == 2 || *who != 0 { apply(&mut ctx.battlers[ctx.target_slot], *kind); }
                    }
                    false
                }
            }
            SpriteMachine::ThoughtBubble { tick, wait, task_child, .. } => {
                *tick += 1;
                *tick <= *wait + 18 - u32::from(*task_child)
            }
            SpriteMachine::ReversalOrb { tick, duration, wait_signal, .. } => {
                *tick += 1;
                if *wait_signal { *ctx.arg7 as i16 != -1 } else { *tick < 2 * *duration }
            }
            SpriteMachine::OrbScatter { tick, start, velocity } => {
                *tick += 1;
                let x = start.0 + velocity.0 * *tick;
                let y = start.1 + velocity.1 * *tick;
                (-16..=256).contains(&x) && (-16..=160).contains(&y)
            }
            SpriteMachine::ScentPetal { tick, .. } => {
                *tick += 1;
                *tick * 5 <= DISPLAY_WIDTH
            }
            SpriteMachine::Spore { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::PinkHeart { tick, phase, .. } => {
                *tick += 1;
                if *tick == 24 { *phase = ctx.random() % 180; }
                *tick <= 54
            }
            SpriteMachine::FlyBall(ball) => ball.step(),
            SpriteMachine::Tornado(tornado) => tornado.advance(),
            SpriteMachine::DiveSplash { tick, .. } => {
                *tick += 1;
                *tick < 24
            }
            SpriteMachine::FireOrbit(flame) => flame.step(),
            SpriteMachine::Outrage { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::PainSplit { age, y, vy, bounced, height } => {
                *age += 1;
                *y += *vy >> 8;
                if !*bounced && *y > *height {
                    *bounced = true;
                    *vy = (-*vy / 3) * 2;
                }
                *vy += 128;
                *age < 19
            }
            SpriteMachine::DestinyShadow { tick, .. } => {
                *tick += 1;
                *tick <= 95
            }
            SpriteMachine::Whirlpool { tick, lifetime, .. } => {
                *tick += 1;
                *tick <= *lifetime
            }
            SpriteMachine::RapidSpin { tick, start, end, speed, .. } => {
                *tick += 1;
                let y = *start + *tick * *speed;
                if *start > *end { y >= *end } else { y <= *end }
            }
            SpriteMachine::DanceOrb { tick, angle } => {
                *angle = angle.wrapping_sub((1 + *tick / 6) as u8);
                *tick += 1;
                *tick <= 81
            }
            SpriteMachine::WindDrift { tick, speed, .. } => {
                *tick += 1;
                let dx = *tick * *speed;
                dx > -(DISPLAY_WIDTH + 32) && dx < DISPLAY_WIDTH + 24
            }
            SpriteMachine::Moonlight { tick, released, .. } => {
                *tick += 1;
                !*released
            }
            SpriteMachine::DancingNote { tick, .. } => {
                *tick += 1;
                *tick <= 47
            }
            SpriteMachine::MilkBottle { tick } => {
                *tick += 1;
                *tick <= 103
            }
            SpriteMachine::SoftBoiled { tick, y, released, .. } => {
                if *released { return false; }
                if *tick < 51 {
                    *y -= (896 - 32 * *tick) >> 8;
                }
                *tick += 1;
                *released = *ctx.arg7 as i16 == -1;
                true
            }
            SpriteMachine::IceBall { arc, impact } => {
                if arc.step() { return true; }
                *impact += 1;
                *impact <= 18
            }
            SpriteMachine::IceShard { tick, .. } => {
                *tick += 1;
                *tick <= 20
            }
            SpriteMachine::BlackSmoke { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::DrumNote { tick, .. } => {
                *tick += 1;
                *tick <= 40
            }
            SpriteMachine::DrumHand { tick, .. } => {
                *tick += 1;
                *tick < 9
            }
            SpriteMachine::LockOn(reticle) => reticle.step(ctx),
            SpriteMachine::Protect { tick, hold, .. } => {
                *tick += 1;
                *tick < *hold + 20
            }
            SpriteMachine::PerishNote { tick, drop, velocity, bounces, .. } => {
                *tick += 1;
                // The falling notes first orbit for 121 callbacks, then
                // pause for eleven callbacks while starting the half turn.
                if *tick > 132 {
                    *drop += *velocity;
                    *velocity += 1;
                    if *drop > 48 && *velocity > 0 {
                        *velocity = *bounces - 5;
                        *bounces += 1;
                    }
                }
                *bounces < 4
            }
            SpriteMachine::Spotlight { tick, hold, .. } => {
                *tick += 1;
                *tick <= 43 + *hold
            }
            SpriteMachine::Hands { tick, cycles, clap, .. } => {
                *tick += 1;
                *tick < if *clap { 12 * *cycles } else { 32 + 14 * *cycles }
            }
            SpriteMachine::Exclamation { tick, interval, count, .. } => {
                *tick += 1;
                *tick < *interval * (2 * *count - 1)
            }
            SpriteMachine::ConfuseRayBounce { tick, travel, .. } => {
                *tick += 1;
                *tick <= *travel + 8
            }
            SpriteMachine::ConfuseRaySpiral { tick } => {
                *tick += 1;
                *tick <= 60
            }
            SpriteMachine::Meteor { tick, duration, .. } => {
                *tick += 1;
                *tick < *duration
            }
            SpriteMachine::BulletSeed { tick, flight, bounce, speed, pan } => {
                *tick += 1;
                if *tick <= 20 { flight.step_direct(); }
                if *tick == 22 {
                    // The stored callback runs one tick after the linear
                    // translation ends. It restarts rotation and plays the hit.
                    ctx.emit_se(159, *pan);
                    *bounce = -12 - (ctx.random() & 7);
                    *speed = 160 + ctx.random() % 160;
                }
                *tick <= 37
            }
            SpriteMachine::Twister { tick, duration, angle, speed, accelerate, .. } => {
                if *duration - *tick < *accelerate { *angle = angle.wrapping_add(*speed); }
                *angle = angle.wrapping_add(*speed);
                *tick += 1;
                *tick < *duration
            }
            SpriteMachine::WaterPulse(pulse) => pulse.step(ctx),
            SpriteMachine::PulseBubble { tick, duration, .. } => {
                *tick += 1;
                *tick < *duration
            }
            SpriteMachine::PulseDrop { tick, .. } => {
                *tick += 1;
                *tick < 20
            }
            // Water Spout and Water Sport publish a fresh sample after RunTasks.
            SpriteMachine::WaterJet { .. } | SpriteMachine::WaterImpact { .. } => false,
            SpriteMachine::SpeedDust { age, .. } => {
                *age += 1;
                *age < 17
            }
            SpriteMachine::Feather(feather) => feather.step(),
            SpriteMachine::Overheat { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::LeafTrail { age } => {
                *age += 1;
                *age < 18
            }
            SpriteMachine::MudSport { tick, y, dir, .. } => {
                *tick += 1;
                if *dir != 0 { *y - 4 * *tick >= -4 } else { *tick < (*y + 3) / 4 + 10 }
            }
            SpriteMachine::WispOrb { tick, flight, lead, .. } => {
                *tick += 1;
                if *tick <= 32 { return true; }
                if !flight.step_direct() { return false; }
                let angle = (4 * (*tick - 33)) as u8;
                if *lead && (angle == 0 || angle > 196) && angle.wrapping_add(4) != 0 {
                    ctx.emit_se(137, *ctx.custom_pan);
                }
                true
            }
            SpriteMachine::WispFire { tick, .. } => {
                *tick += 1;
                *tick < 30
            }
            SpriteMachine::CurseNail { tick, .. } => {
                *tick += 1;
                // Three four-callback impacts, then a 30-frame hold and
                // a 16-step fade, with separate setup and cleanup callbacks.
                *tick <= 60 + 3 * 4 + 2 * 40 + 30 + 2 + 3 * 16
            }
            SpriteMachine::CurseGhost { tick, .. } => {
                *tick += 1;
                *tick <= 40
            }
            SpriteMachine::MeanLookEye { tick } => {
                *tick += 1;
                // Three hidden callbacks, with the OAM held during ClearMonBg.
                *tick <= 157
            }
            SpriteMachine::Guillotine { tick, .. } => {
                *tick += 1;
                *tick < 64
            }
            SpriteMachine::FalseSwipe { tick, moving, .. } => {
                *tick += 1;
                *tick < if *moving { 57 } else { 17 }
            }
            SpriteMachine::SpinningLimb { tick, spin } => {
                *tick += 1;
                *tick < *spin + 23
            }
            SpriteMachine::FirePlume { tick, lifetime, .. } => {
                *tick += 1;
                *tick < *lifetime
            }
            SpriteMachine::SweatDrop { tick, .. } => {
                *tick += 1;
                *tick <= 6
            }
            SpriteMachine::GrudgeFlame { angle, bob, tick } => {
                *tick += 1;
                *angle = (*angle - 2) & 255;
                *bob = (*bob + 8) & 255;
                *tick <= 85
            }
            SpriteMachine::JaggedNote { tick, .. } => {
                *tick += 1;
                *tick <= 16
            }
            SpriteMachine::Pencil { age, strokes, .. } => {
                *age += 1;
                *age <= 34 + 4 * *strokes
            }
            SpriteMachine::MimicOrb { age, flight } => {
                *age += 1;
                *age <= 16 || flight.step()
            }
            SpriteMachine::LetterZ { age, dx, dy, acc_x, acc_y, x0, x2, y2, .. } => {
                *age += 1;
                let var0 = ((*age * 20) & 0xFF) as u8;
                *acc_x = (*acc_x as i16).wrapping_add(*dx as i16) as i32;
                *acc_y = (*acc_y as i16).wrapping_add(*dy as i16) as i32;
                *x2 = div_trunc(*acc_x, 2);
                *y2 = firered_data::trig::sin_scaled(var0, 5) + div_trunc(*acc_y, 2);
                ((*x0 + *x2) as u16) <= 240
            }
            SpriteMachine::RedHeartProjectile { flight, angle } => {
                if !flight.step_direct() {
                    return false;
                }
                flight.y2 += firered_data::trig::sin_scaled(*angle, 14);
                *angle = angle.wrapping_add(4);
                true
            }
            SpriteMachine::ParticleBurst { vx, amp, angle, acc_x, x2, y2, hidden } => {
                *acc_x = (*acc_x as i16).wrapping_add(*vx as i16) as i32;
                *x2 = (*acc_x as i16 >> 8) as i32;
                *y2 = firered_data::trig::sin_scaled((*angle & 0xFF) as u8, *amp);
                *angle = (*angle + 3) & 0xFF;
                if *angle > 100 {
                    *hidden = (*angle % 2) != 0;
                }
                *angle <= 120
            }
            SpriteMachine::RedHeartRising { wait, swapped, speed, acc_y, angle, x2, y2, hidden, .. } => {
                if !*swapped {
                    if *wait > 0 {
                        *wait -= 1;
                    } else {
                        *swapped = true;
                    }
                    return true;
                }
                *acc_y = (*acc_y as i16).wrapping_add(*speed as i16) as i32;
                *y2 = -((( *acc_y as u16 ) >> 8) as i32);
                *x2 = firered_data::trig::sin_scaled((*angle & 0xFF) as u8, 4);
                *angle = (*angle + 3) & 0xFF;
                let y = DISPLAY_HEIGHT + *y2;
                if y <= 72 {
                    *hidden = (*angle % 2) != 0;
                    if y <= 64 {
                        return false;
                    }
                }
                true
            }
            SpriteMachine::ElectricPuff { image, swapped, .. } => {
                if *swapped {
                    false
                } else if image.state.ended {
                    *swapped = true;
                    true
                } else {
                    image.advance();
                    true
                }
            }
            SpriteMachine::ConstrictBinding {released,repeats,restart,..} => {
                *restart=false;
                if !*released {if *ctx.arg7 as u16==0xffff {*released=true;}return true;}
                if affine_ended {*repeats-=1;if *repeats<=0 {return false;}*restart=true;}
                true
            }
            SpriteMachine::CuttingSlice(slice) => slice.step(),
            SpriteMachine::Magnifier(lens) => lens.step(ctx),
            SpriteMachine::AirWave(wave) => {
                wave.age += 1;
                wave.age < wave.lifetime()
            }
            SpriteMachine::BlockX { tick } => {
                *tick += 1;
                *tick <= 135
            }
            SpriteMachine::WhirlwindLine { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::Spikes { arc, resting } => {
                if arc.step() { return true; }
                *resting += 1;
                *resting <= 47
            }
            SpriteMachine::LeechSeed { arc, landed } => {
                if arc.step() { return true; }
                // Two WaitAnimForDuration calls with a stored callback after
                // each. The 10-frame buried phase precedes 60 frames of growth.
                *landed += 1;
                *landed <= 74
            }
            SpriteMachine::SwirlingDirt { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::NeedleArm { origin, velocity, left, .. } => {
                origin.0 += velocity.0;
                origin.1 += velocity.1;
                *left -= 1;
                *left >= 0
            }
            SpriteMachine::KnockOff { tick, .. } => {
                *tick += 1;
                *tick <= 8
            }
            SpriteMachine::FallingCoin { tick, .. } => {
                *tick += 1;
                // Two half-sine bounces. The second landing destroys the OBJ.
                *tick < 52
            }
            SpriteMachine::Sword { tick, .. } => {
                *tick += 1;
                *tick <= 54
            }
            SpriteMachine::Bonemerang { arc, origin, base, returning } => {
                if arc.step() { return true; }
                if *returning { return false; }
                // The second arc starts at the *rounded* end of the first.
                // One callback only changes the base and seeds the return leg.
                *base = (arc.flight.x2, arc.flight.y2);
                let turn = (origin.0 + base.0, origin.1 + base.1);
                *arc = ArcFlight::unstepped(20, turn, *origin, 40);
                *returning = true;
                true
            }
            SpriteMachine::Sharpen { timer, period, hidden, .. } => {
                *timer += 1;
                if *timer >= *period {
                    if *period == 17 { return false; }
                    *timer = 0;
                    *hidden = !*hidden;
                    if !*hidden { *period += 1; }
                }
                true
            }
            SpriteMachine::DriftingBubble { ticks, .. } => {
                *ticks += 1;
                *ticks <= 20
            }
            SpriteMachine::SprayDroplet { velocity, offset, ticks, .. } => {
                *ticks += 1;
                offset.0 += velocity.0;
                offset.1 -= velocity.1 >> 8;
                velocity.1 -= 32;
                *ticks <= 30
            }
            SpriteMachine::RisingBubble { samples, age, .. } => {
                *age += 1;
                *age <= *samples
            }
            SpriteMachine::SludgeSplinter(particle) => particle.step(),
            SpriteMachine::Ingrain { tick, duration, .. } => {
                *tick += 1;
                *tick <= *duration
            }
            SpriteMachine::Gas(gas) => gas.step(),
            SpriteMachine::Smog(cloud) => cloud.step(),
            SpriteMachine::Fixed { total, age }
            | SpriteMachine::PlacedFixed { total, age, .. } => {
                *age += 1;
                *age < *total
            }
            SpriteMachine::Bite {
                dx,
                dy,
                steps,
                count,
                outward,
                acc_x,
                acc_y,
                x2,
                y2,
                ..
            } => bite_step(*dx, *dy, *steps, count, outward, acc_x, acc_y, x2, y2),
            SpriteMachine::Lick {
                anim_left,
                stage,
                timer,
                flashes,
                hidden,
                ..
            } => {
                if *anim_left > 0 {
                    *anim_left -= 1;
                    true
                } else {
                    if !*hidden {
                        *hidden = true;
                    }
                    let mut r5 = false;
                    let mut r6 = false;
                    match *stage {
                        0 => {
                            if *timer == 2 {
                                r5 = true;
                            }
                        }
                        1 => {
                            if *timer == 4 {
                                r5 = true;
                            }
                        }
                        _ => {
                            r6 = true;
                        }
                    }
                    if r5 {
                        *hidden = !*hidden;
                        *flashes += 1;
                        *timer = 0;
                        if *flashes == 5 {
                            *flashes = 0;
                            *stage += 1;
                        }
                        true
                    } else if r6 {
                        false
                    } else {
                        *timer += 1;
                        true
                    }
                }
            }
            SpriteMachine::HornHit {
                x_q7,
                y_q7,
                dx_q7,
                dy_q7,
                left,
                x2,
                y2,
                ..
            } => horn_hit_step(x_q7, y_q7, *dx_q7, *dy_q7, left, x2, y2),
            SpriteMachine::BowMon {
                slot,
                player,
                phase,
                d0,
                rot,
            } => bow_mon_step(*slot, *player, phase, d0, rot, ctx.battlers, ctx.sprite_rot, ctx.shakes),
            SpriteMachine::ViceGrip { flight, age, total } => {
                if flight.left > 0 {
                    flight.step_direct();
                }
                *age += 1;
                *age < *total
            }
            SpriteMachine::SlashSlice {
                anim_left,
                d0,
                d1,
                hidden,
                ..
            } => {
                if *anim_left > 0 {
                    *anim_left -= 1;
                    true
                } else {
                    *d0 += 1;
                    if *d0 > 1 {
                        *d0 = 0;
                        *hidden = !*hidden;
                        *d1 += 1;
                        if *d1 > 8 {
                            return false;
                        }
                    }
                    true
                }
            }
            SpriteMachine::StompFoot {
                phase,
                wait,
                flight,
            } => stomp_foot_step(phase, wait, flight),
            SpriteMachine::Raindrop { steps, x2, y2 } => {
                if *steps == 0 {
                    *steps = 1;
                    true
                } else {
                    if *steps < 14 {
                        *x2 += 1;
                        *y2 += 4;
                    }
                    *steps += 1;
                    *steps <= 19
                }
            }
            SpriteMachine::Confetti { tick, .. } => {
                *tick += 1;
                *tick < 31
            }
            SpriteMachine::FadeBound => ctx.fade_active(),
            SpriteMachine::ComplexBlend(blend) => {
                let (alive, write) = blend.step(ctx.fade_active());
                if let Some(write) = write {
                    write.apply(ctx.bg_palette_blend, ctx.mon_palette_blend, ctx.raw_bg_base, ctx.raw_bg_faded);
                }
                alive
            }
            SpriteMachine::NoiseLine {
                frac_x,
                frac_y,
                vx,
                vy,
                x2,
                y2,
                left,
            } => {
                if *left > 0 {
                    *left -= 1;
                }
                *frac_x += *vx;
                *frac_y += *vy;
                *x2 = *frac_x >> 8;
                *y2 = *frac_y >> 8;
                *left != 0
            }
            SpriteMachine::Hailstone { tick, steps, impact } => {
                *tick += 1;
                if *tick < *steps { return true; }
                if let Some(position) = *impact {
                    // The newly allocated crystal is visited later in the
                    // same AnimateSprites pass. It inherits the hail task's
                    // pending child until its own last callback.
                    let mut crystal = AnimSprite::task_child("gIceCrystalHitLargeSpriteTemplate", 10141,
                        ANIM_ATTACKER, position, 18, SpriteMachine::HailImpact { tick: 1 });
                    crystal.start_task_affine(0);
                    ctx.spawned.push(crystal);
                } else {
                    *ctx.awaited -= 1;
                }
                false
            }
            SpriteMachine::HailImpact { tick } => {
                *tick += 1;
                if *tick < 20 { return true; }
                *ctx.awaited -= 1;
                false
            }
            SpriteMachine::HelpingHand { tick, .. } => {
                *tick += 1;
                *tick < 60
            }
            SpriteMachine::BouncingRock { tick, .. } => {
                *tick += 1;
                *tick < 49
            }
            SpriteMachine::Barrage { arc, tick } => {
                *tick += 1;
                // Advance the arc on alternate callbacks up to its apex.
                if *tick <= 24 && (*tick > 16 || *tick & 1 == 0) { arc.step(); }
                *tick < 56
            }
            SpriteMachine::MusicNote { x, y, vx, vy, tick, .. } => {
                *x += *vx;
                *y += *vy;
                *tick += 1;
                let (sx, sy) = (*x >> 4, *y >> 4);
                sx >= -16
                    && sx <= DISPLAY_WIDTH + 16
                    && sy >= -16
                    && sy <= DISPLAY_HEIGHT - 32
            }
            SpriteMachine::EruptionRock(rock) => rock.step(),
            SpriteMachine::FallingRock(rock) => rock.step(),
            SpriteMachine::FlyingSand { vx, tick, .. } => {
                // Check the previous position before moving the crescent.
                let dx = (*vx * *tick) >> 8;
                *tick += 1;
                dx.abs() <= DISPLAY_WIDTH + 96
            }
            SpriteMachine::VoiceRing(flight) => flight.step_direct(),
            SpriteMachine::HyperBeam { flight, angle, .. } => {
                *angle = angle.wrapping_add(24);
                flight.step_direct()
            }
            SpriteMachine::BellNote { flight, .. } | SpriteMachine::LinearFlight(flight) => flight.step(),
            SpriteMachine::WaveFlight(wave) => wave.step(),
            SpriteMachine::Petal { path, .. } => path.step(),
            SpriteMachine::BubbleFlight { path, burst } => {
                if !path.step() {
                    // Unpause the two burst cells, then wait ten frames
                    // plus the callback handoffs before freeing the OBJ.
                    *burst += 1;
                }
                *burst <= 24
            }
            SpriteMachine::ShadowBall(ball) => ball.step(),
            SpriteMachine::AuroraRing(flight) => flight.step_direct(),
            SpriteMachine::StartFlight(flight) => {
                *self = Self::LinearFlight(*flight);
                true
            }
            SpriteMachine::Snow(particle) => particle.step(),
            SpriteMachine::TriAttack { flight, tick } => {
                *tick += 1;
                *tick < 60 || flight.step()
            }
            SpriteMachine::InwardSpiral { tick, .. } => {
                // After 30 samples, one pass installs the destroy callback.
                *tick += 1;
                *tick <= 30
            }
            SpriteMachine::IceCrystalHit { flash, .. } => {
                // The affine end callback installs the blink callback. The
                // first toggle happens on the following AnimateSprites pass.
                if let Some(ticks) = flash {
                    *ticks += 1;
                    return *ticks < 20;
                }
                if affine_ended {
                    *flash = Some(0);
                }
                true
            }
            SpriteMachine::ElectricOrb { left, period, blink, hidden, .. } => {
                *blink -= 1;
                if *blink == -1 {
                    *hidden = !*hidden;
                    *blink = *period;
                }
                *left -= 1;
                *left >= 0
            }
            SpriteMachine::FlashingSpark(spark) => spark.step(),
            SpriteMachine::LeafParticle(leaf) => leaf.step(),
            SpriteMachine::Gust(gust) => gust.step(affine_ended),
            SpriteMachine::PowerRock(rock) => rock.step(),
            SpriteMachine::SuperpowerOrb { hold, flight } => {
                if *hold > 0 {
                    *hold -= 1;
                    if *hold == 0 {
                        *ctx.blend_eva = None;
                        *ctx.blend_evb = None;
                    }
                    true
                } else {
                    flight.step()
                }
            }
            SpriteMachine::PsychoBoost { rise, .. } => {
                if affine_ended { *rise += 1; }
                *rise <= 25
            }
            SpriteMachine::RockScatter { init, amplitude, tick, offset } => {
                *tick += 1;
                offset.0 += i32::from(init.0) * i32::from(*tick) / 40;
                offset.1 -= firered_data::trig::sin_scaled(*tick * 8, *amplitude);
                *tick * 8 <= 140
            }
            SpriteMachine::ChargingParticle { delay, flight } => {
                if *delay != 0 {
                    *delay -= 1;
                } else if flight.left > 0 {
                    flight.advance();
                } else {
                    return false;
                }
                true
            }
            SpriteMachine::ElectricBoltSegment { ticks, .. } => {
                *ticks += 1;
                *ticks < 15
            }
            SpriteMachine::ThunderWave { ticks, .. } => {
                *ticks += 1;
                *ticks < 51
            }
            SpriteMachine::StaticSpark { remaining, .. } | SpriteMachine::Electricity { remaining, .. } => {
                *remaining -= 1;
                *remaining >= 0
            }
            SpriteMachine::SineWaveProjectile { arc, origin, same_side, blink, hidden } => {
                // AnimTranslateLinearSingleSineWave_Step renews the linear counter
                // every call. Stars and leaves fly past the target to the screen edge.
                let previous = arc.angle;
                arc.flight.left = 1;
                arc.step();
                if *same_side && *blink == 0 && previous > 200 && arc.angle < 56 {
                    *blink = 1;
                }
                if *blink > 0 {
                    *hidden = !*hidden;
                    *blink += 1;
                }
                let x = origin.0 + arc.flight.x2;
                let y = origin.1 + arc.flight.y2;
                *blink < 30 && (-16..=DISPLAY_WIDTH + 16).contains(&x) && (-16..=DISPLAY_HEIGHT).contains(&y)
            }
            SpriteMachine::WebThread { flight, angle, amplitude } => {
                if !flight.step_direct() {
                    return false;
                }
                flight.x2 += firered_data::trig::sin_scaled(*angle, *amplitude);
                *angle = angle.wrapping_add(13);
                true
            }
            SpriteMachine::PinMissile(arc) => {
                if !arc.step() { return false; }
                arc.face_next_point();
                true
            }
            SpriteMachine::ArcFlight(arc) | SpriteMachine::SkillSwapOrb(arc) => arc.step(),
            // AnimSlidingKick_Step's own walk: unlike `LinearFlight`'s, the
            // call that finds `data[0]` empty is the `DestroyAnimSprite` one
            // itself (there is no stored callback to install first).
            SpriteMachine::SlidingKick(kick) => kick.call(),
            SpriteMachine::CrossChop { phase, hold, flight, carry } => match *phase {
                // The thirty-call flight out.  Its swap frame (the call that
                // finds data[0] empty and parks the stored
                // `AnimCrossChopHand_Step`) is the one that moves the machine
                // on; `LinearFlight::step`'s own two-stage tail is exactly
                // that, so phase 0 only has to watch for it.
                0 => {
                    let alive = flight.step();
                    if flight.left < 0 {
                        *phase = 1;
                        *hold = 11;
                    }
                    alive
                }
                // `AnimCrossChopHand_Step`'s `++data[5] == 11`: eleven calls
                // with the hand parked, the last one laying the flight across
                // — data[2]/data[4] = `x - x2` / `y - y2` with `x += x2`
                // first, i.e. from where the hand is to the mirror of the
                // base it started from, `-2 * x2` in all (:530-536).
                1 => {
                    *hold -= 1;
                    if *hold == 0 {
                        let (x2, y2) = (flight.x2, flight.y2);
                        let start = (flight.init.0 as i32 + x2, flight.init.1 as i32 + y2);
                        let dest = (flight.init.0 as i32 - x2, flight.init.1 as i32 - y2);
                        let mut across = LinearFlight::new(8, start, dest);
                        across.init = flight.init;
                        *flight = across;
                        // `sprite->x += sprite->x2` — the base moves under the
                        // sprite, which the renderer's fixed `x` cannot, so the
                        // offset carries it from here on.
                        *carry = (
                            carry.0.wrapping_add(x2 as i16),
                            carry.1.wrapping_add(y2 as i16),
                        );
                        *phase = 2;
                    }
                    true
                }
                // The eight-call flight across, `DestroyAnimSprite` behind it.
                _ => flight.step(),
            },
            // AnimFistOrFootRandomPos_Step (:495-510): data[0] counts down and
            // the call that finds it empty destroys the fist (the ROM frees the
            // splat it made in data[7] from the same callback; the port does not
            // draw that one — see `FistFootRandomPos` above).
            SpriteMachine::FistFootRandomPos { left, .. } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::VoltBolt { left } => {
                if *left > 0 {
                    *left -= 1;
                }
                if *left == 0 {
                    *ctx.awaited -= 1;
                    false
                } else {
                    true
                }
            }
            // AnimRockTomb_Step: the parabola while `data[3]` is non-zero
            // (each call writes `y2` and then steps the accumulator by the
            // acceleration, which itself grows), the hold's countdown after
            // it has been clamped.
            SpriteMachine::RockTomb { base, acc, accel, hold, y2, .. } => {
                if *acc != 0 {
                    *y2 = *base + *acc;
                    *acc += *accel;
                    *accel += 1;
                    if *acc > 0 {
                        *acc = 0;
                    }
                    true
                } else {
                    *hold -= 1;
                    *hold != 0
                }
            }
        }
    }

    pub(super) fn orbit_priority(&self) -> Option<i32> {
        if let Self::HyperBeam { angle, priority, .. } = *self {
            return Some(priority + i32::from(angle > 126));
        }
        if let Self::Petal { path, priority: Some(base) } = self {
            let angle = path.phase.wrapping_sub(path.speed) >> 8;
            return Some(*base + if (64..192).contains(&angle) { -1 } else { 1 });
        }
        let Self::ReversalOrb { tick, start, priority, wait_signal, .. } = *self else { return None };
        // Hidden Power tests depth at the displayed angle. Reversal has
        // advanced its accumulator by the time it selects subpriority.
        let angle = (start + 9 * (tick - i32::from(wait_signal))) as u8;
        let behind = if wait_signal { (64..192).contains(&angle) } else { (64..=195).contains(&angle) };
        Some(priority + if behind { 1 } else { -1 })
    }

    /// Placement after the sprite callback, relative to the renderer's anchor.
    /// None keeps the offsets originally supplied by createsprite.
    pub(in crate::move_anim) fn init_offsets(&self) -> Option<(i16, i16)> {
        match self {
            SpriteMachine::WeatherBallUp { .. } => Some((0, 0)),
            SpriteMachine::DizzyDuck { init, .. } => Some(*init),
            SpriteMachine::PowerRock(rock) => Some(rock.init),
            SpriteMachine::SuperpowerOrb { .. } => Some((0, 0)),
            SpriteMachine::PsychoBoost { init, .. } | SpriteMachine::RockScatter { init, .. } => Some(*init),
            SpriteMachine::CuttingSlice(slice) => Some(slice.init),
            SpriteMachine::MimicOrb { flight, .. } => Some(flight.init),
            SpriteMachine::Pencil { init, .. } => Some(*init),
            SpriteMachine::FlyBall(ball) => Some(ball.init),
            SpriteMachine::Tornado(tornado) => Some(tornado.init),
            SpriteMachine::DiveSplash { init, .. } => Some(*init),
            SpriteMachine::BouncingRock { init, .. } => Some(*init),
            SpriteMachine::HelpingHand { init, .. } => Some(*init),
            SpriteMachine::ThoughtBubble { init, .. } => Some(*init),
            SpriteMachine::JaggedNote { .. } | SpriteMachine::MusicNote { .. } => Some((0, 0)),
            SpriteMachine::BatonPass(_) => Some((0, 0)),
            SpriteMachine::SafariProjectile(projectile) => Some(projectile.init),
            SpriteMachine::AffineOnMon {init,..} | SpriteMachine::FallingAngerMark {init,..} => Some(*init),
            SpriteMachine::Conversion { init } | SpriteMachine::Conversion2 {init,..} | SpriteMachine::SwallowOrb {init,..} => Some(*init),
            SpriteMachine::SpitUpOrb { .. } => Some((0, 0)),
            SpriteMachine::Recycle { top_offset, .. } => Some((0, *top_offset)),
            SpriteMachine::TrickBag(bag) => Some(bag.init),
            SpriteMachine::PresentBag(bag) => Some(bag.init),
            SpriteMachine::PresentHeal {init,..} | SpriteMachine::PresentOnMon {init,..} => Some(*init),
            SpriteMachine::GreenStar {init,..}=>Some(*init),
            SpriteMachine::ConstrictBinding {init,..}=>Some(*init),
            SpriteMachine::ElectricOrb { init, .. } => Some(*init),
            SpriteMachine::FlashingSpark(spark) => Some(spark.init),
            SpriteMachine::FallingRock(rock) => Some(rock.init),
            SpriteMachine::LeafParticle(_) => Some((0, 0)),
            SpriteMachine::Gust(gust) => Some(gust.initial()),
            SpriteMachine::StaticSpark { init, .. } | SpriteMachine::Electricity { init, .. } => Some(*init),
            SpriteMachine::InwardSpiral { .. } | SpriteMachine::ShadowBall(_) => Some((0, 0)),
            SpriteMachine::TriAttack { flight, .. } => Some(flight.init),
            SpriteMachine::FlyingSand { init, .. } => Some(*init),
            SpriteMachine::Snow(particle) => Some(particle.initial()),
            SpriteMachine::IceCrystalHit { init, .. } => Some(*init),
            SpriteMachine::BubbleFlight { path, .. } | SpriteMachine::Petal { path, .. } => Some(path.flight.init),
            SpriteMachine::WaveFlight(WaveFlight { flight, .. })
            | SpriteMachine::AuroraRing(flight) | SpriteMachine::StartFlight(flight)
            | SpriteMachine::BellNote { flight, .. } | SpriteMachine::VoiceRing(flight) | SpriteMachine::LinearFlight(flight)
            | SpriteMachine::WebThread { flight, .. } | SpriteMachine::HyperBeam { flight, .. } => Some(flight.init),
            SpriteMachine::PinMissile(arc) | SpriteMachine::ArcFlight(arc)
            | SpriteMachine::IceBall { arc, .. } | SpriteMachine::SineWaveProjectile { arc, .. } => Some(arc.flight.init),
            // `InitSpritePosToAnimTarget(sprite, TRUE)` leaves the foot on the
            // target's own origin plus args[0]/args[1].
            SpriteMachine::SlidingKick(kick) => Some(kick.flight.init),
            SpriteMachine::CrossChop { flight, .. } => Some(flight.init),
            // `AnimFistOrFootRandomPos` writes `sprite->x/y` outright onto
            // args[0]'s battler (:466-481), so the sprite's base *is* that
            // anchor and the random spot rides in `offset()`.
            SpriteMachine::FistFootRandomPos { .. } => Some((0, 0)),
            SpriteMachine::Endure { init, .. } => Some(*init),
            SpriteMachine::SplatAffine { init, .. } => Some(*init),
            SpriteMachine::CrossImpact { init, .. } => Some(*init),
            SpriteMachine::StringWrap { init, .. } => Some(*init),
            SpriteMachine::FireOrbit(flame) => Some(flame.init),
            SpriteMachine::DanceOrb { .. } => Some((0, 0)),
            SpriteMachine::Whirlpool { init, .. } | SpriteMachine::RapidSpin { init, .. } |
            SpriteMachine::WindDrift { init, .. } | SpriteMachine::Moonlight { init, .. } => Some(*init),
            SpriteMachine::DancingNote { x, dy, .. } => Some((*x as i16, *dy as i16)),
            SpriteMachine::MilkBottle { .. } => Some((0, -24)),
            SpriteMachine::SoftBoiled { init, .. } => Some(*init),
            SpriteMachine::DrumNote { .. } => Some((0, 8)),
            SpriteMachine::DrumHand { x, .. } => Some((*x, 8)),
            SpriteMachine::LockOn(_) => Some((0, 0)),
            SpriteMachine::Guillotine { .. } => Some((0, 0)),
            SpriteMachine::Spotlight { init, .. } => Some(*init),
            SpriteMachine::PerishNote { init, .. } => Some(*init),
            SpriteMachine::ConfuseRayBounce { init, .. } => Some(*init),
            SpriteMachine::Meteor { init, .. } => Some(*init),
            SpriteMachine::BulletSeed { flight, .. } => Some(flight.init),
            SpriteMachine::Twister { init, .. } | SpriteMachine::PulseBubble { init, .. } => Some(*init),
            SpriteMachine::WaterPulse(_) => Some((0, 0)),
            SpriteMachine::Feather(feather) => Some(feather.init),
            SpriteMachine::Overheat { init, .. } | SpriteMachine::MudSport { init, .. } | SpriteMachine::WispOrb { init, .. } => Some(*init),
            SpriteMachine::WispFire { .. } => Some((0, 0)),
            SpriteMachine::Confetti { init, .. } => Some(*init),
            SpriteMachine::Hands { init, .. } | SpriteMachine::Exclamation { init, .. } => Some(*init),
            SpriteMachine::FalseSwipe { init, .. } | SpriteMachine::Protect { init, .. } => Some(*init),
            SpriteMachine::LinearFixedPoint { init, .. } => Some(*init),
            SpriteMachine::SleepLetterZ { init, .. } => Some(*init),
            SpriteMachine::YawnCloud { init, .. } => Some(*init),
            SpriteMachine::WishStar { init, .. } => Some(*init),
            // The rock keeps the raw createsprite placement (the target's
            // `X_2`/`Y_PIC_OFFSET`) with args[0] on top and args[1] kept out —
            // it is the parabola's base, not a y offset.
            SpriteMachine::RockTomb { init, .. } => Some(*init),
            // `AnimRedX` writes neither of the argv into the placement: it
            // either keeps the createsprite one (the target's own `X_2`/
            // `Y_PIC_OFFSET`) or moves the sprite onto the *attacker's*, both
            // of which are pure anchor choices here (the `anchor_override`
            // below), leaving no offset of its own.
            SpriteMachine::RedX { .. } => Some((0, 0)),
            SpriteMachine::FistFoot { init, .. }
            | SpriteMachine::FlashingHitSplat { init, .. }
            | SpriteMachine::LetterZ { init, .. }
            | SpriteMachine::RedHeartRising { init, .. }
            | SpriteMachine::ElectricPuff { init, .. }
            | SpriteMachine::LightWall { init, .. }
            | SpriteMachine::PlacedFixed { init, .. }
            | SpriteMachine::RisingBubble { init, .. }
            | SpriteMachine::Bite { init, .. }
            | SpriteMachine::Lick { init, .. }
            | SpriteMachine::HornHit { init, .. }
            | SpriteMachine::SlashSlice { init, .. } => Some(*init),
            SpriteMachine::ViceGrip { flight, .. }
            | SpriteMachine::StompFoot { flight, .. }
            | SpriteMachine::RedHeartProjectile { flight, .. } => Some(flight.init),
            SpriteMachine::ReversalOrb { .. } | SpriteMachine::OrbScatter { .. } => Some((0, 0)),
            SpriteMachine::ScentPetal { init, .. } | SpriteMachine::Spore { init, .. } => Some(*init),
            SpriteMachine::ParticleBurst { .. } | SpriteMachine::PinkHeart { .. } => Some((0, 0)),
            SpriteMachine::SludgeSplinter(_) => Some((0, 0)),
            SpriteMachine::Spikes { arc, .. } => Some(arc.flight.init),
            SpriteMachine::WhirlwindLine { init, .. } => Some(*init),
            SpriteMachine::Magnifier(_) => Some((0, 0)),
            SpriteMachine::LeechSeed { arc, .. } => Some(arc.flight.init),
            SpriteMachine::SwirlingDirt { init, .. } | SpriteMachine::FallingCoin { init, .. } => Some(*init),
            SpriteMachine::NeedleArm { .. } => Some((0, 0)),
            SpriteMachine::Sword { init, .. } => Some(*init),
            SpriteMachine::Bonemerang { .. } => Some((0, 0)),
            SpriteMachine::Sharpen { init, .. } | SpriteMachine::SprayDroplet { init, .. } => Some(*init),
            SpriteMachine::Ingrain { init, .. } => Some(*init),
            SpriteMachine::Gas(_) => Some((0, 0)),
            SpriteMachine::Smog(cloud) => Some(cloud.init),
            _ => None,
        }
    }
}

pub(in crate::move_anim) fn bite_step(
    dx: i16,
    dy: i16,
    steps: i16,
    count: &mut i16,
    outward: &mut bool,
    acc_x: &mut i16,
    acc_y: &mut i16,
    x2: &mut i32,
    y2: &mut i32,
) -> bool {
    if !*outward {
        *acc_x = acc_x.wrapping_add(dx);
        *acc_y = acc_y.wrapping_add(dy);
        *x2 = i32::from(*acc_x >> 8);
        *y2 = i32::from(*acc_y >> 8);
        *count += 1;
        if *count == steps {
            *outward = true;
        }
        true
    } else {
        *acc_x = acc_x.wrapping_sub(dx);
        *acc_y = acc_y.wrapping_sub(dy);
        *x2 = i32::from(*acc_x >> 8);
        *y2 = i32::from(*acc_y >> 8);
        *count -= 1;
        *count != 0
    }
}

pub(in crate::move_anim) fn horn_hit_step(
    x_q7: &mut i32,
    y_q7: &mut i32,
    dx_q7: i32,
    dy_q7: i32,
    left: &mut i32,
    x2: &mut i32,
    y2: &mut i32,
) -> bool {
    *x_q7 += dx_q7;
    *y_q7 += dy_q7;
    *x2 = *x_q7 >> 7;
    *y2 = *y_q7 >> 7;
    *left -= 1;
    if *left == 1 {
        *x2 = 0;
        *y2 = 0;
    }
    *left > 0
}

pub(in crate::move_anim) fn bow_mon_step(
    slot: usize,
    player: bool,
    phase: &mut u8,
    d0: &mut i32,
    rot: &mut i32,
    battlers: &mut [BattlerAnchor; 4],
    sprite_rot: &mut [Option<i32>; 4],
    shakes: &mut [[i32; 2]; 4],
) -> bool {
    match *phase {
        0 => {
            *d0 = 6;
            *phase = 1;
            true
        }
        1 => {
            if *d0 > 0 {
                *d0 -= 1;
                battlers[slot].x2 += if player { -2 } else { 2 };
            } else {
                *d0 = 0;
                *phase = 2;
            }
            true
        }
        2 => {
            if *d0 == 0 {
                *rot = 0;
            }
            *rot += if player { -0x300 } else { 0x300 };
            sprite_rot[slot] = Some(*rot);
            shakes[slot][1] =
                firered_data::trig::sin_scaled((*rot >> 8) as u8, 0x100).abs() >> 3;
            *d0 += 1;
            if *d0 > 3 {
                *d0 = 0;
                *phase = 7;
            }
            true
        }
        3 => {
            *d0 = 4;
            *phase = 4;
            true
        }
        4 => {
            if *d0 > 0 {
                *d0 -= 1;
                battlers[slot].x2 += if player { 3 } else { -3 };
            } else {
                *phase = 7;
            }
            true
        }
        5 => {
            *d0 += 1;
            if *d0 > 8 {
                *d0 = 0;
                *phase = 6;
            }
            true
        }
        6 => {
            if *d0 == 0 {
                *rot = if player { -0xC00 } else { 0xC00 };
            }
            *rot += if player { 0x400 } else { -0x400 };
            sprite_rot[slot] = Some(*rot);
            shakes[slot][1] =
                firered_data::trig::sin_scaled((*rot >> 8) as u8, 0x100).abs() >> 3;
            *d0 += 1;
            if *d0 > 2 {
                sprite_rot[slot] = Some(0);
                shakes[slot][1] = 0;
                *phase = 7;
            }
            true
        }
        _ => false,
    }
}

pub(in crate::move_anim) fn stomp_foot_step(
    phase: &mut u8,
    wait: &mut i32,
    flight: &mut LinearFlight,
) -> bool {
    match *phase {
        0 => {
            *wait -= 1;
            if *wait == -1 {
                *phase = 1;
            }
            true
        }
        1 => {
            flight.step_direct();
            *phase = 2;
            true
        }
        2 => {
            if flight.left > 0 {
                flight.step_direct();
            } else {
                *phase = 3;
            }
            true
        }
        3 => {
            *wait = 15;
            *phase = 4;
            true
        }
        4 => {
            if *wait > 0 {
                *wait -= 1;
            } else {
                *phase = 5;
            }
            true
        }
        _ => false,
    }
}

