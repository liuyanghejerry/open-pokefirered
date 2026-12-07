//! ActionSwitch owns its Pursuit calls and its eventual End2 return.
use super::super::{
    battler_index, Action, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side,
};
use super::{finish::Stage, pursuit, Phase, Reason, Selection};
use crate::game::BattleLearnPage;
use dotzuki_renderer::input::InputState;
use firered_data::{Pokedex, StatusCondition};

pub(super) struct Switch {
    pub action: Action,
    pub(super) candidates: [(Action, Option<usize>); 2],
    pub(super) next: usize,
    pub flags: u8,
    pub banded: bool,
    pub(super) caption_done: bool,
    pub waiting_exp: bool,
}

impl DoubleBattle {
    fn outgoing_switch_caption(&self, action: &Action) -> String {
        let name = self.battler(action.side, action.slot).mon.display_name();
        if action.side == Side::Player {
            format!("{name}, that's enough!\nCome back!")
        } else {
            format!("{}\nwithdrew {name}!", self.trainer_name)
        }
    }

    #[inline(never)]
    pub(in crate::double_battle) fn execute_action_switch(
        &mut self,
        dex: &Pokedex,
        action: &Action,
        actions: &[Action; 4],
    ) {
        self.begin_native_switch(action);
        self.begin_action_switch_return(battler_index(action.side,action.slot));
        let candidates = [1, 0].map(|slot| {
            let index = actions
                .iter()
                .position(|a| a.side == action.side.other() && a.slot == slot)
                .unwrap();
            (actions[index].clone(), self.selected_move_slots[index])
        });
        let mut switch = Switch {
            action: action.clone(),
            candidates,
            next: 0,
            flags: 0,
            banded: false,
            caption_done: false,
            waiting_exp: false,
        };
        let text = self.outgoing_switch_caption(action);
        if self.replacement.connected {
            self.replacement.ordinary = Some(switch);
            self.start_action_switch_page(&text);
        } else {
            self.messages.push(text);
            while let Some((pursuer, slot)) = self.next_switch_pursuit(&mut switch) {
                self.pursuit_immediate(dex, &mut switch, pursuer, slot);
            }
            self.native_action_actor(action);
            self.replacement.return_script.as_mut().unwrap().stage = Stage::Replacing;
            self.replacement.ordinary = Some(switch);
            self.finish_switch_immediate(dex, action);
        }
    }

    fn start_action_switch_page(&mut self, text: &str) {
        let position = self.messages.len();
        self.messages.push(text.to_string());
        let printer = BattleLearnPage::new_script_wait(
            &text.replace('\n', "\\n"),
            0,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::ActionSwitch;
        self.live_strike = Some(page);
    }

    /// Cmd_jumpifnopursuitswitchdmg: selected target/move, not Encore's
    /// eventual move or Follow Me's target. No HP/absence test on pursuer.
    pub(super) fn next_switch_pursuit(&mut self, switch: &mut Switch) -> Option<(Action, usize)> {
        while switch.next < 2 {
            let (action, physical) = &switch.candidates[switch.next];
            switch.next += 1;
            self.native_global_target = battler_index(action.side, action.slot) as u8;
            let actor = self.battler(action.side, action.slot);
            if action.is_item
                || action.is_switch
                || action.move_name != "PURSUIT"
                || action.target_battler() != (switch.action.side, switch.action.slot)
                || matches!(
                    actor.status,
                    StatusCondition::Sleep(1..) | StatusCondition::Freeze
                )
                || actor.truant_slack
                || self.battler(switch.action.side, switch.action.slot).mon.hp == 0
            {
                continue;
            }
            let physical = physical
                .or_else(|| actor.mon.moves.iter().position(|m| m.0 == "PURSUIT"))
                .expect("chosen Pursuit physical slot");
            let action = action.clone();
            self.consume_pursuit_action(action.side, action.slot);
            self.current_move = Some("PURSUIT".into());
            self.current_move_slot = Some((action.side, action.slot, physical));
            self.clear_native_attack_string();
            return Some((action, physical));
        }
        None
    }

    pub(in crate::double_battle) fn tick_action_switch(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) {
        let mut switch = self
            .replacement
            .ordinary
            .take()
            .expect("ActionSwitch parent");
        if !switch.caption_done {
            let (done, sounds) = page.printer.update(
                crate::game::text_speed_per_char(self.text_speed) as usize,
                input,
                &mut page.se_left,
            );
            self.pending_sfx.extend(sounds);
            if done {
                switch.caption_done = true;
            }
            self.replacement.ordinary = Some(switch);
            return;
        }
        if let Some((action, slot)) = self.next_switch_pursuit(&mut switch) {
            self.begin_pursuit_roles(&action);
            page.pursuit = Some(pursuit::Hit::new(action, slot, switch.flags, switch.banded));
            page.phase = DoubleStrikePhase::NativePursuit;
            self.replacement.ordinary = Some(switch);
        } else {
            self.native_action_actor(&switch.action);
            self.begin_action_replacement(&switch.action);
            self.replacement.return_script.as_mut().unwrap().stage = Stage::Replacing;
            self.replacement.ordinary = Some(switch);
            page.phase = DoubleStrikePhase::NativeReplacement;
        }
    }

    pub(in crate::double_battle) fn resume_pursuit_after_exp(&mut self) -> bool {
        if !self
            .replacement
            .ordinary
            .as_ref()
            .is_some_and(|s| s.waiting_exp)
        {
            return false;
        }
        self.replacement.ordinary.as_mut().unwrap().waiting_exp = false;
        self.start_action_switch_page("");
        true
    }

    fn begin_action_replacement(&mut self, action: &Action) {
        let reserve = if action.side == Side::Player {
            action.target
        } else {
            self.enemy_bench_slots
                .iter()
                .position(|&id| usize::from(id) == action.target)
                .expect("AI switch names an original party ID")
        };
        self.begin_native_replacement(
            Selection {
                side: action.side,
                slot: action.slot,
                reserve,
            },
            false,
        );
        let r = self.replacement.active.as_mut().unwrap();
        r.reason = Reason::Switch;
        r.phase = Phase::SwitchOutAbility;
    }

    fn finish_switch_immediate(&mut self, dex: &Pokedex, action: &Action) {
        self.forced_departure_ability(action.side, action.slot);
        let reserve = if action.side == Side::Player {
            action.target
        } else {
            self.choose_enemy_replacement(dex, action.slot)
                .expect("scheduled opponent switch")
        };
        let mon = if action.side == Side::Player {
            self.player_party[reserve].clone()
        } else {
            self.enemy_bench[reserve].clone()
        };
        let name = mon.display_name().to_owned();
        self.update_party_order_on_switch(Selection {
            side: action.side, slot: action.slot, reserve,
        });
        self.install_selected_replacement(
            Selection {
                side: action.side,
                slot: action.slot,
                reserve,
            },
            mon,
            false,
        );
        // SwitchInAnim releases this pending party ID before entry effects.
        // Otherwise the next spikes-faint chooser can return its now-dead
        // incoming row as a still-pending choice.
        if action.side == Side::Enemy {
            self.enemy_switch_pending[action.slot] = 6;
        }
        self.messages.push(if action.side == Side::Player {
            format!("Go! {name}!")
        } else {
            format!("{} sent\nout {name}!", self.trainer_name)
        });
        self.finish_forced_entry(action.side, action.slot, dex);
        if self.replacement.return_script.as_ref().unwrap().spikes_faints == 0 {
            self.immunity_scan_immediate();
            self.switch_mirror_moveend();
        }
        self.replacement.ordinary = None;
        self.replacement.return_script = None;
        self.end_native_switch();
    }
}
