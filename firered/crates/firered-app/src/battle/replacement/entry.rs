//! switchineffects' Spikes child. HP belongs to DataHP, never to bar drawing;
//! the native faint callback must return before clear/status/text and EXP.
use super::{Battle, Command, Phase as ReplacementPhase, Pokedex, Reason, Replacement, Step};

pub(super) struct Entry {
    phase: Phase,
    damage: u16,
    pause: u8,
    fainted: bool,
    origin: Reason,
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    HealthBar,
    DataHp,
    PrintSpikes,
    WaitSpikes,
    TryFaint,
    FaintPause,
    FaintAnimation,
    FaintClear,
    PrintFaint,
    EmptyString,
    Return,
}

impl Entry {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"damage":self.damage,
            "pause":self.pause,"fainted":self.fainted,"origin":format!("{:?}",self.origin)})
    }
}

impl Battle {
    pub(super) fn tick_single_entry(&mut self, r: &mut Replacement, dex: &Pokedex) {
        let id = usize::from(!r.player);
        let mut e = r.entry.take().unwrap_or_else(|| {
            if !r.player {
                self.reset_single_sent_mons(false);
            }
            self.single_replacement_entry = false;
            self.single_pending_faints[id] = false;
            self.single_move_registers.fainted &= !(1 << id);
            if let Some(pass) = &mut self.single_move_end {
                pass.fainted &= !(1 << id);
            }
            let (mon, layers) = if r.player {
                (&self.player, self.enemy_spikes)
            } else {
                (&self.enemy, self.player_spikes)
            };
            Entry {
                phase: Phase::HealthBar,
                damage: self.spikes_bill(mon, layers, dex),
                pause: 0,
                fainted: false,
                origin: self
                    .single_replacement
                    .incoming_reason
                    .take()
                    .unwrap_or(Reason::Entry),
            }
        });
        match e.phase {
            Phase::HealthBar => {
                if e.damage == 0 {
                    r.phase = ReplacementPhase::Done;
                } else {
                    self.single_passive_hp_packet(i32::from(e.damage));
                    self.emit_single_replacement(r, Command::HealthBar(e.damage.min(10000) as i16));
                    e.phase = Phase::DataHp;
                }
            }
            Phase::DataHp => {
                // IGNORE_SUBSTITUTE | PASSIVE_DAMAGE bypasses the passed
                // substitute without filling Counter, Mirror Coat or Bide.
                let mon = if r.player {
                    &mut self.player
                } else {
                    &mut self.enemy
                };
                mon.hp = mon.hp.saturating_sub(e.damage);
                self.hp_show[id] = None;
                self.hp_hold_recoil[id] = false;
                self.strike_hp_target[id] = None;
                self.emit_single_replacement(r, Command::Hp);
                e.phase = Phase::PrintSpikes;
            }
            Phase::PrintSpikes => {
                self.put_native_message(
                    149,
                    format!("{} is hurt\nby SPIKES!", self.single_entry_name(r.player)),
                    &[],
                );
                self.emit_single_replacement(r, Command::Text);
                e.phase = Phase::WaitSpikes;
            }
            Phase::WaitSpikes => {
                // Cmd_waitmessage only counts after the printer controller
                // clears. A/B speeds the printer but cannot skip this wait.
                e.pause += 1;
                if e.pause == 64 {
                    e.pause = 0;
                    e.phase = Phase::TryFaint;
                }
            }
            Phase::TryFaint => {
                let opposing_level = self.enemy.level;
                let mon = if r.player {
                    &mut self.player
                } else {
                    &mut self.enemy
                };
                if mon.hp != 0 {
                    r.phase = ReplacementPhase::Done;
                } else {
                    e.fainted = true;
                    // AdjustFriendshipOnBattleFaint, including its level-gap
                    // tier. Do not apply this again in the later replacement.
                    if r.player {
                        let loss = if opposing_level.saturating_sub(mon.level) > 29 {
                            if mon.friendship >= 200 {
                                10
                            } else {
                                5
                            }
                        } else {
                            1
                        };
                        mon.friendship = mon.friendship.saturating_sub(loss);
                        self.party[0].friendship = mon.friendship;
                    }
                    self.native_single_move_fainted(id);
                    self.single_pending_faints[id] = true;
                    self.emit_single_replacement(r, Command::FaintCry);
                    e.phase = Phase::FaintPause;
                }
            }
            Phase::FaintPause => {
                e.pause += 1;
                if e.pause == 64 {
                    e.phase = Phase::FaintAnimation;
                }
            }
            Phase::FaintAnimation => {
                self.emit_single_replacement(r, Command::Faint);
                e.phase = Phase::FaintClear;
            }
            Phase::FaintClear => {
                self.faint_hidden[id] = true;
                self.clear_effects_on_faint(r.player, dex);
                self.emit_single_replacement(r, Command::Status);
                e.phase = Phase::PrintFaint;
            }
            Phase::PrintFaint => {
                self.put_native_message(
                    if r.player { 28 } else { 29 },
                    format!("{}\nfainted!", self.single_entry_name(r.player)),
                    &[0xfb],
                );
                self.emit_single_replacement(r, Command::Text);
                e.phase = Phase::EmptyString;
            }
            Phase::EmptyString => {
                self.put_native_message(304, String::new(), &[]);
                self.emit_single_replacement(r, Command::Text);
                e.phase = Phase::Return;
            }
            Phase::Return => r.phase = ReplacementPhase::Done,
        }
        r.entry = Some(e);
    }

    fn single_entry_name(&self, player: bool) -> String {
        if player {
            self.player.display_name().chars().take(10).collect()
        } else {
            format!(
                "{}{}",
                if self.is_trainer { "Foe " } else { "Wild " },
                self.enemy
                    .display_name()
                    .chars()
                    .take(10)
                    .collect::<String>()
            )
        }
    }

    pub(super) fn finish_single_entry(
        &mut self,
        r: &Replacement,
        _dex: &Pokedex,
        steps: &mut Vec<Step>,
    ) {
        if !r.entry.as_ref().expect("entry child returned").fainted {
            steps.push(Step::SingleEntryEffects { player: r.player });
            if r.entry.as_ref().unwrap().origin == Reason::Fainted {
                steps.push(Step::CancelSingleRemainingActions);
            } else if r.entry.as_ref().unwrap().origin == Reason::BatonPass {
                steps.push(Step::SingleReplacementMoveEnd);
            } else if r.entry.as_ref().unwrap().origin == Reason::ForcedSwitch {
                steps.push(Step::FinishSingleForcedEntry { player: r.player });
            }
        } else {
            steps.push(Step::SingleSpikesFaint { player: r.player });
        }
    }
}
