//! AnimTask_TransformMon's shared mosaic callback. The task grows the
//! BG mosaic every third callback, changes graphics, then reverses it.
use super::{MoveAnim, SpawnRecord, TaskMachine};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Forecast,
    Transform,
    GhostUnveil,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct State {
    pub kind: Kind,
    pub actor: usize,
    pub form: u8,
    pub mosaic: u8,
    pub applied: bool,
    phase: u8,
    counter: u8,
}

impl State {
    fn new(actor: usize, form: u8) -> Self {
        // Cmd_createvisualtask invokes phase 0 immediately.
        Self {
            kind: Kind::Forecast,
            actor,
            form,
            mosaic: 0,
            applied: false,
            phase: 1,
            counter: 0,
        }
    }
    pub(crate) fn ghost_unveil(actor: usize, form: u8) -> Self {
        Self {
            kind: Kind::GhostUnveil,
            ..Self::new(actor, form)
        }
    }

    pub(crate) fn observation(&self) -> [u8; 4] {
        [
            self.phase,
            self.counter,
            self.mosaic,
            u8::from(self.applied),
        ]
    }

    pub(crate) fn step(&mut self) -> bool {
        match self.phase {
            1 | 3 => {
                let old = self.counter;
                self.counter += 1;
                if old > 1 {
                    self.counter = 0;
                    if self.phase == 1 {
                        self.mosaic += 1;
                        if self.mosaic == 15 {
                            self.phase = 2;
                        }
                    } else {
                        self.mosaic -= 1;
                        if self.mosaic == 0 {
                            self.phase = 4;
                        }
                    }
                }
            }
            2 => {
                self.applied = true;
                self.phase = 3;
            }
            4 => return false,
            _ => unreachable!(),
        }
        true
    }
}

impl MoveAnim<'_> {
    pub(crate) fn replace_battler_species(&mut self, id: usize, species: String) {
        if let Some((_, _, names)) = &mut self.double_participants {
            names[id] = species;
        } else {
            self.species[id] = species;
        }
    }
    pub(super) fn castform_task(&mut self, name: &str, argument: i32) -> bool {
        match name {
            "AnimTask_IsMonInvisible" => {
                self.args[7] = i32::from(!self.battler_visible[self.attacker_slot()]);
            }
            "AnimTask_CastformGfxChange" => {
                let mut state = State::new(self.attacker_slot(), self.battle_animation_arg as u8);
                state.applied = true;
                state.phase = 4;
                self.form_change = Some(state);
            }
            "AnimTask_TransformMon" if argument == 0 || argument == 1 => {
                let mut state = State::new(self.attacker_slot(), self.battle_animation_arg as u8);
                if argument == 0 {
                    state.kind = Kind::Transform;
                }
                if self.main_move_controller && !self.native_frame_open {
                    state.step();
                }
                self.form_change = Some(state);
                self.push_task(name, (TaskMachine::Castform, 0), false);
                self.pc += 1;
                return true;
            }
            _ => return false,
        }
        self.spawn_log.push(SpawnRecord {
            kind: "task",
            name: name.into(),
            default_lifetime: false,
        });
        self.pc += 1;
        true
    }

    pub(crate) fn castform_graphics_applied(&self) -> bool {
        self.form_change
            .is_some_and(|s| s.applied && s.kind == Kind::Forecast)
    }
    pub(crate) fn transform_graphics_applied(&self) -> bool {
        self.form_change
            .is_some_and(|s| s.applied && s.kind == Kind::Transform)
    }
    pub(crate) fn drawn_castform(&self) -> Option<State> {
        self.drawn_form_change
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    #[test]
    fn castform_task_changes_graphics_between_two_45_callback_mosaic_legs() {
        let mut task = State::new(3, 2);
        for frame in 1..=45 {
            assert!(task.step());
            assert_eq!(task.mosaic, frame / 3);
            assert!(!task.applied);
        }
        assert!(task.step());
        assert!(task.applied && task.mosaic == 15);
        for frame in 1..=45 {
            assert!(task.step());
            assert_eq!(task.mosaic, 15 - frame / 3);
        }
        assert!(!task.step());
    }

    #[test]
    fn shared_mosaic_matches_original_transform_mon_type255_callbacks() {
        let rows: Vec<Vec<u16>> = include_str!("../../tests/fixtures/ghost_unveil/transform.txt")
            .lines()
            .map(|s| s.split(',').skip(1).map(|v| v.parse().unwrap()).collect())
            .collect();
        let mut state = State::ghost_unveil(1, 0);
        for row in rows {
            let running = if row[0] == 0 { true } else { state.step() };
            let [phase, counter, mosaic, applied] = state.observation();
            assert_eq!(
                [
                    u16::from(phase),
                    u16::from(counter),
                    u16::from(mosaic),
                    u16::from(mosaic) * 0x11,
                    u16::from(running),
                    u16::from(applied),
                    u16::from(applied),
                    u16::from(!running)
                ],
                row[1..]
            );
        }
    }

    #[test]
    fn castform_original_script_uses_real_callbacks_and_invisible_branch() {
        for visible in [true, false] {
            let mut a = MoveAnim::from_label(
                MoveAnimsDb::shared(),
                "General_CastformChange",
                false,
                false,
                0,
            )
            .unwrap();
            a.bind_double_participants(
                3,
                3,
                [
                    "CASTFORM".into(),
                    "CASTFORM".into(),
                    "CASTFORM".into(),
                    "CASTFORM".into(),
                ],
            );
            a.bind_battle_animation_arg(2);
            a.bind_battler_visibility([true, true, true, visible]);
            let mut ticks = 0;
            while !a.is_done() && ticks < 500 {
                a.tick();
                ticks += 1;
            }
            assert!(a.is_done() && a.castform_graphics_applied());
            assert_eq!(a.form_change.unwrap().actor, 3);
            assert_eq!(a.form_change.unwrap().form, 2);
            assert_eq!(ticks > 90, visible);
            assert!(
                a.spawn_log.iter().all(|e| !e.default_lifetime),
                "no guessed callback lifetime"
            );
            assert_eq!(a.rng_calls, 0);
        }
    }

    #[test]
    fn transform_original_script_uses_the_same_mosaic_without_rng_or_fallback() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "TRANSFORM", true, false, 0).unwrap();
        a.species = ["DITTO".into(), "CASTFORM".into()];
        a.bind_battle_animation_arg(2);
        let mut graphics = false;
        let mut publication_delay = false;
        for _ in 0..500 {
            if a.is_done() {
                break;
            }
            a.tick();
            graphics |= a.transform_graphics_applied();
            publication_delay |=
                a.transform_graphics_applied() && a.drawn_castform().is_some_and(|s| !s.applied);
        }
        assert!(a.is_done() && graphics && publication_delay);
        assert!(!a.castform_graphics_applied());
        assert_eq!(a.form_change.unwrap().form, 2);
        assert_eq!(a.form_change.unwrap().kind, Kind::Transform);
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        assert_eq!(a.rng_calls, 0);
    }
}
