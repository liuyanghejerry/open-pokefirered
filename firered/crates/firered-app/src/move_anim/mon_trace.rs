//! AnimTask_TraceMonBlended and its uncounted AnimMonTrace children.

use super::{AnimBand, AnimSprite, BattlerAnchor, MoveAnim};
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
}

impl TracePicture {
    pub(crate) fn rank(self) -> i32 {
        (self.priority << 8) | [30, 40, 20, 50][self.actor]
    }
}

impl MoveAnim<'_> {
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
            children: Vec::new(),
        }
    }

    /// AnimateSprites destroys the child on the callback *after* reaching zero.
    /// BuildOamBuffer sees the surviving children before RunTasks creates more.
    pub(super) fn animate_children(&mut self, oam: &mut Vec<TracePicture>) {
        self.children.retain_mut(|child| {
            if child.remaining == 0 { return false; }
            child.remaining = child.remaining.wrapping_sub(1);
            oam.push(child.picture);
            true
        });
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
