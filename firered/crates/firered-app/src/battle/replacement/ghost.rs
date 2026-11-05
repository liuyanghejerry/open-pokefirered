//! BattleScript_TooScaredToMove / GhostGetOutGetOut keep the chosen action's
//! parent MoveEnd while the real text and General-animation controllers run.
use super::{Battle, Command, Phase as OwnerPhase, Replacement};
use crate::battle_sendout::GeneralAnimation;

#[derive(Default)]
pub(super) struct Script {
    phase: Phase,
    pause: u8,
}
#[derive(Default, Debug, Clone, Copy)]
enum Phase {
    #[default]
    Caption,
    WaitMessage,
    Animation,
    Pause,
    Return,
    MoveEnd,
    Done,
}

enum Instruction {
    Continue,
    Caption,
    Animation,
    MoveEnd,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"pause":self.pause})
    }
}

impl Script {
    fn step(&mut self, player: bool, animations: bool, semi_invulnerable: bool) -> Instruction {
        match self.phase {
            Phase::Caption => {
                self.phase = if player {
                    Phase::WaitMessage
                } else {
                    Phase::Animation
                };
                return Instruction::Caption;
            }
            Phase::WaitMessage => {
                self.pause += 1;
                if self.pause == 64 {
                    self.pause = 0;
                    self.phase = Phase::Animation;
                }
            }
            Phase::Animation => {
                if !animations {
                    self.phase = Phase::Pause;
                } else {
                    self.phase = Phase::MoveEnd;
                    if !semi_invulnerable {
                        return Instruction::Animation;
                    }
                }
            }
            Phase::Pause => {
                self.pause += 1;
                if self.pause == 32 {
                    self.pause = 0;
                    self.phase = Phase::Return;
                }
            }
            Phase::Return => self.phase = Phase::MoveEnd,
            Phase::MoveEnd | Phase::Done => {
                self.phase = Phase::Done;
                return Instruction::MoveEnd;
            }
        }
        Instruction::Continue
    }
}

impl Battle {
    pub(super) fn tick_single_ghost(&mut self, r: &mut Replacement) {
        let animations = self.anim_on && self.native_move_marker & (1 << 7) == 0;
        let semi_invulnerable = super::super::semi_target_move(self, !r.player).is_some();
        match r.ghost.step(r.player, animations, semi_invulnerable) {
            Instruction::Caption => {
                let text = crate::battle_text::wild_intro::ghost_turn(
                    r.player,
                    self.player.display_name(),
                );
                self.put_native_raw_message(text.id, text.display, text.raw);
                self.emit_single_replacement(r, Command::Text);
            }
            Instruction::Animation => self.emit_single_replacement(
                r,
                Command::GeneralAnimation(if r.player {
                    GeneralAnimation::MonScared
                } else {
                    GeneralAnimation::GhostGetOut
                }),
            ),
            Instruction::MoveEnd => r.phase = OwnerPhase::Done,
            Instruction::Continue => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ghost_scripts_match_original_print_wait_pause_return_and_controller_gates() {
        let rows: Vec<Vec<u16>> =
            include_str!("../../../tests/fixtures/ghost_animation/script.txt")
                .lines()
                .map(|line| line.split(',').map(|s| s.parse().unwrap()).collect())
                .collect();
        for player in 0..2 {
            for off in 0..2 {
                for semi in 0..2 {
                    let mut script = Script::default();
                    let mut exec = 0;
                    let mut busy = 0;
                    let mut done = false;
                    for row in rows.iter().filter(|r| r[..3] == [player, off, semi]) {
                        let mut command = 0;
                        if exec == 0 {
                            match script.step(player != 0, off == 0, semi != 0) {
                                Instruction::Continue => {}
                                Instruction::Caption => {
                                    command = if player != 0 { 378 } else { 379 };
                                    exec = 1 << (1 - player);
                                    busy = 7;
                                }
                                Instruction::Animation => {
                                    command = if player != 0 { 23 } else { 24 };
                                    exec = 1 << (1 - player);
                                    busy = 30;
                                }
                                Instruction::MoveEnd => {
                                    done = true;
                                }
                            }
                        }
                        assert_eq!(
                            row[4..],
                            [
                                script.phase as u16,
                                u16::from(script.pause),
                                exec,
                                command,
                                u16::from(done)
                            ],
                            "{row:?}"
                        );
                        if busy != 0 {
                            busy -= 1;
                            if busy == 0 {
                                exec = 0;
                            }
                        }
                    }
                    assert!(done);
                }
            }
        }
    }
}
