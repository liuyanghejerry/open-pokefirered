//! Single-battle switch scripts suspend their caller while real controllers
//! recall, read the selected party row and send it out. Baton Pass retains
//! its move ticket; a fainted replacement never recalls or cures its corpse.
use super::{Battle, BattlePhase, Step};
use crate::{battle_sendout as sendout, field_tasks::FieldTasks, sfx::SfxBus};
use dotzuki_renderer::input::InputState;
use firered_data::{Mon, Pokedex, StatusCondition};

mod entry;
mod ghost;
mod escape;
mod continuation;
mod decision;
mod move_end;
mod immunity;
mod status;
mod contact;
mod items;
mod item_transfer;
mod host;
mod scene;
#[cfg(test)]
mod tests;
mod text;

pub(super) const PLAYER_FAINTED: u32 = 1 << 22;

#[derive(Default)]
pub(super) struct Runtime {
    active: Option<Box<Replacement>>,
    escape: escape::State,
    hp_on_switchout: [u16; 2],
    seen: Vec<(String, u32)>,
    standalone: Option<Box<Standalone>>,
    incoming_reason: Option<Reason>,
    pub(super) cancel_remaining: bool,
    pub(super) forced_cancelled: [bool; 2],
    pub(super) held: Option<super::move_end::Activation>,
    pub(super) status: Option<super::status_effect::Change>,
    pub(super) contact: Option<super::move_end::Contact>,
    spikes_return: Option<continuation::Return>,
    // Roar's main movie leaves the outgoing picture beyond the screen.
    // Keep that pose across substitute callbacks until new data is installed.
    pub(super) forced_offscreen: Option<usize>,
}
struct Standalone {
    tasks: FieldTasks,
    sfx: SfxBus,
}
struct Replacement {
    player: bool,
    slot: usize,
    party_index: u8,
    reason: Reason,
    phase: Phase,
    command: Option<(u8, Command)>,
    packet: Option<Mon>,
    entry: Option<entry::Entry>,
    immunity: immunity::Scan,
    status: status::Script,
    ghost: ghost::Script,
    escape: escape::Script,
    contact: contact::Script,
    items: items::Script,
    transfer: item_transfer::Script,
    tail: move_end::Script,
    decision: decision::Decision,
    icon_ack: Option<u8>,
    sound_wait: u8,
    script_pos: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reason {
    RecallText,
    Switch,
    BatonPass,
    ForcedSwitch,
    ForcedExit,
    Fainted,
    Entry,
    Immunity,
    StatusEffect,
    GhostTurn,
    Escape,
    EscapeFailed,
    EnemyEscape,
    SelectionRefusal(super::run::Refusal),
    StatusReturn,
    Contact,
    ContactReturn,
    HeldItems,
    AttackerItem,
    HeldItemReturn,
    ItemTransfer,
    Defrost,
    Visible,
    UseNext,
    ShiftOffer,
    ShiftSwitch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Resources,
    PrintRecall,
    WaitRecallText,
    SwitchOutAbility,
    UpdateOrder,
    Return,
    WaitReturn,
    DrawSummary,
    GetData,
    DataUpdate,
    PrintIncoming,
    WaitIncomingText,
    HideSummary,
    SwitchIn,
    WaitSwitchIn,
    DraggedText,
    WaitDraggedText,
    Entry,
    Immunity,
    Status,
    Ghost,
    Escape,
    Contact,
    HeldItem,
    ItemTransfer,
    MoveEnd,
    Decision,
    Done,
}
#[derive(Clone)]
enum Command {
    Text,
    GeneralAnimation(sendout::GeneralAnimation),
    Status,
    StatusIcon,
    HeldItem,
    HeldItems([Option<String>; 2]),
    Return,
    DrawSummary,
    HideSummary,
    GetData,
    SwitchIn,
    HealthBar(i16),
    Hp,
    FaintCry,
    Faint,
    Visible(bool),
}

impl Battle {
    pub(super) fn record_single_switch_hp(&mut self) {
        self.single_replacement.hp_on_switchout = [self.player.hp, self.enemy.hp];
    }

    pub(super) fn start_single_replacement(
        &mut self,
        player: bool,
        slot: usize,
        reason: Reason,
    ) -> bool {
        if !self.native_reshow_supported() {
            return false;
        }
        assert!(self.single_replacement.active.is_none());
        let party_index = if matches!(reason, Reason::ForcedExit | Reason::Entry | Reason::GhostTurn | Reason::Escape | Reason::EscapeFailed | Reason::EnemyEscape | Reason::SelectionRefusal(_) | Reason::Immunity | Reason::StatusEffect | Reason::StatusReturn | Reason::Contact | Reason::ContactReturn | Reason::HeldItems | Reason::AttackerItem | Reason::HeldItemReturn | Reason::ItemTransfer | Reason::Defrost | Reason::Visible | Reason::UseNext) {
            if player {
                self.origin[0] as u8
            } else {
                self.enemy_slot
            }
        } else if reason == Reason::RecallText {
            0
        } else if player {
            let mon = self.party.get(slot).expect("selected single reserve");
            assert!(slot != 0 && mon.hp != 0 && !mon.is_egg);
            self.origin.get(slot).copied().unwrap_or(slot) as u8
        } else {
            let mon = self
                .enemy_queue
                .get(slot)
                .expect("selected opponent reserve");
            assert!(mon.hp != 0 && !mon.is_egg);
            self.enemy_queue_slots[slot]
        };
        self.single_replacement.active = Some(Box::new(Replacement {
            player,
            slot,
            party_index,
            reason,
            phase: if self.native_sendout.is_some() && matches!(reason,Reason::GhostTurn|Reason::Escape|Reason::EscapeFailed|Reason::EnemyEscape|Reason::SelectionRefusal(_)) {
                if reason==Reason::GhostTurn {Phase::Ghost} else {Phase::Escape}
            } else {Phase::Resources},
            command: None,
            packet: None,
            entry: None,
            immunity: immunity::Scan::default(),
            status: status::Script::default(),
            ghost: ghost::Script::default(),
            escape: escape::Script::for_reason(reason, self.single_replacement.escape.flee_type[usize::from(!player)]),
            contact: contact::Script::default(),
            items: items::Script::default(),
            transfer: item_transfer::Script::default(),
            tail: move_end::Script::default(),
            decision: decision::Decision::default(),
            icon_ack: None,
            sound_wait: 0,
            script_pos: self.script_pos,
        }));
        true
    }

    pub(crate) fn single_replacement_active(&self) -> bool {
        self.single_replacement.active.is_some()
    }

    /// The same CB1/controllers/CB2 ordering is used by Game and standalone
    /// callers. No gameplay state is advanced by drawing or by debug reads.
    pub(crate) fn single_replacement_frame(
        &mut self,
        dex: &Pokedex,
        input: &InputState,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        let Some(mut r) = self.single_replacement.active.take() else {
            return false;
        };
        self.frame += 1;
        let ready = self
            .native_sendout
            .as_ref()
            .is_none_or(|n| n.owner.state.exec_mask == 0);
        if ready {
            if r.phase == Phase::Resources {
                // A resource handoff cannot reset a task that still owns a
                // sprite, cry, palette or party-summary callback.
                if tasks.pool.slots.iter().all(|t| !t.active) {
                    self.prepare_single_replacement_scene(dex, tasks, sfx, seen, caught);
                    r.phase = match r.reason {
                        Reason::RecallText | Reason::ShiftSwitch => Phase::PrintRecall,
                        Reason::Fainted => Phase::DrawSummary,
                        Reason::Entry => Phase::Entry,
                        Reason::Immunity => Phase::Immunity,
                        Reason::GhostTurn => Phase::Ghost,
                        Reason::Escape | Reason::EscapeFailed | Reason::EnemyEscape | Reason::SelectionRefusal(_) => Phase::Escape,
                        Reason::StatusEffect | Reason::StatusReturn => Phase::Status,
                        Reason::Contact | Reason::ContactReturn => Phase::Contact,
                        Reason::HeldItems | Reason::AttackerItem | Reason::HeldItemReturn => Phase::HeldItem,
                        Reason::ItemTransfer => Phase::ItemTransfer,
                        Reason::Defrost | Reason::Visible => Phase::MoveEnd,
                        Reason::UseNext | Reason::ShiftOffer => Phase::Decision,
                        _ => Phase::SwitchOutAbility,
                    };
                }
            } else {
                if r.phase == Phase::Entry {
                    self.tick_single_entry(&mut r, dex);
                } else if r.phase == Phase::Immunity {
                    self.tick_single_immunity(&mut r);
                } else if r.phase == Phase::Escape {
                    self.tick_single_escape(&mut r);
                } else if r.phase == Phase::Ghost {
                    self.tick_single_ghost(&mut r);
                } else if r.phase == Phase::Status {
                    self.tick_single_status(&mut r, sfx);
                } else if r.phase == Phase::Contact {
                    self.tick_single_contact(&mut r, sfx);
                } else if r.phase == Phase::HeldItem {
                    self.tick_single_held_item(&mut r);
                } else if r.phase == Phase::ItemTransfer {
                    self.tick_single_item_command(&mut r);
                } else if r.phase == Phase::MoveEnd {
                    self.tick_single_replacement_move_end(&mut r);
                } else if r.phase == Phase::Decision {
                    self.tick_single_faint_decision(&mut r, input);
                } else {
                    self.tick_single_replacement(&mut r);
                }
            }
        }
        if self.native_sendout.is_some() {
            self.single_replacement_controllers(&mut r, dex, tasks, sfx, seen, caught);
            self.native_menu_battle_cb2(input, tasks, sfx, &dex.growth(), seen, caught, None);
            let native = self.native_sendout.as_mut().unwrap();
            self.low_hp_song = native.owner.state.low_hp_song[0];
            self.single_replacement.seen.extend(
                native
                    .owner
                    .state
                    .pending_seen
                    .drain(..)
                    .map(|(_, species, pid)| (species, pid)),
            );
        }
        if r.phase == Phase::Done {
            if matches!(r.reason, Reason::SelectionRefusal(_)) { self.finish_oak_run_warning(); }
            if matches!(r.reason, Reason::Escape | Reason::EnemyEscape) {
                // end2 sets TRY_FINISH. The following CB1 starts the shared
                // fast palette/music fade, retaining the native last window.
                self.outcome = Some(if r.reason == Reason::EnemyEscape {super::BattleOutcome::Fled} else {super::BattleOutcome::Ran});
                self.typing = false;
                return true;
            }
            assert_eq!(
                self.script_pos, r.script_pos,
                "switch child retains its caller"
            );
            let mut steps = Vec::new();
            if r.reason == Reason::EscapeFailed {
                self.single_script_end(true, &mut steps);
            }
            steps.append(&mut r.transfer.followups);
            if matches!(
                r.reason,
                Reason::Switch | Reason::BatonPass | Reason::ForcedSwitch | Reason::Fainted | Reason::ShiftSwitch
            ) {
                self.single_replacement.incoming_reason = Some(r.reason);
            }
            if r.reason == Reason::Entry {
                self.finish_single_entry(&r, dex, &mut steps);
            }
            if matches!(r.reason, Reason::UseNext | Reason::ShiftOffer) {
                self.finish_single_faint_decision(&r, &mut steps);
            }
            if matches!(r.reason, Reason::HeldItems | Reason::AttackerItem) && self.single_replacement.held.is_some() {
                steps.extend([Step::SingleHeldItemAnimation, Step::SingleHeldItemReturn]);
                if r.reason == Reason::HeldItems { steps.push(Step::SingleMoveEndItems); }
            }
            if matches!(r.reason, Reason::Switch | Reason::BatonPass | Reason::ForcedSwitch | Reason::ShiftSwitch) {
                steps.push(Step::SingleReplacementEntry { player: r.player });
            }
            if r.reason == Reason::ShiftSwitch {
                steps.push(Step::ResetSingleSentMons { include_absent: true });
            }
            if r.reason == Reason::Switch {
                steps.push(Step::SingleSwitchTail);
            } else if r.reason == Reason::Fainted {
                self.single_pending_faints[usize::from(!r.player)] = false;
                self.reset_single_player_fainted();
            }
            // Mandatory replacements already have their entry continuation
            // in HandleFaintedMonActions. Baton Pass already has MoveEnd.
            self.script.splice(self.script_pos..=self.script_pos, steps);
            if self.script_pos == self.script.len() {
                self.prompt();
                self.phase = BattlePhase::Menu;
            } else {
                self.phase = BattlePhase::Resolving { t: 0 };
                self.apply_step_text();
            }
        } else {
            self.single_replacement.active = Some(r);
        }
        true
    }

    fn tick_single_replacement(&mut self, r: &mut Replacement) {
        let b = u8::from(!r.player);
        r.phase = match r.phase {
            Phase::PrintRecall => {
                self.put_native_message(2, self.single_recall_caption(r.player), &[]);
                self.emit_single_replacement(r, Command::Text);
                Phase::WaitRecallText
            }
            Phase::WaitRecallText => if r.reason == Reason::ShiftSwitch {
                Phase::SwitchOutAbility
            } else {
                Phase::Done
            },
            Phase::SwitchOutAbility => {
                let mon = if r.player {
                    &mut self.player
                } else {
                    &mut self.enemy
                };
                if mon.ability.as_deref() == Some("NATURAL_CURE") {
                    mon.status = None;
                    if r.player {
                        self.player_status = StatusCondition::None;
                    } else {
                        self.enemy_status = StatusCondition::None;
                    }
                    self.emit_single_replacement(r, Command::Status);
                }
                if r.reason == Reason::BatonPass {
                    Phase::UpdateOrder
                } else {
                    Phase::Return
                }
            }
            // The active-first compatibility Vec moves at DataUpdate, not
            // before recall. The selected physical slot is already fixed.
            Phase::UpdateOrder => {
                self.native_sendout
                    .as_mut()
                    .unwrap()
                    .owner
                    .state
                    .buffer_party_indexes[usize::from(b)] = r.party_index;
                Phase::Return
            }
            Phase::Return => {
                self.emit_single_replacement(r, Command::Return);
                Phase::WaitReturn
            }
            Phase::WaitReturn => {
                if r.reason == Reason::ForcedExit {
                    Phase::Done
                } else if matches!(r.reason, Reason::Switch | Reason::ShiftSwitch) {
                    Phase::DrawSummary
                } else {
                    Phase::GetData
                }
            }
            Phase::DrawSummary => {
                self.emit_single_replacement(r, Command::DrawSummary);
                Phase::GetData
            }
            Phase::GetData => {
                self.native_sendout
                    .as_mut()
                    .unwrap()
                    .owner
                    .state
                    .party_indexes[usize::from(b)] = r.party_index;
                self.emit_single_replacement(r, Command::GetData);
                Phase::DataUpdate
            }
            Phase::DataUpdate => {
                let packet = r.packet.take().expect("completed GetMonData response");
                if r.player {
                    self.install_player_switch_packet(
                        r.slot,
                        packet,
                        r.reason == Reason::BatonPass,
                    );
                    self.hp_show[0] = None;
                    self.hp_hold_recoil[0] = false;
                    self.strike_hp_target[0] = None;
                } else {
                    self.install_enemy_switch_packet(r.slot, packet, r.reason != Reason::Fainted);
                    self.switch_in_clear(false, r.reason == Reason::BatonPass);
                    self.enemy_display = None;
                    self.hp_show[1] = None;
                    self.hp_hold_recoil[1] = false;
                    self.strike_hp_target[1] = None;
                }
                self.single_replacement_entry = false;
                if r.reason == Reason::ForcedSwitch {
                    self.single_replacement.forced_offscreen = None;
                    Phase::SwitchIn
                } else { Phase::PrintIncoming }
            }
            Phase::PrintIncoming => {
                self.put_native_message(3, self.single_incoming_caption(r.player), &[]);
                self.emit_single_replacement(r, Command::Text);
                Phase::WaitIncomingText
            }
            Phase::WaitIncomingText => {
                if r.reason == Reason::BatonPass {
                    Phase::SwitchIn
                } else {
                    Phase::HideSummary
                }
            }
            Phase::HideSummary => {
                self.emit_single_replacement(r, Command::HideSummary);
                Phase::SwitchIn
            }
            Phase::SwitchIn => {
                let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
                if firered_data::battle_seen::switch_in_sets_seen(state.flags.0, b, state.exec_mask)
                {
                    self.single_replacement
                        .seen
                        .push((self.enemy.species.clone(), self.enemy.personality));
                }
                self.single_absent[usize::from(b)] = false;
                state.absent[usize::from(b)] = false;
                self.emit_single_replacement(r, Command::SwitchIn);
                Phase::WaitSwitchIn
            }
            Phase::WaitSwitchIn => {
                let native = self.native_sendout.as_ref().unwrap();
                if native.task_tail_pending || native.owner.palettes.active() {
                    return;
                }
                if r.reason == Reason::ForcedSwitch { Phase::DraggedText } else { Phase::Done }
            }
            Phase::DraggedText => {
                self.put_native_message(340, self.single_dragged_caption(r.player), &[0xfb]);
                let actor = self.single_action_owner.native_attacker() as u8;
                self.emit_single_replacement_at(r, actor, Command::Text);
                Phase::WaitDraggedText
            }
            Phase::WaitDraggedText => Phase::Done,
            Phase::Resources | Phase::Entry | Phase::Immunity | Phase::Ghost | Phase::Escape | Phase::Status | Phase::Contact | Phase::HeldItem | Phase::ItemTransfer | Phase::MoveEnd | Phase::Decision | Phase::Done => unreachable!(),
        };
    }

    fn emit_single_replacement(&mut self, r: &mut Replacement, command: Command) {
        self.emit_single_replacement_at(r, u8::from(!r.player), command);
    }
    fn emit_single_replacement_at(&mut self, r: &mut Replacement, b: u8, command: Command) {
        assert!(r.command.is_none());
        let b = usize::from(b);
        let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
        assert_eq!(state.exec_mask, 0);
        state.exec_mask |= 1 << b;
        state.completed_mask &= !(1 << b);
        state.controllers[b] = sendout::Controller::Dummy;
        r.command = Some((b as u8, command));
    }

    pub(super) fn single_replacement_standalone(
        &mut self,
        dex: &Pokedex,
        input: &InputState,
    ) -> bool {
        if !self.single_replacement_active() {
            return false;
        }
        let mut host = self
            .single_replacement
            .standalone
            .take()
            .unwrap_or_else(|| {
                Box::new(Standalone {
                    tasks: FieldTasks::default(),
                    sfx: SfxBus::new(),
                })
            });
        host.sfx.begin_frame();
        self.native_sendout_vblank();
        self.dex_registration_vblank();
        self.single_replacement_frame(dex, input, &mut host.tasks, &mut host.sfx, &[], &[]);
        self.single_replacement.standalone = Some(host);
        true
    }

    pub(crate) fn take_single_replacement_seen(&mut self) -> Vec<(String, u32)> {
        std::mem::take(&mut self.single_replacement.seen)
    }

    pub(crate) fn single_replacement_debug(&self) -> Option<serde_json::Value> {
        let r = self.single_replacement.active.as_ref()?;
        Some(
            serde_json::json!({"phase":format!("{:?}",r.phase),"reason":format!("{:?}",r.reason),
            "player":r.player,"slot":r.slot,"party_index":r.party_index,
            "packet":r.packet.as_ref().map(|m|&m.species),"script_pos":r.script_pos,
            "entry":r.entry.as_ref().map(|e|e.debug()),
            "tail":if matches!(r.reason, Reason::Defrost | Reason::Visible) {Some(r.tail.debug())} else {None},
            "decision":if matches!(r.reason, Reason::UseNext | Reason::ShiftOffer) {Some(r.decision.debug())} else {None},
            "spikes_return":self.single_replacement.spikes_return.map(|r|format!("{r:?}")),
            "items":if matches!(r.reason, Reason::HeldItems | Reason::HeldItemReturn) {Some(r.items.debug())} else {None},
            "transfer":if r.reason == Reason::ItemTransfer {Some(r.transfer.debug())} else {None},
            "status":if matches!(r.reason, Reason::StatusEffect | Reason::StatusReturn) {Some(r.status.debug())} else {None},
            "ghost":if r.reason==Reason::GhostTurn {Some(r.ghost.debug())} else {None},
            "escape":if matches!(r.reason,Reason::Escape|Reason::EscapeFailed|Reason::EnemyEscape|Reason::SelectionRefusal(_)) {Some(r.escape.debug())} else {None},
            "contact":if matches!(r.reason, Reason::Contact | Reason::ContactReturn) {Some(r.contact.debug())} else {None},
            "held":self.single_replacement.held.as_ref().map(|e|serde_json::json!({"id":e.id,"item":e.item,"old_icon":e.old_icon.map(|s|format!("{s:?}")),"pause":e.pause})),
            "immunity":if r.reason==Reason::Immunity {Some(r.immunity.debug())} else {None}}),
        )
    }
}
