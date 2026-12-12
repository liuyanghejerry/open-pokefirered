//! Battler scaling tasks that call PrepareAffineAnimInTaskData followed by
//! RunAffineAnimFromTaskData. A LOOP or END consumes its own task callback.

use super::BattlerAnchor;

type ScaleFrame = (i16, i16, u8);
type Matrix = (i32, i32, i32, i32);

/// BattleMainCB2 builds OAM after AnimateSprites and before RunTasks.
#[derive(Clone, Copy)]
pub(super) struct Oam {
    pub matrix: Option<Matrix>,
    pub offset: [i32; 2],
    pub shake: [i32; 2],
    pub blend: bool,
    /// The substitute picture and visibility bit switch with its OAM.
    pub substitute: Option<(Option<bool>, u8)>,
}

impl Oam {
    pub fn capture(mon: &BattlerAnchor, matrix: Option<Matrix>, shake: [i32; 2]) -> Self {
        Self { matrix, offset: [mon.x2, mon.y2], shake, blend: false, substitute: None }
    }
}

pub(super) struct Program {
    frames: &'static [ScaleFrame],
    repeat: u8,
    pub(super) shake: bool,
    disappear: bool,
    /// First tick, end (exclusive), number of callbacks per half-wave.
    tremor: Option<(u8, u8, u8)>,
}

/// Flail oscillates inside a shrinking angular range. The lower endpoint
/// uses the *upper* limit as its origin too. Preserve signed remainder when
/// the step crosses more than one span near the end.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flail {
    pub slot: usize,
    tick: u8,
    angle: i32,
    limit: i32,
    direction: i32,
}

impl Flail {
    pub(super) fn new(slot: usize) -> Self {
        Self { slot, tick: 0, angle: 0, limit: 2048, direction: 1 }
    }

    pub(super) fn step(&mut self, mon: &mut BattlerAnchor, matrix: &mut Option<Matrix>) -> bool {
        self.tick += 1;
        if self.tick == 42 {
            *matrix = None;
            mon.x2 = 0;
            mon.y2 = 0;
            return false;
        }
        self.angle += 512 * self.direction;
        if self.direction * self.angle >= self.limit {
            let span = 2 * self.limit;
            let diff = self.limit - self.angle;
            if (diff / span) & 1 == 0 { self.direction = -self.direction; }
            self.angle = self.direction * (diff % span - self.limit);
        }
        let index = (self.angle >> 8) as u8;
        let s = firered_data::trig::sin_scaled(index, 256);
        let c = firered_data::trig::cos_scaled(index, 256);
        *matrix = Some((c, -s, s, c));
        mon.x2 = -self.angle / 64;
        mon.y2 = s.abs() >> 3;
        if self.tick > 8 { self.limit = (self.limit - 64).max(16); }
        true
    }
}

impl Program {
    pub(super) fn for_task(name: &str) -> Option<Self> {
        let (frames, repeat): (&[ScaleFrame], u8) = match name {
            "AnimTask_AttackerStretchAndDisappear" => (&[(96, -13, 8)], 0),
            "AnimTask_StrongFrustrationGrowAndShrink" => (&[(0, -15, 7), (0, 15, 7)], 2),
            "AnimTask_DefenseCurlDeformMon" => (&[(-12, 20, 8), (12, -20, 8)], 2),
            "AnimTask_GrowAndShrink" => (&[(-4, -5, 12), (0, 0, 24), (4, 5, 12)], 0),
            "AnimTask_DeepInhale" => (&[(16, 0, 4), (0, -3, 16), (4, 0, 4), (0, 0, 24), (-5, 3, 16)], 0),
            "AnimTask_SlackOffSquish" => (&[(0, 16, 4), (-2, 0, 8), (0, 4, 4), (0, 0, 24), (1, -5, 16)], 0),
            "AnimTask_StretchAttackerUp" | "AnimTask_StretchTargetUp" => (&[(10, -13, 10), (-10, 13, 10)], 0),
            "AnimTask_StockpileDeformMon" => (&[(8, -8, 12), (-16, 16, 12), (8, -8, 12)], 1),
            "AnimTask_SpitUpDeformMon" => (&[
                (0, 6, 20), (0, 0, 20), (0, -18, 6), (-18, -18, 3), (0, 0, 15), (4, 4, 13),
            ], 0),
            "AnimTask_SwallowDeformMon" => (&[
                (0, 6, 20), (0, 0, 20), (7, -30, 6), (0, 0, 20), (-2, 3, 20),
            ], 0),
            "AnimTask_MeditateStretchAttacker" => (&[(-8, 10, 16), (18, -18, 16), (-20, 16, 8)], 0),
            "AnimTask_ThrashMoveMonHorizontal" => (&[(-10, 9, 7), (20, -20, 7), (-20, 20, 7), (10, -9, 7)], 2),
            "AnimTask_UproarDistortion" => (&[(-12, 8, 4), (20, -20, 4), (-8, 12, 4)], 0),
            _ => return None,
        };
        Some(Self {
            frames, repeat, disappear: name == "AnimTask_AttackerStretchAndDisappear",
            shake: matches!(name, "AnimTask_StretchAttackerUp" | "AnimTask_StretchTargetUp"),
            tremor: match name {
                "AnimTask_DeepInhale" => Some((21, 43, 2)),
                "AnimTask_SlackOffSquish" => Some((18, 39, 3)),
                _ => None,
            },
        })
    }
}

pub(super) struct Scaling {
    pub slot: usize,
    height: i32,
    program: Program,
    command: usize,
    elapsed: u8,
    repeats_left: u8,
    x: i16,
    y: i16,
}

impl Scaling {
    pub(super) fn hides_on_finish(&self) -> bool { self.program.disappear }

    pub(super) fn new(slot: usize, height: i32, program: Program) -> Self {
        let repeats_left = program.repeat;
        Self { slot, height, program, command: 0, elapsed: 0, repeats_left, x: 256, y: 256 }
    }

    pub(super) fn step(&mut self, mon: &mut BattlerAnchor, matrix: &mut Option<Matrix>, shake: &mut [i32; 2]) -> bool {
        if self.program.shake {
            shake[0] = -shake[0];
        }
        if let Some((start, end, half_wave)) = self.program.tremor {
            let tick = self.program.frames[..self.command].iter().map(|frame| frame.2).sum::<u8>() + self.elapsed;
            shake[0] = if (start..end).contains(&tick) {
                if (tick - start) / half_wave & 1 == 0 { 1 } else { -1 }
            } else { 0 };
        }
        if let Some(&(dx, dy, duration)) = self.program.frames.get(self.command) {
            self.x = self.x.wrapping_add(dx);
            self.y = self.y.wrapping_add(dy);
            *matrix = Some((i32::from(self.x), 0, 0, i32::from(self.y)));
            mon.y2 = grounded_y(self.height, i32::from(self.y));
            self.elapsed += 1;
            if self.elapsed == duration {
                self.command += 1;
                self.elapsed = 0;
            }
        } else if self.program.repeat != 0 && self.command == self.program.frames.len() {
            if self.repeats_left == 0 {
                self.command += 1;
            } else {
                self.repeats_left -= 1;
                self.command = 0;
            }
        } else {
            mon.y2 = 0;
            if self.program.shake { *shake = [0; 2]; }
            *matrix = None;
            return false;
        }
        true
    }
}

/// SetBattlerSpriteYOffsetFromYScale uses the species' unraised front/back
/// picture, truncating signed division and capping the scaled height at 128.
pub(super) fn grounded_y(height: i32, scale: i32) -> i32 {
    let scaled = if scale == 0 { 0 } else { (height << 8) / scale };
    (height - scaled.min(128)) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rival_battle_affine_tasks_follow_the_captured_charmander_back_sprite() {
        // BPRE gSprites[6].y2 on the first three scaling callbacks, and the
        // matching pa/pd published to OAM two VBlanks later.
        let picture = firered_data::battle_bg::mon_coords("CHARMANDER").0;
        let height = 64 - 2 * i32::from(picture.back_y);
        for (task, samples) in [
            ("AnimTask_DefenseCurlDeformMon", [(244, 276, 2), (232, 296, 3), (220, 316, 4)]),
            ("AnimTask_StockpileDeformMon", [(264, 248, 0), (272, 240, -1), (280, 232, -2)]),
            ("AnimTask_GrowAndShrink", [(252, 251, 0), (248, 246, 0), (244, 241, -1)]),
        ] {
            let mut mon = BattlerAnchor::default();
            let mut matrix = None;
            let mut shake = [0; 2];
            let mut scaling = Scaling::new(0, height, Program::for_task(task).unwrap());
            for (x, y, y2) in samples {
                assert!(scaling.step(&mut mon, &mut matrix, &mut shake));
                assert_eq!((matrix, mon.y2), (Some((x, 0, 0, y)), y2), "{task}");
            }
            while scaling.step(&mut mon, &mut matrix, &mut shake) {}
            assert_eq!((matrix, mon.y2), (None, 0), "{task}");
        }
    }
}
