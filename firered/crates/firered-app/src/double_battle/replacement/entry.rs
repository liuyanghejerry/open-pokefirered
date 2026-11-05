//! BattleScript_SpikesOnTarget/FaintedBattler through the faint script.
//! The shared native controllers own bar/OBJ completion; the script owns HP,
//! messages, pause64 and the handoff to EXP and mandatory party selection.
use super::*;

pub(super) struct Entry {
    pub(super) phase: Phase,
    damage: u16,
    pause: u8,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Phase {
    HealthBar,
    DataHp,
    PrintSpikes,
    SpikesText,
    TryFaint,
    FaintPause,
    FaintAnimation,
    FaintClear,
    PrintFaint,
    FaintText,
    EmptyText,
    EndFaint,
}
pub(super) enum Result {
    Waiting,
    Survived,
    Fainted,
}

impl DoubleBattle {
    pub(super) fn replacement_caption(&mut self, page: &mut LiveDoubleStrike, text: &str, wait: u32) {
        self.messages[page.position] = text.replace("\\n", "\n");
        page.printer = BattleLearnPage::new_script_wait(
            &text.replace('\n', "\\n"),
            wait,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
    }

    pub(super) fn tick_replacement_entry(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        input: &InputState,
    ) -> Result {
        let (selected, entry) = {
            let r = self.replacement.active.as_mut().unwrap();
            (r.selected, r.entry.take())
        };
        let Selection { side, slot, .. } = selected;
        let mut e = if let Some(e) = entry {
            e
        } else {
            self.clear_native_faint_marker(battler_index(side, slot));
            let Some(damage) = self.spikes_entry_damage(side, slot, dex) else {
                return Result::Survived;
            };
            Entry {
                phase: Phase::HealthBar,
                damage,
                pause: 0,
            }
        };
        match e.phase {
            Phase::HealthBar => {
                self.emit_replacement(Command::HealthBar(e.damage.min(10000) as i16));
                e.phase = Phase::DataHp;
            }
            Phase::DataHp => {
                self.native_passive_hp_packet(i32::from(e.damage));
                // HITMARKER_PASSIVE_DAMAGE: do not populate Counter/Mirror
                // Coat/contact records. IGNORE_SUBSTITUTE is consumed here.
                let mon = &mut self.battler_mut(side, slot).mon;
                mon.hp = mon.hp.saturating_sub(e.damage);
                self.emit_replacement(Command::Hp);
                e.phase = Phase::PrintSpikes;
            }
            Phase::PrintSpikes => {
                self.replacement_caption(
                    page,
                    &format!(
                        "{} is hurt\nby SPIKES!",
                        self.prefixed_battler_name(side, slot)
                    ),
                    64,
                );
                e.phase = Phase::SpikesText;
            }
            Phase::SpikesText | Phase::FaintText | Phase::EmptyText => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done || page.printer.script_wait_finished() {
                    e.phase = match e.phase {
                        Phase::SpikesText => Phase::TryFaint,
                        Phase::FaintText => {
                            self.replacement_caption(page, "", 0);
                            Phase::EmptyText
                        }
                        _ => Phase::EndFaint,
                    };
                }
            }
            Phase::TryFaint => {
                if self.battler(side, slot).alive() {
                    return Result::Survived;
                }
                self.native_move_fainted(side, slot);
                if side == Side::Player {
                    // AdjustFriendshipOnBattleFaint uses the higher opposing
                    // level in doubles, including an opposing fainted slot.
                    let opposing = self.enemy.iter().map(|b| b.mon.level).max().unwrap();
                    let mon = &mut self.player[slot].mon;
                    let loss = if opposing.saturating_sub(mon.level) > 29 {
                        if mon.friendship >= 200 {
                            10
                        } else {
                            5
                        }
                    } else {
                        1
                    };
                    mon.friendship = mon.friendship.saturating_sub(loss);
                    self.player_party[self.slot_party_index[slot]].friendship = mon.friendship;
                }
                self.battler_mut(side, slot).faint_announced = true;
                self.emit_replacement(Command::FaintCry);
                e.phase = Phase::FaintPause;
            }
            Phase::FaintPause => {
                e.pause += 1;
                if e.pause == 64 {
                    e.phase = Phase::FaintAnimation;
                }
            }
            Phase::FaintAnimation => {
                self.emit_replacement(Command::Faint);
                e.phase = Phase::FaintClear;
            }
            Phase::FaintClear => {
                self.faint_hidden[battler_index(side, slot)] = true;
                self.clear_fainted_battler(dex, side, slot);
                self.emit_replacement(Command::Status);
                e.phase = Phase::PrintFaint;
            }
            Phase::PrintFaint => {
                self.replacement_caption(page, &self.faint_caption(side, slot), 0);
                e.phase = Phase::FaintText;
            }
            Phase::EndFaint => return Result::Fainted,
        }
        self.replacement.active.as_mut().unwrap().entry = Some(e);
        Result::Waiting
    }

    pub(super) fn register_replacement_faint(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        self.battler_mut(side, slot).fainted = true;
        if side == Side::Player {
            self.store_battler(slot);
        } else {
            let mon = &self.enemy[slot].mon;
            let (species, level) = (mon.species.clone(), mon.level);
            self.fainted_foes.push((species.clone(), level));
            self.grant_faint_exp(dex, &species, level);
        }
        self.pending_replacements[battler_index(side, slot)] = true;
    }
}
