//! A multi-hit move retains one selected action while each hit returns from
//! its HP controllers and MoveEnd children before the next hit is calculated.

use super::{
    abilities, dispatch_effect, move_effect, native_action, status_effect,
    target_faint_before_contact, Battle, HitSeries, MoveEffect, Pokedex, SinglePreparedDamage,
    StatusCondition, Step, TypeChart,
};
mod beat_up;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Hit,
    Blank,
    MoveEnd,
    Tail,
    Next,
    NoMoreHits,
    Result,
    Effectiveness,
    Count,
    Effect,
    Faint,
    Finish,
    Beat(beat_up::Command),
}

pub(super) struct Sequence {
    context: native_action::ActionContext,
    series: HitSeries,
    phase: Phase,
    triple: bool,
    landed: u16,
    effectiveness: u16,
    no_effect: bool,
    endured: bool,
    focus_banded: bool,
    beat: Option<beat_up::PartyAttack>,
    result: Option<(u16, String)>,
    // The script itself owns pause/waitmessage. AB may speed the printer,
    // but cannot shorten a waitmessage once the controller has returned.
    wait: Option<(u16, bool)>,
}

impl Battle {
    pub(super) fn start_single_multi_hit(
        &mut self,
        context: native_action::ActionContext,
        mv: &firered_data::MoveData,
        steps: &mut Vec<Step>,
    ) {
        assert!(self.single_multi_hit.is_none());
        self.single_multi_hit = Some(Sequence {
            context,
            series: HitSeries {
                index: 0,
                count: 1,
                entered: false,
                bell_record: 0,
            },
            phase: if mv.effect == "EFFECT_BEAT_UP" { Phase::Beat(beat_up::Command::Accuracy) } else { Phase::Hit },
            triple: mv.effect == "EFFECT_TRIPLE_KICK",
            landed: 0,
            effectiveness: 10,
            no_effect: false,
            endured: false,
            focus_banded: false,
            beat: (mv.effect == "EFFECT_BEAT_UP").then(beat_up::PartyAttack::default),
            result: None,
            wait: None,
        });
        steps.push(Step::AdvanceSingleMultiHit);
    }

    /// Survival is resultmessage at the end of the loop, not a page after
    /// each datahpupdate. A later hit's movevaluescleanup replaces its flags.
    pub(super) fn multi_hit_data_committed(
        &mut self,
        p: &SinglePreparedDamage,
        steps: &mut Vec<Step>,
    ) {
        if self.single_multi_hit.is_none() || p.before_sub != 0 {
            return;
        }
        let (hp, endure, name) = if p.attacker_is_player {
            (self.enemy.hp, self.enemy_endure, self.foe_name())
        } else {
            (
                self.player.hp,
                self.player_endure,
                self.player.display_name().to_owned(),
            )
        };
        if hp != 1 || p.damage < p.before_hp {
            return;
        }
        let (flag, id, caption) = if endure {
            (0x40, 153, format!("{name}\nendured the hit!"))
        } else if p.flinch_focus_band == Some(true) {
            (0x80, 303, format!("{name} hung on\nusing its FOCUS BAND!"))
        } else {
            return;
        };
        self.native_single_move_flag(flag);
        let sequence = self.single_multi_hit.as_mut().unwrap();
        sequence.endured = endure;
        sequence.result = Some((id, caption));
        steps.retain(|step| {
            !matches!(step,Step::ShowText(text)
            if text=="The foe's mon endured the hit!" || text=="The FOCUS BAND saved it!")
        });
    }

    pub(super) fn single_multi_hit_hp_return(&mut self, steps: &mut Vec<Step>) {
        let sequence = self.single_multi_hit.as_mut().expect("multi-hit HP return");
        sequence.phase = if sequence.beat.is_some() { Phase::Beat(beat_up::Command::Result) } else { Phase::Blank };
        steps.push(Step::AdvanceSingleMultiHit);
    }

    fn multi_hit_message(&mut self, sequence: &mut Sequence, id: u16, text: String, wait: u16) {
        self.message = text.split('\n').map(str::to_owned).collect();
        self.put_native_message(id, text, &[]);
        sequence.wait = Some((wait, true));
    }

    /// true keeps the current continuation while a printer/pause is busy;
    /// false replaces it with its child steps and a new continuation.
    pub(super) fn advance_single_multi_hit(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        steps: &mut Vec<Step>,
    ) -> bool {
        let mut sequence = self.single_multi_hit.take().expect("live multi-hit owner");
        if let Some((remaining, printer)) = sequence.wait.as_mut() {
            if *printer
                && self
                    .native_text
                    .as_ref()
                    .is_some_and(|text| !text.complete())
            {
                self.single_multi_hit = Some(sequence);
                return true;
            }
            *remaining = remaining.saturating_sub(1);
            if *remaining != 0 {
                self.single_multi_hit = Some(sequence);
                return true;
            }
            sequence.wait = None;
        }
        let player = sequence.context.player;
        let actor_hp = if player {
            self.player.hp
        } else {
            self.enemy.hp
        };
        match sequence.phase {
            Phase::Beat(command) => {
                let waiting = self.single_beat_command(&mut sequence, command, dex, chart, steps);
                self.single_multi_hit = Some(sequence);
                return waiting;
            }
            Phase::Hit => {
                self.native_single_move_context(&sequence.context);
                let before_hp = [self.player.hp, self.enemy.hp];
                sequence.result = None;
                sequence.endured = false;
                let name = sequence.context.current.clone();
                let replay = sequence.context.entry == native_action::Entry::Replay;
                dispatch_effect(
                    self,
                    dex,
                    chart,
                    steps,
                    player,
                    name,
                    replay,
                    Some(&mut sequence.series),
                    &mut sequence.context,
                );
                self.native_single_move_context(&sequence.context);
                let prepared = steps.iter_mut().find_map(|step| match step {
                    Step::ArmSingleDamage(p) => Some(p.as_mut()),
                    _ => None,
                });
                if let Some(p) = prepared {
                    // SpecialStatus.focusBanded survives movevaluescleanup.
                    // Every hit still draws, but a prior success keeps the
                    // survival flag until ActionFinished clears the bank.
                    sequence.focus_banded |= p.flinch_focus_band == Some(true);
                    if sequence.focus_banded {
                        p.flinch_focus_band = Some(true);
                        let (hp, sub) = if player {
                            (self.enemy.hp, self.enemy_sub)
                        } else {
                            (self.player.hp, self.player_sub)
                        };
                        if sub == 0 && p.damage >= hp {
                            p.preview_hp = 1;
                        }
                    }
                    sequence.effectiveness = p.eff_x10;
                    let mut after_hp = before_hp;
                    after_hp[usize::from(player)] = p.preview_hp;
                    for step in steps.iter_mut() {
                        if let Step::Attack {
                            attacker_is_player,
                            move_name,
                            damage,
                            eff_x10,
                            missed,
                            dyn_power,
                        } = step.clone()
                        {
                            *step = Step::MultiAttack {
                                attacker_is_player,
                                move_name,
                                damage,
                                eff_x10,
                                missed,
                                dyn_power,
                                first: sequence.series.index == 0,
                                remaining: (sequence.series.count - sequence.series.index) as u8,
                                before_hp,
                                after_hp,
                            };
                        }
                    }
                    // HP/post-hit controllers return to Blank, never directly
                    // to Hit. No subsequent damage/RNG is calculated here.
                } else {
                    self.multi_hit_failed(&mut sequence, steps);
                    sequence.phase = Phase::NoMoreHits;
                    steps.push(Step::AdvanceSingleMultiHit);
                }
            }
            Phase::Blank => {
                sequence.landed += 1;
                self.multi_hit_message(&mut sequence, 304, String::new(), 1);
                sequence.phase = Phase::MoveEnd;
                self.single_multi_hit = Some(sequence);
                return true;
            }
            Phase::MoveEnd => {
                sequence.phase = Phase::Tail;
                steps.extend([Step::ApplySingleMoveEnd, Step::AdvanceSingleMultiHit]);
            }
            Phase::Tail => {
                if !self.queue_single_move_end_children(
                    &sequence.context,
                    Step::AdvanceSingleMultiHit,
                    steps,
                ) {
                    sequence.context.finish(self);
                    sequence.phase = if sequence.beat.is_some() { Phase::Beat(beat_up::Command::Member) } else { Phase::Next };
                    steps.push(Step::AdvanceSingleMultiHit);
                }
            }
            Phase::Next => {
                sequence.series.index += 1;
                let target_hp = if player {
                    self.enemy.hp
                } else {
                    self.player.hp
                };
                let status = if player {
                    self.player_status
                } else {
                    self.enemy_status
                };
                let asleep = matches!(status, StatusCondition::Sleep(_))
                    && sequence.context.native_chosen.as_deref() != Some("SLEEP_TALK");
                sequence.phase =
                    if sequence.endured || sequence.series.index >= sequence.series.count {
                        Phase::Result
                    } else if actor_hp == 0 {
                        Phase::Effect
                    } else if target_hp == 0 || asleep {
                        if sequence.triple {
                            Phase::NoMoreHits
                        } else {
                            Phase::Result
                        }
                    } else {
                        Phase::Hit
                    };
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::NoMoreHits => {
                sequence.wait = Some((32, false));
                sequence.phase = Phase::Result;
                self.single_multi_hit = Some(sequence);
                return true;
            }
            Phase::Result => {
                sequence.phase = Phase::Effectiveness;
                if let Some((id, text)) = sequence.result.take() {
                    self.multi_hit_message(&mut sequence, id, text, 64);
                    self.single_multi_hit = Some(sequence);
                    return true;
                }
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::Effectiveness => {
                sequence.phase = Phase::Count;
                let result = if sequence.no_effect {
                    None
                } else {
                    match sequence.effectiveness {
                        1..=9 => Some((221, "It's not very effective…".to_owned())),
                        11.. => Some((222, "It's super effective!".to_owned())),
                        _ => None,
                    }
                };
                if let Some((id, text)) = result {
                    self.multi_hit_message(&mut sequence, id, text, 64);
                    self.single_multi_hit = Some(sequence);
                    return true;
                }
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::Count => {
                sequence.phase = Phase::Effect;
                let allowed = if sequence.triple {
                    self.single_move_registers.result & 8 == 0
                } else {
                    !sequence.no_effect
                };
                if sequence.landed > 0 && allowed {
                    let text = format!("Hit {} time(s)!", sequence.landed);
                    self.multi_hit_message(&mut sequence, 34, text, 64);
                    self.single_multi_hit = Some(sequence);
                    return true;
                }
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::Effect => {
                self.restart_single_multi_move_end(sequence.triple && sequence.series.entered);
                if sequence.series.entered {
                    let roll = self.rng.next(100);
                    let mv = dex.move_(&sequence.context.current).unwrap();
                    if let MoveEffect::MultiHitStatus { status, chance, .. } = move_effect(mv) {
                        let ability = if player {
                            self.player.ability.as_deref()
                        } else {
                            self.enemy.ability.as_deref()
                        };
                        let chance =
                            u32::from(chance) * abilities::secondary_chance_percent(ability) / 100;
                        if roll <= chance && !sequence.no_effect {
                            if let Some(effect) = status_effect::Effect::from_status(status, false)
                            {
                                let change = self
                                    .apply_single_major_status(effect, false, false, false, false);
                                self.queue_single_status(change, true, steps);
                            }
                        }
                    }
                }
                sequence.phase = Phase::Faint;
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::Faint => {
                target_faint_before_contact(self, player, &sequence.context.current, true, steps);
                sequence.phase = Phase::Finish;
                steps.push(Step::AdvanceSingleMultiHit);
            }
            Phase::Finish => {
                if !self.queue_single_move_end_children(
                    &sequence.context,
                    Step::AdvanceSingleMultiHit,
                    steps,
                ) {
                    sequence.context.finish(self);
                    self.single_script_end(false, steps);
                    return false;
                }
            }
        }
        self.single_multi_hit = Some(sequence);
        false
    }

    fn multi_hit_failed(&mut self, sequence: &mut Sequence, steps: &mut Vec<Step>) {
        let attack = steps.iter().find_map(|step| match step {
            Step::Attack {
                missed, eff_x10, ..
            } => Some((*missed, *eff_x10)),
            _ => None,
        });
        let missed = attack.is_some_and(|(missed, _)| missed);
        sequence.no_effect = true;
        if sequence.triple && sequence.landed > 0 && missed {
            self.native_single_move_result(self.single_move_registers.result & !1);
            sequence.no_effect = false;
            steps.clear();
            return;
        }
        let player = sequence.context.player;
        let actor = if player {
            self.player.display_name().to_owned()
        } else {
            self.foe_name()
        };
        let target = if player {
            self.foe_name()
        } else {
            self.player.display_name().to_owned()
        };
        if let Some((missed, eff)) = attack {
            // Triple Kick increments its string counter before typecalc,
            // unlike the generic loop which increments after datahpupdate.
            if sequence.triple && !missed {
                sequence.landed += 1;
            }
            sequence.effectiveness = eff;
            for step in steps.iter_mut() {
                if matches!(step, Step::Attack { .. }) {
                    *step = Step::ShowTextPage(
                        format!("{actor} used"),
                        format!("{}!", self.move_label(&sequence.context.current)),
                    );
                }
            }
            sequence.result = Some(if missed {
                (23, format!("{actor}'s\nattack missed!"))
            } else {
                (27, format!("It doesn't affect\n{target}…"))
            });
        }
        // Protect/Wonder Guard supply their own result page. Keep the
        // attack string but move this final page behind the script's pause.
        if steps.len() > 1 {
            let id = if sequence.context.protected { 24 } else { 26 };
            match steps.last().unwrap() {
                Step::ShowText(text) => sequence.result = Some((id, text.clone())),
                Step::ShowTextPage(a, b) => sequence.result = Some((id, format!("{a}\n{b}"))),
                _ => return,
            }
            steps.pop();
        }
    }
}

#[cfg(test)]
mod tests;
