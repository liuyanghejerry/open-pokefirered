use super::*;
use firered_data::{Mon, MoveData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Accuracy,
    Pp,
    Member,
    Damage,
    Result,
    Faint,
}

#[derive(Default)]
pub(super) struct PartyAttack {
    cursor: usize,
    damage: u32,
    miss: Option<(u8, u8)>,
}

impl Battle {
    pub(in crate::battle) fn beat_up_member(&self, player: bool, index: usize) -> Option<Mon> {
        if player {
            let slot = self.origin.iter().position(|&i| i == index)?;
            let mut member = self.party.get(slot)?.clone();
            if slot == 0 {
                member.hp = self.player.hp;
                member.status = Some(self.player_status);
            }
            Some(member)
        } else if usize::from(self.enemy_slot) == index {
            Some(self.enemy_party_mon())
        } else {
            self.enemy_queue_slots
                .iter()
                .position(|&i| usize::from(i) == index)
                .and_then(|i| self.enemy_queue.get(i))
                .cloned()
        }
    }

    fn single_beat_fighter(
        &self,
        player: bool,
        party: &mut PartyAttack,
        dex: &Pokedex,
        mv: &MoveData,
    ) -> Option<(String, u32)> {
        let defender = if player { &self.enemy } else { &self.player };
        if defender.hp == 0 {
            return None;
        }
        while party.cursor < 6 {
            let index = party.cursor;
            party.cursor += 1;
            let Some(member) = self.beat_up_member(player, index) else {
                continue;
            };
            let Some(damage) =
                firered_data::battle::beat_up_damage(dex, &member, defender, mv.power, false)
            else {
                continue;
            };
            let prefix = if player {
                ""
            } else if self.is_trainer {
                "Foe "
            } else {
                "Wild "
            };
            return Some((
                format!("{prefix}{}'s attack!", member.display_name()),
                damage,
            ));
        }
        None
    }

    fn prepare_beat_hit(
        &mut self,
        player: bool,
        mv: &MoveData,
        member_damage: u32,
        band: &mut bool,
    ) -> (SinglePreparedDamage, Step, bool) {
        let critical = self.present_critical(player);
        let raw = member_damage * if critical { 2 } else { 1 };
        let damage = firered_data::damage_spread(raw, self.rng.next(16) as u8) as u16;
        let (target, sub, endure) = if player {
            (&self.enemy, self.enemy_sub, self.enemy_endure)
        } else {
            (&self.player, self.player_sub, self.player_endure)
        };
        if target.held_behavior() == Some("FOCUS_BAND") {
            *band |= self.rng.next(100) < 10;
        }
        let hp = if sub != 0 {
            target.hp
        } else if endure || *band {
            target.hp.saturating_sub(damage).max(1)
        } else {
            target.hp.saturating_sub(damage)
        };
        let prepared = SinglePreparedDamage {
            attacker_is_player: player,
            mv_name: mv.name.clone(),
            mv: mv.clone(),
            mv_use: mv.clone(),
            mv_dmg_class: mv.clone(),
            damage,
            eff_x10: 10,
            missed: false,
            pending_confusion: false,
            pending_flinch: None,
            flinch_focus_band: Some(*band),
            ohko_results: Vec::new(),
            preview_hp: hp,
            exploding: false,
            target_faint_announced: false,
            pursuit_switch: false,
            pre_faint_committed: false,
            data_committed: false,
            before_hp: 0,
            before_sub: 0,
            live_secondary: false,
        };
        let before_hp = [self.player.hp, self.enemy.hp];
        let mut after_hp = before_hp;
        after_hp[usize::from(player)] = hp;
        let attack = Step::MultiAttack {
            attacker_is_player: player,
            move_name: mv.name.clone(),
            damage,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
            first: false,
            remaining: 1,
            before_hp,
            after_hp,
        };
        (prepared, attack, critical)
    }

    pub(in crate::battle) fn plan_beat_up(
        &mut self,
        context: &mut native_action::ActionContext,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
        steps: &mut Vec<Step>,
    ) {
        let miss = self.present_accuracy(dex, chart, context).err();
        steps.extend(context.attack_string(self));
        context.pp(self, mv, false);
        if let Some((kind, flags)) = miss {
            let target = if context.player {
                self.foe_name()
            } else {
                self.player.display_name().to_owned()
            };
            let text = match kind {
                1 => format!("{target} protected itself!"),
                3 => format!("{target} avoided damage with WONDER GUARD!"),
                _ if flags & 8 != 0 => format!("It doesn't affect {target}…"),
                _ => "The attack missed!".into(),
            };
            steps.push(Step::ShowText(text));
            return;
        }
        let mut party = PartyAttack::default();
        let mut band = false;
        let mut landed = 0;
        let mut hits = HitSeries {
            index: 0,
            count: 6,
            entered: true,
            bell_record: 0,
        };
        while let Some((name, damage)) =
            self.single_beat_fighter(context.player, &mut party, dex, mv)
        {
            self.native_single_move_begin(mv.type_id);
            self.native_single_move_context(context);
            steps.push(Step::NativeText {
                string_id: 163,
                text: name,
                suffix: Vec::new(),
            });
            let (packet, attack, critical) =
                self.prepare_beat_hit(context.player, mv, damage, &mut band);
            steps.push(Step::AttackStringComplete);
            steps.push(attack);
            if critical {
                steps.push(Step::ShowText("A critical hit!".into()));
            }
            crate::battle::strike::apply_single_damage_tail(
                self,
                dex,
                steps,
                packet,
                Some(&mut hits),
            );
            context.finish(self);
            landed += 1;
            hits.index += 1;
        }
        if landed == 0 {
            self.native_single_move_flag(0x20);
            steps.push(Step::ShowText("But it failed!".into()));
        }
    }

    pub(super) fn single_beat_command(
        &mut self,
        s: &mut Sequence,
        command: Command,
        dex: &Pokedex,
        chart: &TypeChart,
        steps: &mut Vec<Step>,
    ) -> bool {
        let mv = dex.move_(&s.context.current).unwrap();
        let player = s.context.player;
        match command {
            Command::Accuracy => {
                self.native_single_move_context(&s.context);
                let miss = self.present_accuracy(dex, chart, &mut s.context).err();
                s.beat.as_mut().unwrap().miss = miss;
                let attack = s.context.attack_string(self);
                s.phase = Phase::Beat(Command::Pp);
                if !attack.is_empty() {
                    let actor = if player {
                        self.player.display_name().to_string()
                    } else {
                        self.foe_name()
                    };
                    let text = format!("{actor} used\n{}!", self.move_label(&mv.name));
                    self.multi_hit_message(s, 4, text, if miss.is_none() { 32 } else { 1 });
                    return true;
                }
            }
            Command::Pp => {
                s.context.pp(self, mv, false);
                if let Some((miss, flags)) = s.beat.as_ref().unwrap().miss {
                    let name = if player {
                        self.foe_name()
                    } else {
                        self.player.display_name().to_owned()
                    };
                    let actor = if player {
                        self.player.display_name().to_owned()
                    } else {
                        self.foe_name()
                    };
                    let (id, text) = match miss {
                        1 => (24, format!("{name}\nprotected itself!")),
                        3 => (26, format!("{name} avoided\ndamage with WONDER GUARD!")),
                        _ if flags & 8 != 0 => (27, format!("It doesn't affect\n{name}…")),
                        _ => (23, format!("{actor}'s\nattack missed!")),
                    };
                    s.phase = Phase::Finish;
                    self.multi_hit_message(s, id, text, 64);
                    return true;
                }
                s.phase = Phase::Beat(Command::Member);
            }
            Command::Member => {
                if let Some((text, damage)) =
                    self.single_beat_fighter(player, s.beat.as_mut().unwrap(), dex, mv)
                {
                    self.native_single_move_begin(mv.type_id);
                    self.native_single_move_context(&s.context);
                    s.beat.as_mut().unwrap().damage = damage;
                    s.result = None;
                    s.phase = Phase::Beat(Command::Damage);
                    self.multi_hit_message(s, 163, text, 1);
                    return true;
                }
                s.phase = Phase::Finish;
                if s.landed == 0 {
                    self.native_single_move_flag(0x20);
                    self.multi_hit_message(s, 13, "But it failed!".into(), 64);
                    return true;
                }
            }
            Command::Damage => {
                let (prepared, attack, critical) = self.prepare_beat_hit(
                    player,
                    mv,
                    s.beat.as_ref().unwrap().damage,
                    &mut s.focus_banded,
                );
                steps.push(Step::ArmSingleDamage(Box::new(prepared)));
                // Keep the current party member's attack caption for this hit.
                steps.push(Step::AttackStringComplete);
                steps.push(attack);
                if critical {
                    steps.push(Step::ShowText("A critical hit!".into()));
                }
                steps.push(Step::ApplySinglePostHit);
                return false;
            }
            Command::Result => {
                s.landed += 1;
                s.phase = Phase::Beat(Command::Faint);
                if let Some((id, text)) = s.result.take() {
                    self.multi_hit_message(s, id, text, 64);
                    return true;
                }
            }
            Command::Faint => {
                target_faint_before_contact(self, player, &mv.name, true, steps);
                s.phase = Phase::MoveEnd;
            }
        }
        steps.push(Step::AdvanceSingleMultiHit);
        false
    }
}
