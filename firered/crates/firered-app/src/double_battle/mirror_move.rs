//! MOVEEND_MIRROR_MOVE, its incoming-history banks, and EffectMirrorMove.
use super::{battler_index, Action, DoubleBattle, LiveDoubleStrike, Side};
use crate::game::BattleLearnPage;
use dotzuki_renderer::input::InputState;
use firered_data::{EncounterRng, Pokedex, TypeChart};

pub(super) type History = firered_data::battle::mirror_move::History<4>;

fn usable(name: &str) -> bool {
    !matches!(
        name,
        "NONE" | "MOVE_NONE" | "UNAVAILABLE" | "MOVE_UNAVAILABLE"
    )
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Text,
    Pause(u8),
    Choose,
    Call,
    FailurePp,
    FailureData,
    FailureCaption,
    FailureText,
}

pub(super) struct Call {
    pub(super) action: Action,
    phase: Phase,
    chosen: Option<String>,
    payment: Option<(usize, u8)>,
}

pub(super) enum Outcome {
    Waiting,
    Call(Action, String),
    Failed,
}

impl DoubleBattle {
    pub(super) fn record_mirror_move(
        &mut self,
        actor: (Side, usize),
        target: (Side, usize),
        chosen: Option<&str>,
        obeyed: bool,
        result: u8,
        fainted: u8,
    ) {
        let a = battler_index(actor.0, actor.1);
        let t = battler_index(target.0, target.1);
        let Some(chosen) = chosen.filter(|name| usable(name)) else {
            return;
        };
        if self.native_absent[a]
            || self.native_selected_absent(a)
            || !obeyed
            || a == t
            || fainted & (1 << t) != 0
            || result & 0x29 != 0
            || !self.catalog.move_(chosen).is_some_and(|mv| mv.mirror_move)
        {
            return;
        }
        self.mirror_move.last[t] = Some(chosen.into());
        self.mirror_move.from[t][a] = Some(chosen.into());
    }

    pub(super) fn start_mirror_move(&mut self, dex: &Pokedex, chart: &TypeChart, action: &Action) {
        if !self.live_action_callbacks {
            if let Some(name) = self
                .mirror_move
                .choose(battler_index(action.side, action.slot), &mut self.rng)
            {
                self.execute_called_move(dex, chart, action, name);
            } else {
                let payment = self.pay_action_pp(action, 1);
                self.commit_action_pp(action, payment);
                self.native_move_failed(true);
                self.messages.push("The MIRROR MOVE failed!".into());
            }
            return;
        }
        let position = self
            .messages
            .len()
            .checked_sub(1)
            .expect("Mirror Move attack string");
        let printer = BattleLearnPage::new_script_wait(
            &self.messages[position].replace('\n', "\\n"),
            0,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.mirror = Some(Call {
            action: action.clone(),
            phase: Phase::Text,
            chosen: None,
            payment: None,
        });
        self.live_strike = Some(page);
    }

    pub(super) fn tick_mirror_move(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> Outcome {
        let mut call = page.mirror.take().unwrap();
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        match call.phase {
            Phase::Text | Phase::FailureText => {
                let (done, sounds) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(sounds);
                if done || page.printer.script_wait_finished() {
                    if matches!(call.phase, Phase::FailureText) {
                        return Outcome::Failed;
                    }
                    call.phase = Phase::Pause(64);
                }
            }
            Phase::Pause(left) => {
                call.phase = if left > 1 {
                    Phase::Pause(left - 1)
                } else {
                    Phase::Choose
                }
            }
            Phase::Choose => {
                call.chosen = self.mirror_move.choose(
                    battler_index(call.action.side, call.action.slot),
                    &mut self.rng,
                );
                call.phase = if call.chosen.is_some() {
                    Phase::Call
                } else {
                    Phase::FailurePp
                };
            }
            Phase::Call => return Outcome::Call(call.action, call.chosen.unwrap()),
            Phase::FailurePp => {
                call.payment = self.pay_action_pp(&call.action, 1);
                call.phase = Phase::FailureData;
            }
            Phase::FailureData => {
                self.commit_action_pp(&call.action, call.payment.take());
                call.phase = Phase::FailureCaption;
            }
            Phase::FailureCaption => {
                self.native_move_failed(true);
                page.printer = BattleLearnPage::new_script_wait("The MIRROR MOVE failed!", 64, per);
                call.phase = Phase::FailureText;
            }
        }
        page.mirror = Some(call);
        Outcome::Waiting
    }

    pub(crate) fn mirror_move_debug(&self) -> serde_json::Value {
        serde_json::json!({"last":self.mirror_move.last,"from":self.mirror_move.from,
            "call":self.live_strike.as_ref().and_then(|p|p.mirror.as_ref()).map(|c|serde_json::json!({
                "actor":battler_index(c.action.side,c.action.slot),"phase":format!("{:?}",c.phase),
                "chosen":c.chosen}))})
    }
}

#[cfg(test)]
mod tests;
