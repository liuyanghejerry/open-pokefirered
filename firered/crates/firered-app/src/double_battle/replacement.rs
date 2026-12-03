//! Forced switching and HandleFaintedMon's party/controller handoff.
//! Game supplies the real task/audio owners; standalone rule callers retain
//! their explicit synchronous path. Entry hazards retain this resource owner.
use super::{
    battler_at, battler_index, forced_switch::Selection, DoubleBattle, LiveDoubleStrike, Side,
};
use crate::{battle_sendout as sendout, game::BattleLearnPage};
use dotzuki_renderer::input::InputState;
use firered_data::{Mon, Pokedex};

pub(in crate::double_battle) mod baton_pass;
pub(in crate::double_battle) mod move_animation;
mod entry;
mod host;
mod scene;
mod party;
mod reshow;
mod ordinary;
mod finish;
pub(in crate::double_battle) mod pursuit;

#[derive(Default)]
pub(super) struct Runtime {
    pub(super) connected: bool,
    active: Option<Replacement>,
    menu_scene: Option<Scene>,
    /// BattleMainCB2 retains the physical resources between commands/menus.
    /// Legacy action rendering remains separate until its controllers migrate.
    idle_scene: Option<Scene>,
    menu: Option<Box<party::Menu>>,
    seen: Vec<(String, u32)>,
    dirty_health: u8,
    dirty_pictures: u8,
    dirty_substitutes: u8,
    ordinary: Option<ordinary::Switch>,
    return_script: Option<finish::Script>,
}
struct Scene {
    owner: sendout::Opening,
    seed: Option<[sendout::BattlerHandoff; 4]>,
    task_pending: bool,
}
struct Replacement {
    scene: Scene,
    selected: Selection,
    party_index: u8,
    phase: Phase,
    command: Option<Command>,
    packet: Option<Mon>,
    entry: Option<entry::Entry>,
    reason: Reason,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    Forced,
    BatonPass,
    Fainted,
    Switch,
}
#[derive(Clone, Copy, Debug)]
enum Phase {
    SwitchOutAbility,
    UpdateOrderBeforeRecall,
    Return,
    WaitReturn,
    DrawSummary,
    SelectIncoming,
    GetData,
    DataUpdate,
    SwitchIn,
    WaitSwitchIn,
    PrintIncoming,
    IncomingText,
    HideSummary,
    EntryEffects,
    AwaitReplacement,
    AwaitScript,
}
#[derive(Clone, Copy, Debug)]
enum Command {
    Status,
    Return,
    Recall,
    DrawSummary,
    HideSummary,
    GetData,
    SwitchIn,
    HealthBar(i16),
    Hp,
    FaintCry,
    Faint,
    Visible(u8, bool),
}

impl DoubleBattle {
    pub(super) fn refresh_native_hp_mode(&mut self, slot: usize) {
        if let Some(scene) = self.replacement.scene_mut() {
            let id = battler_index(Side::Player, slot);
            scene.owner.state.hp_numbers_no_bars[id] = self.hp_numbers_no_bars[slot];
            self.replacement.dirty_health |= 1 << id;
        }
    }

    pub(super) fn refresh_native_substitute(&mut self, id: usize) {
        if self.replacement.scene().is_some() { self.replacement.dirty_substitutes |= 1 << id; }
    }
    pub(super) fn refresh_replacement_picture(&mut self, id: usize) {
        if self.replacement.scene().is_some() {
            self.replacement.dirty_pictures |= 1 << id;
        }
    }

    pub(super) fn refresh_replacement_healthbox(&mut self, id: usize) {
        if self.replacement.scene().is_some() {
            self.replacement.dirty_health |= 1 << id;
        }
    }
    pub(super) fn replacement_exp_health(&mut self, party_index: usize) {
        if self.replacement.scene().is_some() {
            if let Some(slot) = self.slot_party_index.iter().position(|&i| i == party_index) {
                self.replacement.dirty_health |= 1 << battler_index(Side::Player, slot);
            }
        }
    }

    /// FaintedMonSendOutNew starts after EXP and the ordinary party/AI
    /// selection. A Spikes KO resumes the same resources; a move/residual KO
    /// hands off the field here. Neither path recalls or cures the dead mon.
    pub(super) fn start_fainted_replacement(&mut self, selected: Selection) -> bool {
        if !self.replacement.connected {
            return false;
        }
        self.update_party_order_on_switch(selected);
        self.begin_fainted_replacement_return();
        if self.replacement.active.is_none() {
            self.begin_native_replacement(selected, false);
        } else {
            assert!(matches!(
                self.replacement.active.as_ref().unwrap().phase,
                Phase::AwaitReplacement
            ));
        }
        let r = self.replacement.active.as_mut().unwrap();
        assert_eq!(r.scene.owner.state.exec_mask, 0);
        r.party_index = match selected.side {
            Side::Player => selected.reserve as u8,
            Side::Enemy => self.enemy_bench_slots[selected.reserve],
        };
        r.selected = selected;
        r.entry = None;
        r.reason = Reason::Fainted;
        r.phase = Phase::DrawSummary;
        let position = self.messages.len();
        self.messages.push(String::new());
        let printer = BattleLearnPage::new_script_wait(
            "",
            0,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = super::DoubleStrikePhase::NativeReplacement;
        self.live_strike = Some(page);
        true
    }


    pub(super) fn release_fainted_replacement(&mut self) {
        // Entry weather can dispatch an item child before returning. Neither
        // child owns this release; finish takes the parent before calling us.
        if self.has_replacement_return() {return;}
        if let Some(r) = self
            .replacement
            .active
            .as_ref()
            .filter(|r| matches!(r.phase, Phase::AwaitReplacement | Phase::AwaitScript))
        {
            assert_eq!(r.scene.owner.state.exec_mask, 0);
            assert!(!r.scene.task_pending);
            self.replacement.idle_scene = self.replacement.active.take().map(|r| r.scene);
        }
    }

    pub(super) fn begin_native_replacement(&mut self, selected: Selection, hide_outgoing: bool) {
        assert!(self.replacement.connected && self.replacement.active.is_none());
        let scene = self.replacement.menu_scene.take().or_else(|| self.replacement.idle_scene.take()).unwrap_or_else(|| {
            self.create_replacement_scene(hide_outgoing.then_some(battler_index(selected.side, selected.slot)))
        });
        let party_index = match selected.side {
            Side::Player => selected.reserve as u8,
            Side::Enemy => self.enemy_bench_slots[selected.reserve],
        };
        self.replacement.active = Some(Replacement {
            scene,
            selected,
            party_index,
            phase: Phase::SwitchOutAbility,
            command: None,
            packet: None,
            entry: None,
            reason: Reason::Forced,
        });
        // The existing action movie may have installed a substitute or moved
        // the target offscreen before handing back to native controllers.
        let id = battler_index(selected.side, selected.slot);
        let substitute = self.battler(selected.side, selected.slot).sub_hp > 0;
        let scene = &mut self.replacement.active.as_mut().unwrap().scene;
        if substitute != scene.owner.state.behind_substitute[id] {
            self.replacement.dirty_substitutes |= 1 << id;
        }
        if hide_outgoing {
            let sprite = scene.owner.state.mon_sprites[id];
            if sprite < 64 { scene.owner.sprites.slot_mut(sprite).invisible = true; }
            scene.owner.state.battler_invisible[id] = true;
        }
    }

    fn emit_replacement(&mut self, command: Command) {
        let r = self.replacement.active.as_mut().unwrap();
        assert!(r.command.is_none() && r.scene.owner.state.exec_mask == 0);
        let id = match command {
            Command::Visible(id, _) => id,
            _ => battler_index(r.selected.side, r.selected.slot) as u8,
        };
        r.scene.owner.state.exec_mask |= 1 << id;
        r.scene.owner.state.completed_mask &= !(1 << id);
        r.scene.owner.state.controllers[usize::from(id)] = sendout::Controller::Dummy;
        r.command = Some(command);
    }

    pub(super) fn tick_native_replacement(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        input: &InputState,
    ) -> bool {
        let r = self.replacement.active.as_ref().expect("live replacement");
        if r.scene.owner.state.exec_mask != 0 || r.scene.seed.is_some() {
            return false;
        }
        let selected = r.selected;
        let reason = r.reason;
        let Selection { side, slot, .. } = selected;
        let next = match r.phase {
            Phase::SwitchOutAbility => {
                if self.forced_departure_ability(side, slot) {
                    self.emit_replacement(Command::Status);
                }
                if reason == Reason::BatonPass { Phase::UpdateOrderBeforeRecall } else { Phase::Return }
            }
            Phase::UpdateOrderBeforeRecall => {
                // Baton Pass's switchhandleorder 2 waits for switchoutabilities
                // and precedes returntoball. It is not a data-install effect.
                self.update_party_order_on_switch(selected);
                Phase::Return
            }
            Phase::Return => {
                if reason != Reason::Switch || !self.battler(side, slot).fainted {
                    self.emit_replacement(if reason == Reason::Switch {
                    Command::Recall
                } else {
                    Command::Return
                });
                }
                Phase::WaitReturn
            }
            Phase::WaitReturn => {
                if reason == Reason::Switch {
                    Phase::DrawSummary
                } else {
                    Phase::GetData
                }
            }
            Phase::DrawSummary => {
                self.emit_replacement(Command::DrawSummary);
                if reason == Reason::Switch { Phase::SelectIncoming } else { Phase::GetData }
            }
            Phase::SelectIncoming => {
                // The opponent controller consumes its original party-ID cache
                // only after recall and DrawPartyStatusSummary's controller
                // wait. Its partner's reservation stays intact.
                if side == Side::Enemy {
                    let reserve = self
                        .choose_enemy_replacement(dex, slot)
                        .expect("scheduled switch reserve");
                    let r = self.replacement.active.as_mut().unwrap();
                    r.selected.reserve = reserve;
                    r.party_index = self.enemy_bench_slots[reserve];
                }
                self.update_party_order_on_switch(self.replacement.active.as_ref().unwrap().selected);
                Phase::GetData
            }
            Phase::GetData => {
                let r = self.replacement.active.as_mut().unwrap();
                r.scene.owner.state.party_indexes[battler_index(side, slot)] = r.party_index;
                self.emit_replacement(Command::GetData);
                Phase::DataUpdate
            }
            Phase::DataUpdate => {
                let mon = self
                    .replacement
                    .active
                    .as_mut()
                    .unwrap()
                    .packet
                    .take()
                    .expect("GetMonData response");
                self.install_selected_replacement(selected, mon, reason == Reason::BatonPass);
                if reason == Reason::Fainted {
                    self.battler_mut(side, slot).truant_late_entry = true;
                }
                if reason == Reason::Forced {
                    Phase::SwitchIn
                } else {
                    Phase::PrintIncoming
                }
            }
            Phase::SwitchIn => {
                if side == Side::Enemy {
                    let mon = &self.enemy[slot].mon;
                    self.replacement
                        .seen
                        .push((mon.species.clone(), mon.personality));
                }
                self.emit_replacement(Command::SwitchIn);
                Phase::WaitSwitchIn
            }
            Phase::WaitSwitchIn => {
                if reason != Reason::Forced {
                    Phase::EntryEffects
                } else {
                    Phase::PrintIncoming
                }
            }
            Phase::PrintIncoming => {
                let text = if reason != Reason::Forced {
                    let name = self.battler(side, slot).mon.display_name();
                    if side == Side::Player {
                        format!("Go! {name}!")
                    } else {
                        format!("{} sent\nout {name}!", self.trainer_name)
                    }
                } else {
                    format!(
                        "{} was\ndragged out!",
                        self.prefixed_battler_name(side, slot)
                    )
                };
                self.messages[page.position] = text.clone();
                page.printer = BattleLearnPage::new_script_wait(
                    &text.replace('\n', "\\n"),
                    0,
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                );
                Phase::IncomingText
            }
            Phase::IncomingText => {
                let (done, sounds) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sounds);
                if !done {
                    return false;
                }
                match reason {
                    Reason::Switch | Reason::Fainted => Phase::HideSummary,
                    Reason::BatonPass => Phase::SwitchIn,
                    Reason::Forced => Phase::EntryEffects,
                }
            }
            Phase::HideSummary => {
                self.emit_replacement(Command::HideSummary);
                Phase::SwitchIn
            }
            Phase::EntryEffects => {
                // The message normally outlives these tasks. Keep the actual
                // resource owner until its callbacks release their slots.
                if r.scene.task_pending || r.scene.owner.palettes.active() {
                    return false;
                }
                match self.tick_replacement_entry(page, dex, input) {
                    entry::Result::Waiting => return false,
                    entry::Result::Survived => {
                        self.switch_replacement_return(reason, side, slot, false);
                        self.entry_abilities(side, slot);
                        self.replacement.active.as_mut().unwrap().phase = Phase::AwaitScript;
                        return true;
                    }
                    entry::Result::Fainted => {
                        self.switch_replacement_return(reason, side, slot, true);
                        self.register_replacement_faint(side, slot, dex);
                        self.replacement.active.as_mut().unwrap().phase = Phase::AwaitReplacement;
                        return true;
                    }
                }
            }
            Phase::AwaitReplacement | Phase::AwaitScript => return false,
        };
        self.replacement.active.as_mut().unwrap().phase = next;
        false
    }

    pub(crate) fn native_replacement_debug(&self) -> Option<serde_json::Value> {
        self.replacement.active.as_ref().map(|r|serde_json::json!({
            "phase":format!("{:?}",r.phase),"target":battler_index(r.selected.side,r.selected.slot),
            "party_order":self.party_order[super::side_index(r.selected.side)].slots(),
            "party_index":r.party_index,"exec":r.scene.owner.state.exec_mask,"completed":r.scene.owner.state.completed_mask,"packet":r.packet.as_ref().map(|m|&m.species),
            "controllers":r.scene.owner.state.controllers.iter().map(|c|format!("{:?}",c)).collect::<Vec<_>>(),
            "behind_substitute":r.scene.owner.state.behind_substitute,"forms":r.scene.owner.state.forms,
            "ball_active":r.scene.owner.state.health.iter().map(|h|h.ball_active).collect::<Vec<_>>(),
            "numeric_hp":r.scene.owner.state.hp_numbers_no_bars,
            "mon_hidden":(0..4).map(|b|r.scene.owner.live_battler_sprite(b).is_none_or(|id|r.scene.owner.sprites.slot(id).invisible)).collect::<Vec<_>>(),
            "task_pending":r.scene.task_pending,"published_oam":r.scene.owner.sprites.published_oam.len(),
            "mon_obj_count":r.scene.owner.sprites.slots.iter().filter(|s|s.in_use&&s.image_bank.is_some()).count(),
            "entry":r.entry.as_ref().map(|e|format!("{:?}",e.phase)),
            "hp_bar":r.scene.owner.state.hp_bars.iter().map(|bar|bar.as_ref().map(|b|serde_json::json!({"current":b.current,"shown":b.shown,"pixels":b.pixels(),"target":b.target}))).collect::<Vec<_>>(),
            "fainted_replacement":r.reason==Reason::Fainted,"reason":format!("{:?}",r.reason),
            "recall":r.scene.owner.state.recall.as_ref().map(|s|s.projection()),
            "special_active":r.scene.owner.state.health.iter().map(|h|h.special_active).collect::<Vec<_>>(),
            "party_summary":r.scene.owner.party_summary_debug(),
        }))
    }
}
