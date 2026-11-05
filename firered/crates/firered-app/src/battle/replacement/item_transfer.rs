//! Item-transfer SetMonData, general animation and print/wait subroutines.
//! The caller retains MoveEnd/ActionFinished while real controllers return.
use super::{Battle, Command, Phase, Reason, Replacement, Step};
use crate::battle::move_end::ItemCommand;

#[derive(Default)]
pub(super) struct Script {
    command: Option<ItemCommand>,
    phase: u8,
    wait: u8,
    pub(super) followups: Vec<Step>,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        let command = self.command.as_ref().map(|c| match c {
            ItemCommand::Data(_) => "Data",
            ItemCommand::Animation { .. } => "Animation",
            ItemCommand::Text { .. } => "Text",
        });
        serde_json::json!({"command":command,"phase":self.phase,"wait":self.wait})
    }
}

impl Battle {
    pub(in crate::battle) fn run_single_item_command(
        &mut self,
        command: ItemCommand,
        steps: &mut Vec<Step>,
    ) -> bool {
        if self.start_single_item_command(command.clone()) {
            return true;
        }
        self.single_item_command_fallback(command, steps);
        false
    }

    fn start_single_item_command(&mut self, command: ItemCommand) -> bool {
        if !self.start_single_replacement(true, 0, Reason::ItemTransfer) {
            return false;
        }
        self.single_replacement
            .active
            .as_mut()
            .unwrap()
            .transfer
            .command = Some(command);
        true
    }

    pub(super) fn tick_single_item_command(&mut self, r: &mut Replacement) {
        let command = r.transfer.command.as_ref().unwrap().clone();
        match command {
            ItemCommand::Data(items) => {
                if r.transfer.phase == 0 {
                    self.emit_single_replacement_at(r, 0, Command::HeldItems(items));
                    let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
                    state.exec_mask |= 2;
                    state.completed_mask &= !2;
                    state.controllers[1] = super::sendout::Controller::Dummy;
                    r.transfer.phase = 1;
                } else {
                    r.phase = Phase::Done;
                }
            }
            ItemCommand::Animation { player, label } => {
                // Cmd_playanimation's disabled-animation pause precedes its
                // semi-invulnerable gate. Substitute handling stays with the
                // existing general-animation controller.
                if !self.anim_on {
                    r.transfer.wait += 1;
                    if r.transfer.wait == 32 {
                        r.phase = Phase::Done;
                    }
                } else {
                    if crate::battle::semi_target_move(self, player).is_none() {
                        r.transfer.followups.push(Step::PlayLabelAnim {
                            label,
                            attacker_is_player: player,
                            target_is_player: !player,
                            controller_behind_substitute: if player {
                                self.enemy_sub != 0
                            } else {
                                self.player_sub != 0
                            },
                        });
                    }
                    r.phase = Phase::Done;
                }
            }
            ItemCommand::Text { id, pages } => {
                if r.transfer.phase == 0 {
                    self.put_native_message_pages(id, &pages);
                    self.emit_single_replacement_at(
                        r,
                        self.single_action_owner.native_attacker() as u8,
                        Command::Text,
                    );
                    r.transfer.phase = 1;
                } else {
                    r.transfer.wait += 1;
                    if r.transfer.wait == 64 {
                        r.phase = Phase::Done;
                    }
                }
            }
        }
    }

    fn single_item_command_fallback(&mut self, command: ItemCommand, steps: &mut Vec<Step>) {
        match command {
            ItemCommand::Data(items) => {
                for (id, item) in items.into_iter().enumerate() {
                    self.write_single_item_packet(id, item);
                }
            }
            ItemCommand::Text { id, pages } => {
                steps.extend(pages.into_iter().map(|text| Step::NativeText {
                    string_id: id,
                    text,
                    suffix: Vec::new(),
                }));
            }
            ItemCommand::Animation { player, label } => {
                if self.anim_on {
                    steps.push(Step::PlayLabelAnim {
                        label,
                        attacker_is_player: player,
                        target_is_player: !player,
                        controller_behind_substitute: false,
                    });
                }
            }
        }
    }
}
