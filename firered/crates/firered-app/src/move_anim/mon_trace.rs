//! Uncounted afterimages, including the moving, tinted punch clones.

use super::{extra_tasks, ANIM_TARGET, AnimBand, AnimSprite, BattlerAnchor, MoveAnim, TaskMachine};
use std::cmp::Reverse;

pub(crate) enum PictureLayer<'a> {
    Sprite(&'a AnimSprite),
    Trace(TracePicture),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TracePicture {
    pub actor: usize,
    pub offset: [i32; 2],
    priority: i32,
    pub palette: Option<[u16; 16]>,
}

impl TracePicture {
    pub(super) fn target(actor: usize, offset: [i32; 2]) -> Self {
        Self { actor, offset, priority: 2, palette: None }
    }

    pub(crate) fn rank(self) -> i32 {
        (self.priority << 8) | [30, 40, 20, 50][self.actor]
    }
}

/// Odor Sleuth alternates two OBJ copies on opposite sides of the target.
/// The two cosine samples round independently, including negative values.
pub(super) fn odor_sleuth(actor: usize, tick: u8) -> TracePicture {
    let phase = tick.wrapping_mul(16);
    let angle = if tick & 2 == 0 { phase } else { 128u8.wrapping_sub(phase) };
    let radius = 24 - 2 * i32::from(tick.saturating_sub(61));
    TracePicture::target(actor, [firered_data::trig::cos_scaled(angle, radius), 0])
}

/// Acid Armor samples the BG downward from the feet, in Q5. The source
/// contracts vertically while a signed shear and sine wave bend each row.
pub(crate) struct AcidArmor {
    bottom: i32,
    phase: i32,
    step: i32,
    tilt: i32,
    shear: i32,
    pub eva: u32,
    pub evb: u32,
}

impl AcidArmor {
    pub(crate) fn source(&self, y: i32) -> Option<(i32, i32)> {
        if self.phase == 0 { return Some((0, y)); }
        let row = self.bottom - y;
        if !(0..66).contains(&row) { return None; }
        let phase = ((self.phase + 10 * row) & 255) as usize;
        let wave = i32::from(firered_data::trig::sine_table()[phase]) >> 5;
        let offset = ((self.tilt + row * self.shear) >> 5) + wave;
        Some((offset, self.bottom - ((self.step * row) >> 5)))
    }
}

/// Spite keeps an unmodified, stationary OBJ under a purple BG copy.
/// A 128-sample wave scrolls through the rows of the copied picture.
pub(crate) struct SpiteShadow {
    phase: u8,
    pub eva: u32,
    pub evb: u32,
}

/// Memento scrolls a black copy of the picture independently on every
/// scanline. A horizontal window crops it during the handoff between sides.
#[derive(Clone, Debug)]
pub(super) struct Memento {
    slot: usize,
    target: bool,
    tick: i32,
    start: i32,
    top: i32,
    bottom: i32,
    travel: i32,
    spread: i32,
}

impl Memento {
    pub fn new(anim: &MoveAnim<'_>, role: i32) -> Self {
        let slot = anim.battler_slot_of(role);
        let target = role == ANIM_TARGET;
        let start = if slot & 1 == 0 { -12 } else { -64 };
        let top = anim.pic_offset_y_side(role) - anim.mon_pic_size_side(role).1 / 2 - 7;
        let bottom = anim.battlers[slot].y + 31;
        let travel = if target { (bottom - start + 7) / 8 } else { (top - start) / 8 + 1 };
        let spread = ((top - start + 7) / 8).max(8);
        Self { slot, target, tick: 0, start, top, bottom, travel: travel.max(1), spread }
    }

    pub fn step(&mut self) -> bool {
        self.tick += 1;
        let duration = if self.target { 5 + self.travel + self.spread + 48 } else { 56 + self.travel };
        self.tick < duration
    }

    fn window(&self) -> Option<ShadowWindow> {
        let (top, bottom, half_width, weight) = if self.target {
            // The initializer takes five calls. Scanlines prepared in
            // RunTasks are read by HBlank on the following display frame.
            let elapsed = self.tick - 6;
            if elapsed <= 0 { return None; }
            let mut opening = (elapsed - self.travel).max(0);
            let fade = opening - self.spread + 1;
            // Each buffer keeps its final scroll map once the task stops
            // writing it. They alternate through the entire fade.
            if opening >= self.spread {
                opening = self.spread - ((opening - self.spread) & 1);
            }
            let top = (self.start + opening * 8).min(self.top);
            let bottom = (self.start + elapsed * 8).min(self.bottom);
            // Alternating alpha writes. The middle four fit before VBlank.
            let n = fade - i32::from(!(12..=27).contains(&fade));
            (top, bottom, (4 + 4 * opening).min(32), 8 + n.clamp(0, 32) / 4)
        } else {
            let elapsed = self.tick - 47;
            if elapsed < 1 { return None; }
            let closing = (elapsed - self.travel).max(0);
            (self.top - elapsed * 8, self.bottom, 32 - 4 * closing, 8)
        };
        if bottom <= top || half_width <= 0 || weight == 16 { return None; }
        let step = ((self.bottom - self.top) << 8) / (bottom - top);
        Some(ShadowWindow {
            top, bottom, half_width, step, source: self.top, weight: weight as u32, target: self.target,
        })
    }
}

pub(crate) struct ShadowWindow {
    top: i32,
    bottom: i32,
    pub half_width: i32,
    step: i32,
    source: i32,
    pub weight: u32,
    target: bool,
}

impl ShadowWindow {
    pub(crate) fn source_y(&self, y: i32) -> Option<i32> {
        if (self.target && y == 0) || y < self.top || y > self.bottom { return None; }
        Some(self.source + (((y - self.top) * self.step) >> 8))
    }
}

impl SpiteShadow {
    pub(crate) fn dx(&self, row: i32) -> i32 {
        let index = (i32::from(self.phase) + row) * 2 & 255;
        // The scanline generator divides signed samples toward zero.
        -(i32::from(firered_data::trig::sine_table()[index as usize]) * 6 / 256)
    }
}

impl MoveAnim<'_> {
    pub(crate) fn memento_window(&self, id: usize) -> Option<ShadowWindow> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::Memento(shadow) = &**extra else { return None };
            if id == shadow.slot { shadow.window() } else { None }
        })
    }

    pub(crate) fn memento_behind_actor(&self, id: usize) -> bool {
        self.entry_name == "Move_MEMENTO" && id == self.attacker_slot() && !self.drawn_mon_bg_hidden[id]
    }

    pub(crate) fn acid_armor(&self, id: usize) -> Option<AcidArmor> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::AcidArmor { tick, slot, bottom } = **extra else { return None };
            if slot != id || tick < 2 { return None; }
            let t = tick - 1;
            let (phase, eva, evb) = if t <= 63 {
                let fade = (t - 31).max(0);
                (2 * t, 15.min(16 - (fade + 1) / 2), fade / 2)
            } else {
                // In the return fade, a few writes miss the register copy.
                let delayed = matches!(tick, 88..=93 | 98 | 100..=101);
                let fade = (tick - 76 - i32::from(delayed)).max(0);
                (0, (fade + 1) / 2, 16 - fade / 2)
            };
            let step = (31 + t).min(64);
            let tilt = (t - 1).min(31) * 24;
            let shear = -2 * tilt / (2016 / step);
            Some(AcidArmor { bottom, phase, step, tilt, shear, eva: eva as u32, evb: evb as u32 })
        })
    }

    pub(crate) fn spite_shadow(&self, id: usize) -> Option<SpiteShadow> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::SpiteShadow { tick, slot } = **extra else { return None };
            if slot != id || !(8..=131).contains(&tick) { return None; }
            let phase = tick - 4;
            // The two coefficients are written on alternating callbacks.
            // Some writes complete before VBlank transfers BLDALPHA.
            let early = matches!(phase, 7 | 97 | 98 | 111 | 112 | 114);
            let t = usize::from(phase - u8::from(!early));
            let sine = firered_data::trig::sine_table();
            let eva = sine[t & !1] as u32 / 18;
            let evb = 16 - sine[(t - 1) | 1] as u32 / 18;
            Some(SpiteShadow { phase, eva, evb })
        })
    }

    pub(crate) fn trace_tiles(&self, actor: usize, pid: u32) -> Option<&'static [u8]> {
        crate::battle_sendout::picture_tiles(
            self.species_at(actor), actor & 1 == 0, pid, self.picture_form(actor) as u8,
        )
    }

    pub(crate) fn traces(&self) -> &[TracePicture] {
        &self.drawn_traces
    }

    /// SortSprites breaks equal priority by the visible OBJ's bottomward
    /// displacement. A stationary, previously visible parent wins an exact tie.
    pub(crate) fn trace_behind_actor(&self, trace: TracePicture) -> bool {
        trace.priority == 2 && trace.offset[1] <= self.drawn_battler_offset(trace.actor).1
    }

    pub(crate) fn picture_layers(&self, band: AnimBand) -> Vec<PictureLayer<'_>> {
        let mut layers: Vec<_> = self.sprites_in_band(band).into_iter().map(PictureLayer::Sprite).collect();
        if self.drawn_traces.is_empty() { return layers; }
        for &trace in &self.drawn_traces {
            let band_rank = trace.rank() + i32::from(self.trace_behind_actor(trace));
            if AnimBand::of(band_rank) == band {
                layers.push(PictureLayer::Trace(trace));
            }
        }
        layers.sort_by_cached_key(|layer| Reverse(match layer {
            PictureLayer::Sprite(sprite) => self.sprite_oam_key(sprite),
            PictureLayer::Trace(trace) => {
                let y = self.battlers[trace.actor].y + self.picture_y_delta(trace.actor, false)
                    + trace.offset[1] - 32;
                (trace.rank(), Reverse(y), usize::MAX)
            }
        }));
        layers
    }
}

struct Child {
    picture: TracePicture,
    remaining: i16,
}

pub(super) struct MonTrace {
    actor: Option<usize>,
    priority: i32,
    interval: i16,
    delay: i16,
    lifetime: i16,
    emissions: i16,
    punch: Option<[u16; 16]>,
    children: Vec<Child>,
}

impl MonTrace {
    pub(super) fn new(role: i32, actor: Option<usize>, interval: i32, lifetime: i32, emissions: i32) -> Self {
        Self {
            actor,
            priority: if role == 0 { 2 } else { 1 },
            interval: interval as i16,
            delay: 0,
            lifetime: lifetime as i16,
            emissions: emissions as i16,
            punch: None,
            children: Vec::new(),
        }
    }

    pub(super) fn punch(actor: usize, color: i32, coeff: i32) -> Self {
        // The freshly allocated OBJ bank still contains the healthbar
        // colours. BlendPalette changes that bank, not the battler's.
        let palette = crate::battle_sendout::healthbar_palette().map(|value| {
            let channel = |shift: u32| {
                let src = i32::from(value >> shift & 31);
                let dst = color >> shift & 31;
                (src + (((dst - src) * coeff) >> 4)) as u16
            };
            channel(0) | (channel(5) << 5) | (channel(10) << 10)
        });
        Self { priority: 3, punch: Some(palette), ..Self::new(0, Some(actor), 0, 7, 9) }
    }

    pub(super) fn run_task(&mut self, battlers: &mut [BattlerAnchor; 4], shakes: &[[i32; 2]; 4]) -> bool {
        if self.punch.is_some() && self.emissions > 0 {
            let actor = self.actor.expect("punch has an attacker");
            let dx = if actor & 1 == 0 { 1 } else { -1 };
            // Snapshot the preceding position before moving the BG copy.
            if self.emissions == 9 { battlers[actor].x2 = -6 * dx; }
            self.step(battlers, shakes);
            battlers[actor].x2 += if self.emissions >= 4 { 8 * dx } else { -8 * dx };
            if self.emissions == 0 { battlers[actor].x2 = 0; }
            true
        } else {
            self.step(battlers, shakes)
        }
    }

    /// AnimateSprites destroys the child on the callback *after* reaching zero.
    /// BuildOamBuffer sees the surviving children before RunTasks creates more.
    pub(super) fn animate_children(&mut self, oam: &mut Vec<TracePicture>) {
        let start = oam.len();
        self.children.retain_mut(|child| {
            if child.remaining == 0 { return false; }
            child.remaining = child.remaining.wrapping_sub(1);
            oam.push(child.picture);
            true
        });
        // All the punch clones share a rank and Y. The earlier OBJ wins
        // an overlap, so it is painted last.
        if self.punch.is_some() { oam[start..].reverse(); }
    }

    pub(super) fn step(&mut self, battlers: &[BattlerAnchor; 4], shakes: &[[i32; 2]; 4]) -> bool {
        if self.emissions == 0 { return !self.children.is_empty(); }
        if self.delay != 0 {
            self.delay = self.delay.wrapping_sub(1);
            return true;
        }
        if let Some(actor) = self.actor {
            let mon = &battlers[actor];
            self.children.push(Child {
                picture: TracePicture {
                    actor,
                    offset: [mon.x2 + shakes[actor][0], mon.y2 + shakes[actor][1]],
                    priority: self.priority,
                    palette: self.punch,
                },
                remaining: self.lifetime,
            });
        }
        self.emissions = self.emissions.wrapping_sub(1);
        self.delay = self.interval;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    #[test]
    fn punch_snapshots_each_position_before_moving_the_actor_and_releases_all_clones() {
        for (actor, direction) in [(0, 1), (1, -1), (2, 1), (3, -1)] {
            let mut task = MonTrace::punch(actor, 28968, 10);
            let mut battlers = [BattlerAnchor::default(); 4];
            for frame in 0..=16 {
                let mut oam = Vec::new();
                task.animate_children(&mut oam);
                if (1..=9).contains(&frame) {
                    let newest = oam[0];
                    assert_eq!(newest.offset[0], direction * [-6, 2, 10, 18, 26, 34, 26, 18, 10][frame - 1]);
                    assert_eq!(newest.palette.unwrap()[7], 16 | (15 << 5) | (21 << 10));
                }
                assert_eq!(task.run_task(&mut battlers, &[[0; 2]; 4]), frame < 16);
            }
            assert_eq!(battlers[actor].x2, 0);
            assert!(task.children.is_empty());
        }
    }

    #[test]
    fn native_quick_attack_children_keep_the_position_at_each_emission() {
        // BPRE v1.0 gSprites, Quick Attack. CB2 first creates a child at
        // frames 4, 9 and 14. Its last data[0] == 0 is still an occupied OBJ.
        let births = [(4, [16, 2]), (9, [-24, 6]), (14, [0, 0])];
        let mut trace = MonTrace::new(0, Some(0), 4, 7, 3);
        let battlers = [BattlerAnchor::default(); 4];
        for frame in 4..=22 {
            let mut uploaded = Vec::new();
            trace.animate_children(&mut uploaded);
            let expected: Vec<_> = births.iter().filter(|(born, _)| (1..=7).contains(&(frame - born)))
                .map(|(_, offset)| *offset).collect();
            assert_eq!(uploaded.iter().map(|p| p.offset).collect::<Vec<_>>(), expected, "frame {frame}");
            let current = births.iter().find(|(f, _)| *f == frame).map_or([99, 99], |b| b.1);
            assert_eq!(trace.step(&battlers, &[current; 4]), frame < 22);
        }
    }

    #[test]
    fn overlapping_tasks_and_absent_partners_own_separate_children() {
        let battlers = [BattlerAnchor::default(); 4];
        let shakes = [[1, 2], [3, 4], [5, 6], [7, 8]];
        let mut traces = [
            MonTrace::new(0, Some(3), 0, 1, 1), MonTrace::new(2, Some(1), 0, 3, 1),
            MonTrace::new(3, None, 0, 3, 1),
        ];
        for trace in &mut traces { assert!(trace.step(&battlers, &shakes)); }
        let mut oam = Vec::new();
        for trace in &mut traces { trace.animate_children(&mut oam); }
        assert_eq!(oam.iter().map(|p| (p.actor, p.offset, p.rank())).collect::<Vec<_>>(),
                   [(3, [7, 8], 562), (1, [3, 4], 296)]);
        assert!(!traces[2].step(&battlers, &shakes));
        oam.clear();
        for trace in &mut traces { trace.animate_children(&mut oam); }
        assert_eq!(oam.len(), 1);
        assert!(!traces[0].step(&battlers, &shakes));
        assert!(traces[1].step(&battlers, &shakes));
    }

    #[test]
    fn real_scripts_choose_the_acting_battlers_friendship_at_each_boundary() {
        for (move_name, cases) in [
            ("RETURN", [(60,"ReturnWeak"),(61,"ReturnMedium"),(91,"ReturnMedium"),
                        (92,"ReturnStrong"),(200,"ReturnStrong"),(201,"ReturnStrongest")]),
            ("FRUSTRATION", [(30,"Frustration_Strongest"),(31,"Frustration_Strong"),(100,"Frustration_Strong"),
                             (101,"Frustration_Medium"),(200,"Frustration_Medium"),(201,"Frustration_Weak")]),
        ] {
            for (value, label) in cases {
                for actor in 0..4 {
                    let mut vm = MoveAnim::new(MoveAnimsDb::shared(), move_name, actor % 2 == 0, actor % 2 != 0, 0).unwrap();
                    vm.configure_doubles(actor, actor ^ 1, std::array::from_fn(|_| "CHARMANDER".into())).unwrap();
                    vm.friendship = [255; 4];
                    vm.friendship[actor] = value;
                    assert!((0..16).any(|_| { vm.tick(); vm.script_label() == label }),
                            "{move_name}, battler {actor}, friendship {value}");
                }
            }
        }
    }
}
