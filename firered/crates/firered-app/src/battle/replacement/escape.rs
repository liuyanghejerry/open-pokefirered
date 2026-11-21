//! HandleEndTurn_RanFromBattle and its three native scripts. The successful
//! TryRunFromBattle battler can differ from the current BS_ATTACKER.
use super::{Battle, Command, Phase as OwnerPhase, Reason, Replacement};
use crate::battle::run::Refusal;
use crate::battle_sendout::GeneralAnimation;
use firered_data::battle::escape::Method;

mod oak;

#[derive(Default)]
pub(super) struct State {
    pub(super) flee_type: [u8; 2],
    last_item: Option<String>,
    menu_underlay: bool,
    voice: Option<oak::Warning>,
}

#[derive(Default)]
pub(super) struct Script {
    phase: Phase,
    pause: u8,
    selection: bool,
}

#[derive(Default, Debug, Clone, Copy)]
enum Phase {
    #[default]
    Animation,
    Pause,
    Return,
    Caption,
    WaitMessage,
    End,
    Done,
    TrainerBranch,
}

enum Instruction {
    Continue,
    Animation,
    Caption,
    End,
}

impl Script {
    pub(super) fn new(flee_type: u8) -> Self {
        Self {
            phase: if flee_type == 1 {
                Phase::Animation
            } else {
                Phase::Caption
            },
            pause: 0,
            selection: false,
        }
    }
    pub(super) fn for_reason(reason: Reason, flee_type: u8) -> Self {
        let mut script = Self::new(if reason == Reason::Escape {
            flee_type
        } else {
            0
        });
        if let Reason::SelectionRefusal(refusal) = reason {
            script.selection = true;
            if matches!(refusal, Refusal::Trainer | Refusal::Tutorial) {
                script.phase = Phase::TrainerBranch;
            }
        }
        script
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"pause":self.pause})
    }
    fn step(&mut self, animations: bool, semi_invulnerable: bool) -> Instruction {
        match self.phase {
            Phase::Animation => {
                if !animations {
                    self.phase = Phase::Pause;
                } else {
                    self.phase = Phase::Caption;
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
            Phase::Return => self.phase = Phase::Caption,
            Phase::Caption => {
                self.phase = if self.selection {
                    Phase::End
                } else {
                    Phase::WaitMessage
                };
                return Instruction::Caption;
            }
            Phase::TrainerBranch => self.phase = Phase::Caption,
            Phase::WaitMessage => {
                self.pause += 1;
                if self.pause == 64 {
                    self.pause = 0;
                    self.phase = Phase::End;
                }
            }
            Phase::End | Phase::Done => {
                self.phase = Phase::Done;
                return Instruction::End;
            }
        }
        Instruction::Continue
    }
}

impl Battle {
    pub(in crate::battle) fn retain_escape_action_menu(&mut self) {
        // ChooseAction writes B_WIN_ACTION_PROMPT immediately. HandleAction_Run
        // leaves BG0_Y at 160; PrintString alone selects the message row later.
        self.single_replacement.escape.menu_underlay = true;
        self.typing = false;
    }
    pub(in crate::battle) fn escape_keeps_action_menu(&self) -> bool {
        // Selection and HandleAction_Run leave BG0_Y unchanged. This also
        // covers the interval before the failure/ending script starts; its
        // PrintString is the sole owner that clears this retained menu.
        self.single_replacement.escape.menu_underlay
    }
    pub(in crate::battle) fn record_single_escape(&mut self, method: Method) {
        // TryRunFromBattle writes only the runner's fleeType. A fainted
        // player's NO never assigns gBattlerAttacker to that player.
        match method {
            Method::Item => {
                self.single_replacement.escape.flee_type[0] = 1;
                self.single_replacement.escape.last_item = self.player.held_item.clone();
            }
            Method::Ability => {
                self.single_replacement.escape.flee_type[0] = 2;
                self.native_last_used_ability =
                    super::super::native_action::ability_id(Some("RUN_AWAY"));
            }
            Method::Speed | Method::Ghost => {}
        }
    }

    pub(super) fn tick_single_escape(&mut self, r: &mut Replacement) {
        let animations = self.anim_on && self.native_move_marker & (1 << 7) == 0;
        let semi_invulnerable = super::super::semi_target_move(self, !r.player).is_some();
        match r.escape.step(animations, semi_invulnerable) {
            Instruction::Animation => self.emit_single_replacement(
                r,
                Command::GeneralAnimation(GeneralAnimation::SmokeBallEscape),
            ),
            Instruction::Caption => {
                self.single_replacement.escape.menu_underlay = false;
                if let Reason::SelectionRefusal(refusal) = r.reason {
                    if refusal == Refusal::Items {
                        self.put_native_message(323, "Items can't be used now.".into(), &[0xfc, 0x08, 64]);
                        self.emit_single_replacement(r, Command::Text);
                        return;
                    }
                    let id = match refusal {
                        Refusal::Items => unreachable!(),
                        Refusal::Trapped => 226,
                        Refusal::Ability => 33,
                        Refusal::Trainer => 225,
                        Refusal::Tutorial => 227,
                    };
                    let ability = self
                        .enemy
                        .ability
                        .as_deref()
                        .unwrap_or("")
                        .replace('_', " ");
                    let mon = self.enemy_party_mon();
                    let name: String = mon.display_name().chars().take(10).collect();
                    let text =
                        crate::battle_text::escape::refusal(id, &format!("Wild {name}"), &ability);
                    self.put_native_raw_message(text.id, text.display, text.raw);
                    if refusal == Refusal::Tutorial {
                        self.start_oak_run_warning();
                    }
                    self.emit_single_replacement(r, Command::Text);
                    return;
                }
                if r.reason == Reason::EnemyEscape
                    || (r.reason == Reason::EscapeFailed && !r.player)
                {
                    let mon = self.enemy_party_mon();
                    let text = crate::battle_text::escape::opponent(
                        mon.display_name(),
                        r.reason == Reason::EscapeFailed,
                    );
                    self.put_native_raw_message(text.id, text.display, text.raw);
                    self.emit_single_replacement(r, Command::Text);
                    return;
                }
                if r.reason == Reason::EscapeFailed {
                    // gNoEscapeStringIds[B_MSG_CANT_ESCAPE_2]. The original
                    // paragraph waits for A/B before waitmessage64 and end2.
                    self.put_native_message(274, "Can't escape!".into(), &[0xfb]);
                    self.emit_single_replacement(r, Command::Text);
                    return;
                }
                let actor = usize::from(!r.player);
                let mon = if r.player { &self.player } else { &self.enemy };
                let item = self
                    .single_replacement
                    .escape
                    .last_item
                    .as_deref()
                    .unwrap_or("");
                let item = firered_data::ItemDb::shared().display_name(item);
                let ability = mon.ability.as_deref().unwrap_or("").replace('_', " ");
                let text = crate::battle_text::escape::text(
                    self.single_replacement.escape.flee_type[actor],
                    actor as u8,
                    mon.display_name(),
                    &item,
                    &ability,
                );
                self.put_native_raw_message(text.id, text.display, text.raw);
                self.emit_single_replacement(r, Command::Text);
            }
            Instruction::End => r.phase = OwnerPhase::Done,
            Instruction::Continue => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_script_selection_and_commands_match_original_c() {
        let rows: Vec<Vec<u16>> = include_str!("../../../tests/fixtures/escape_ending/script.csv")
            .lines()
            .map(|l| l.split(',').map(|s| s.parse().unwrap()).collect())
            .collect();
        for actor in 0..2 {
            for method in 0..3 {
                for off in 0..2 {
                    for semi in 0..2 {
                        let kind = if actor == 0 { method as u8 } else { 0 };
                        let mut script = Script::new(kind);
                        let mut exec = 0;
                        let mut busy = 0;
                        let mut done = false;
                        for row in rows.iter().filter(|r| r[..4] == [actor, method, off, semi]) {
                            let mut command = 0;
                            if exec == 0 {
                                match script.step(off == 0, semi != 0) {
                                    Instruction::Continue => {}
                                    Instruction::Animation => {
                                        command = 8;
                                        exec = 1 << actor;
                                        busy = 30;
                                    }
                                    Instruction::Caption => {
                                        command = match kind {
                                            1 => 338,
                                            2 => 339,
                                            _ => 223,
                                        };
                                        exec = 1 << actor;
                                        busy = 7;
                                    }
                                    Instruction::End => done = true,
                                }
                            }
                            assert_eq!(
                                row[5..],
                                [script.phase as u16, u16::from(script.pause), exec, command],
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
}
