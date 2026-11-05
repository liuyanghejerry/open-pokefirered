//! The delayed Intimidate/Trace scan in HandleFaintedMonActions, case 6.
//! Switch-in flags belong to the battler. A script must return before the
//! next native-ID scan; Trace with no eligible opponent remains pending.
use super::{battler_at, battler_index, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side};
use crate::{game::BattleLearnPage, move_anim::MoveAnim};
use dotzuki_renderer::input::InputState;

#[derive(Clone, Default)]
pub(super) struct EntryFlags {
    pub(super) intimidate_pending: bool,
    pub(super) trace_pending: bool,
    // SpecialStatus admission bits, distinct from the persistent STATUS3 bits.
    intimidate_seen: bool,
    trace_seen: bool,
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Pause(u8),
    Target,
    GuardPause(u8),
    Animation,
    Controller,
    Caption,
    Text,
    End,
}

pub(super) struct EntryEffect {
    holder: usize,
    trace: bool,
    target: usize,
    caption: String,
    phase: Phase,
}

impl EntryEffect {
    fn new(holder: usize, trace: bool, caption: String) -> Self {
        Self {
            holder,
            trace,
            target: 0,
            caption,
            phase: Phase::Pause(32),
        }
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"holder":self.holder,"ability":if self.trace {"TRACE"} else {"INTIMIDATE"},
            "target_slot":self.target,"phase":format!("{:?}",self.phase)})
    }
}

impl DoubleBattle {
    pub(crate) fn entry_effect_projection(&self) -> serde_json::Value {
        serde_json::json!({
            "pending":(0..4).map(|id| {let(side,slot)=battler_at(id);let flags=&self.battler(side,slot).entry_flags;
                [flags.intimidate_pending,flags.trace_pending]}).collect::<Vec<_>>(),
            "active":self.live_strike.as_ref().and_then(|p|p.entry_effect.as_ref()).map(EntryEffect::projection),
        })
    }

    pub(super) fn arm_entry_abilities(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        match b.mon.ability.as_deref() {
            Some("INTIMIDATE") if !b.entry_flags.intimidate_seen => {
                b.entry_flags.intimidate_seen = true;
                b.entry_flags.intimidate_pending = true;
            }
            Some("TRACE") if !b.entry_flags.trace_seen => {
                b.entry_flags.trace_seen = true;
                b.entry_flags.trace_pending = true;
            }
            _ => {}
        }
    }

    pub(super) fn clear_entry_action_flags(&mut self) {
        for b in self.player.iter_mut().chain(self.enemy.iter_mut()) {
            b.entry_flags.intimidate_seen = false;
            b.entry_flags.trace_seen = false;
        }
    }

    fn next_entry_effect(&mut self) -> Option<EntryEffect> {
        // The original OR chain restarts at Intimidate after each script,
        // rather than mixing both abilities in one speed-sorted scan.
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            let b = self.battler_mut(side, slot);
            if b.mon.ability.as_deref() == Some("INTIMIDATE") && b.entry_flags.intimidate_pending {
                b.entry_flags.intimidate_pending = false;
                return Some(EntryEffect::new(id, false, String::new()));
            }
        }
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            if self.battler(side, slot).entry_flags.trace_pending {
                if let Some(text) = self.try_entry_trace(side, slot) {
                    self.battler_mut(side, slot).entry_flags.trace_pending = false;
                    return Some(EntryEffect::new(id, true, text));
                }
            }
        }
        None
    }

    /// Called only after the faint/EXP/replacement barriers. The synchronous
    /// rule client drains the same scan, while Game waits for each live page.
    pub(super) fn poll_deferred_entry_effects(&mut self) -> bool {
        while let Some(effect) = self.next_entry_effect() {
            if self.live_action_callbacks {
                // No further mandatory replacement remains at this boundary.
                self.release_fainted_replacement();
                let position = self.messages.len();
                self.messages.push(String::new());
                let printer = BattleLearnPage::new_script_wait(
                    "",
                    0,
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                );
                let mut page = LiveDoubleStrike::new_page(position, printer, None);
                page.phase = DoubleStrikePhase::EntryAbility;
                page.entry_effect = Some(effect);
                self.live_strike = Some(page);
                return false;
            }
            if effect.trace {
                self.messages.push(effect.caption);
            } else {
                let (side, slot) = battler_at(effect.holder);
                self.entry_intimidate(side, slot);
            }
        }
        if !self.poll_after_entry_item() {return false;}
        self.poll_forecast()
    }

    pub(super) fn tick_entry_effect(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        let mut effect = page.entry_effect.take().expect("entry script owner");
        let (side, slot) = battler_at(effect.holder);
        match effect.phase {
            Phase::Pause(left) => {
                effect.phase = if left > 1 {
                    Phase::Pause(left - 1)
                } else if effect.trace {
                    Phase::Caption
                } else {
                    Phase::Target
                };
            }
            Phase::Target => {
                if effect.target == 2 {
                    effect.phase = Phase::End;
                } else if let Some((text, lowered)) =
                    self.apply_entry_intimidate_target(side, slot, effect.target)
                {
                    effect.caption = text;
                    if lowered {
                        let target = battler_index(side.other(), effect.target);
                        let player = side.other() == Side::Player;
                        let mut anim = MoveAnim::from_label(
                            firered_data::move_anims::MoveAnimsDb::shared(),
                            "General_StatsChange",
                            player,
                            player,
                            self.turn,
                        )
                        .expect("stat animation");
                        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                        anim.bind_double_participants(
                            target,
                            target,
                            std::array::from_fn(|id| {
                                let (side, slot) = battler_at(id);
                                self.battler(side, slot).mon.species.clone()
                            }),
                        );
                        anim.bind_battler_visibility(std::array::from_fn(|id| {
                            let (side, slot) = battler_at(id);
                            let b = self.battler(side, slot);
                            b.alive() && !self.native_absent[id] && b.semi_move().is_none()
                        }));
                        anim.bind_substitute_pictures(std::array::from_fn(|id| {
                            let (side, slot) = battler_at(id);
                            self.battler(side, slot).sub_hp > 0
                        }));
                        // Cmd_playanimation always emits STATS_CHANGE, even
                        // when the player's battle-animation option is OFF.
                        anim.bind_battle_animation_arg(22); // ATK -1
                        page.anim = Some(anim);
                        effect.phase = Phase::Animation;
                    } else {
                        effect.phase = Phase::GuardPause(32);
                    }
                } else {
                    effect.target += 1;
                }
            }
            Phase::GuardPause(left) => {
                effect.phase = if left > 1 {
                    Phase::GuardPause(left - 1)
                } else {
                    Phase::Caption
                };
            }
            Phase::Animation => {
                let anim = page.anim.as_mut().unwrap();
                anim.tick_shared(&mut self.rng);
                for sound in anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        sound.song as u16,
                        sound.pan.clamp(-64, 63) as i8,
                        crate::sfx::SfxSource::MoveAnim,
                    ));
                }
                if anim.is_done() {
                    effect.phase = Phase::Controller;
                }
            }
            Phase::Controller => {
                page.anim = None;
                effect.phase = Phase::Caption;
            }
            Phase::Caption => {
                self.messages[page.position] = effect.caption.clone();
                page.printer = BattleLearnPage::new_script_wait(
                    &effect.caption.replace('\n', "\\n"),
                    64,
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                );
                effect.phase = Phase::Text;
            }
            Phase::Text => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done || page.printer.script_wait_finished() {
                    effect.target += 1;
                    effect.phase = if effect.trace {
                        Phase::End
                    } else {
                        Phase::Target
                    };
                }
            }
            Phase::End => return true,
        }
        page.entry_effect = Some(effect);
        false
    }

    pub(super) fn live_entry_animation(&self) -> Option<(usize, &MoveAnim<'static>)> {
        let page = self.live_strike.as_ref().filter(|p| p.position == 0)?;
        let effect = page.entry_effect.as_ref()?;
        if !matches!(effect.phase, Phase::Animation | Phase::Controller) {
            return None;
        }
        let (side, _) = battler_at(effect.holder);
        Some((
            battler_index(side.other(), effect.target),
            page.anim.as_ref()?,
        ))
    }
}

#[cfg(test)]
mod tests;
