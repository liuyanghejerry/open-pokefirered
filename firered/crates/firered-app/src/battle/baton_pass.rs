//! Baton Pass is a move child, never a voluntary-switch action. Its choice
//! follows attackcanceler, attackstring, PP and the completed move animation.
use super::{native_action, Battle, Step};
use firered_data::{Pokedex, StatusCondition};

impl Battle {
    pub(super) fn prepare_single_baton_pass(
        &mut self,
        context: &mut native_action::ActionContext,
        mv: &firered_data::MoveData,
        steps: &mut Vec<Step>,
    ) {
        steps.extend(context.attack_string(self));
        context.pp(self, mv, false);
        let eligible = if context.player {
            self.party.iter().skip(1).any(|m| m.hp != 0 && !m.is_egg)
        } else {
            self.enemy_queue.iter().any(|m| m.hp != 0 && !m.is_egg)
        };
        // SWITCH_IGNORE_ESCAPE_PREVENTION: neither binding nor abilities
        // are checked, but a living, non-egg reserve is still required.
        if !eligible {
            self.native_single_move_flag(0x20);
            steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
        steps.push(Step::CallerAnimation {
            player: context.player,
            target: usize::from(!context.player),
            move_name: context.current.clone(),
        });
        steps.push(Step::ChooseBatonPass {
            player: context.player,
        });
    }

    pub(super) fn single_baton_choice_pending(&self) -> bool {
        matches!(
            self.script.get(self.script_pos),
            Some(Step::ChooseBatonPass { player: true })
        )
    }

    pub(super) fn complete_single_baton_pass(
        &mut self,
        dex: &Pokedex,
        player: bool,
        slot: usize,
    ) -> Vec<Step> {
        // The selected move ticket remains active across party/Summary and
        // the entry child. Its existing FinishChosenAction resumes afterward;
        // do not start another turn, intercept Pursuit or emit an End2 here.
        if player {
            self.execute_player_switch_tail(dex, slot, true)
        } else {
            if self.enemy.ability.as_deref() == Some("NATURAL_CURE") {
                self.enemy_status = StatusCondition::None;
            }
            self.install_enemy_from_queue(slot, true);
            self.switch_in_clear(false, true);
            vec![
                Step::EnemyDisplay {
                    mon: Box::new(self.enemy.clone()),
                    status: self.enemy_status,
                    reset_hp: true,
                },
                Step::ShowText(format!(
                    "{} sent out {}!",
                    self.trainer_name,
                    self.enemy.display_name()
                )),
                Step::SingleReplacementEntry { player: false },
            ]
        }
    }
}

#[cfg(test)]
mod tests;
