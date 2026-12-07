//! Residual effects retain their cursor while a message or child controller runs.
use super::super::{DoubleBattle, Side};
use firered_data::Pokedex;

pub(super) const BATTLER_STEPS: usize = 17;

#[derive(Clone, Copy)]
enum Phase {
    Timers,
    Wish,
    Weather,
    Battlers(usize, usize),
    ReplaceAfterBattlers,
    Future,
    Replace,
    Perish(usize),
    ReplaceAfterPerish,
    End,
}

pub(in super::super) struct Runtime {
    order: Vec<(Side, usize)>,
    phase: Phase,
}

impl Runtime {
    pub(super) fn new(order: Vec<(Side, usize)>) -> Self {
        Self {
            order,
            phase: Phase::Timers,
        }
    }
}

impl DoubleBattle {
    #[inline(never)]
    pub(in super::super) fn resume_residual(&mut self, dex: &Pokedex) -> bool {
        let Some(mut run) = self.end_turn.take() else {
            return true;
        };
        loop {
            if self.live_action_callbacks
                && (!self.messages.is_empty() || self.live_strike.is_some())
            {
                self.end_turn = Some(run);
                return false;
            }
            run.phase = match run.phase {
                Phase::Timers => {
                    self.ent_side_timers();
                    Phase::Wish
                }
                Phase::Wish => {
                    self.ent_wish();
                    Phase::Weather
                }
                Phase::Weather => {
                    self.ent_weather(dex, &run.order);
                    Phase::Battlers(0, 0)
                }
                Phase::Battlers(index, step) => {
                    if index == run.order.len() {
                        Phase::ReplaceAfterBattlers
                    } else {
                        let (side, slot) = run.order[index];
                        self.ent_battler_step(side, slot, step);
                        if step + 1 == BATTLER_STEPS {
                            Phase::Battlers(index + 1, 0)
                        } else {
                            Phase::Battlers(index, step + 1)
                        }
                    }
                }
                Phase::ReplaceAfterBattlers => {
                    self.faint_pass(dex);
                    self.replace_fainted(dex);
                    if self.outcome.is_some() {
                        Phase::End
                    } else {
                        Phase::Future
                    }
                }
                Phase::Future => {
                    self.ent_future_attacks();
                    Phase::Replace
                }
                Phase::Replace => {
                    self.faint_pass(dex);
                    self.replace_fainted(dex);
                    if self.outcome.is_some() {
                        Phase::End
                    } else {
                        Phase::Perish(0)
                    }
                }
                Phase::Perish(index) => {
                    let (side, slot) = run.order[index];
                    self.ent_perish(side, slot);
                    if index == 3 {
                        Phase::ReplaceAfterPerish
                    } else {
                        Phase::Perish(index + 1)
                    }
                }
                Phase::ReplaceAfterPerish => {
                    self.faint_pass(dex);
                    self.replace_fainted(dex);
                    Phase::End
                }
                Phase::End => return true,
            };
        }
    }
}
