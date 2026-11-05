//! Entry abilities for double battles.

use super::*;

impl DoubleBattle {

    /// Cmd_switchineffects runs weather now, but only arms Intimidate/Trace.
    /// HandleFaintedMonActions scans those bits after EXP and every required
    /// replacement has returned. Do not copy an ability from an outgoing mon.
    pub(super) fn entry_abilities(&mut self, side: Side, slot: usize) {
        if !self.battler(side, slot).alive() { return; }
        if self.start_weather_on_entry(side,slot,true) {return;}
        self.arm_entry_abilities(side,slot);
        self.authored_entry_effects(side,slot);
        self.switch_in_held_item(side,slot);
    }

    pub(super) fn set_entry_weather(&mut self, side: Side, slot: usize) {
        if let Some((weather, turns, line)) = firered_data::studio_abilities::entry_weather(&self.battler(side, slot).mon) {
            if self.weather != weather || !self.weather_permanent {
                self.weather = weather;
                self.weather_turns = turns;
                self.weather_permanent = turns == 0;
                self.messages.push(line);
            }
        }
        let (ability, name) = {
            let b = self.battler(side, slot);
            (b.mon.ability.clone(), if side==Side::Enemy {format!("Foe {}",b.mon.display_name())} else {b.mon.display_name().to_string()})
        };
        if let Some(w) = match abilities::entry_weather(ability.as_deref()) {
            0 => None,
            w => Some(w),
        } {
            // An already-permanent sky needs no second announcement; a timed
            // one is upgraded to permanent (battle_util.c:1749-1755).
            if self.weather != w || !self.weather_permanent {
                self.weather = w;
                self.weather_turns = 0;
                self.weather_permanent = true;
                self.messages.push(match w {
                    1 => format!("{name}'s DRIZZLE\nmade it rain!"),
                    2 => format!("{name}'s DROUGHT\nintensified the sun's rays!"),
                    _ => format!("{name}'s SAND STREAM\nwhipped up a sandstorm!"),
                });
            }
        }
    }

    pub(super) fn entry_trace(&mut self, side: Side, slot: usize) {
        if let Some(text)=self.try_entry_trace(side,slot) {
            self.battler_mut(side,slot).entry_flags.trace_pending=false;
            self.messages.push(text);
        }
        self.authored_entry_effects(side,slot);
    }

    /// Return the one original Trace script selected by this scan. No eligible
    /// foe leaves STATUS3_TRACE armed, with no RNG draw, for a later scan.
    pub(super) fn try_entry_trace(&mut self, side: Side, slot: usize) -> Option<String> {
        let (ability,name)={let b=self.battler(side,slot);(b.mon.ability.clone(),if side==Side::Enemy {format!("Foe {}",b.mon.display_name())} else {b.mon.display_name().to_string()})};
        if ability.as_deref() == Some("TRACE") {
            let foe_side = side.other();
            let candidates: Vec<Option<String>> = (0..2)
                .map(|s| {
                    let d = self.battler(foe_side, s);
                    if d.alive() {
                        d.mon.ability.clone()
                    } else {
                        None
                    }
                })
                .collect();
            let borrowed: Vec<Option<&str>> = candidates.iter().map(|a| a.as_deref()).collect();
            let eligible=borrowed.iter().filter(|a|a.is_some_and(|a|!a.is_empty() && a!="NONE")).count();
            let roll = if eligible==2 {self.rng.next(2)} else {0};
            if let Some(i) = abilities::trace_pick(&borrowed, roll) {
                let traced = candidates[i].clone().unwrap_or_default();
                self.battler_mut(side, slot).set_temporary_ability(Some(traced.clone()));
                let target=self.battler(foe_side,i).mon.display_name();
                let prefix=if foe_side==Side::Enemy {"Foe "} else {""};
                let display=traced.replace('_'," ");
                return Some(format!("{name} TRACED\n{prefix}{target}'s {display}!"));
            }
        }
        None
    }

    pub(super) fn authored_entry_effects(&mut self, side: Side, slot: usize) {
        let live_status=Some(self.battler(side,slot).status);
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(&mut self.battler_mut(side, slot).mon, "entry_heal",live_status) {
            self.messages.push(t);
        }
        let b = self.battler_mut(side, slot);
        let lines = firered_data::studio_abilities::stat_event(&b.mon, &mut b.stages, "entry_stat");
        self.messages.extend(lines);
        self.authored_stat_effects(side, slot, AbilityTrigger::Entry);
    }

    pub(super) fn authored_hit_effects(&mut self, side:Side, slot:usize, trigger:AbilityTrigger, mv:&MoveData, physical:bool) {
        let mon=&self.battler(side,slot).mon;
        let chance=firered_data::authored_abilities::get_for(mon)
            .and_then(|a|a.hit_chance(trigger,mv,physical,mon.hp,mon.max_hp));
        let Some(chance)=chance else{return};
        if chance<100 && self.rng.next(100)>=chance as u32{return;}
        self.authored_stat_effects(side,slot,trigger);
    }

    pub(super) fn authored_stat_effects(&mut self, side: Side, slot: usize, trigger: AbilityTrigger) {
        let bearer=self.battler(side,slot);
        if !bearer.alive() { return; }
        let name=bearer.mon.display_name().to_string();
        let custom=firered_data::authored_abilities::get_for(&bearer.mon).cloned();
        if let Some(custom)=custom {
            for change in custom.changes(trigger) {
                let (stat,delta)=change.change();
                if self.battler_mut(side,slot).stages.modify(stat,delta) {
                    self.messages.push(format!("{name}'s {}: {} {}!",custom.display,stat_label(stat),if delta>0 {"rose"} else {"fell"}));
                }
            }
            {
                let mon=&self.battler(side,slot).mon;
                let heal=custom.heal_amount_for(trigger,mon.hp,mon.max_hp);
                if heal>0 {

                    self.battler_mut(side,slot).mon.hp+=heal;

                    self.messages.push(format!("{name}'s {} restored HP!",custom.display));

                }
            }
        }
    }

    pub(super) fn soundproof_blocks(&self, side: Side, slot: usize, move_name: &str) -> bool {
        crate::battle::is_sound_move(move_name)
            && self.battler(side, slot).mon.ability.as_deref() == Some("SOUNDPROOF")
    }

    pub(super) fn record_attack_string(&mut self, action: &Action) {
        if !self.native_attack_string() {
            self.battler_mut(action.side, action.slot).last_printed_move = Some(action.move_name.clone());
        }
    }

    pub(super) fn soundproof_message(&mut self, side: Side, slot: usize, move_name: &str) {
        self.native_move_target((side,slot));
        let mon = &self.battler(side, slot).mon;
        let name = if side == Side::Enemy { format!("Foe {}", mon.display_name()) }
            else { mon.display_name().to_string() };
        self.messages.push(format!("{name}'s SOUNDPROOF\nblocks {}!", self.move_label(move_name)));
    }

    /// The first target's blocked script still reaches MOVEEND_NEXT_TARGET.
    /// It spends PP once; a second live target gets its own canceller and,
    /// if unblocked, the obedience check skipped by the first target.
    pub(super) fn first_soundproof_gate(&mut self, dex: &Pokedex, action: &Action,
        multi: bool, printed: bool) -> (Option<(Side, usize)>, bool) {
        self.first_soundproof_gate_at(dex,action,multi,printed,None)
    }

    pub(super) fn first_soundproof_gate_at(&mut self, dex: &Pokedex, action: &Action,
        multi: bool, printed: bool, only_target: Option<(Side,usize)>) -> (Option<(Side, usize)>, bool) {
        let Some(mv) = dex.move_(&action.move_name) else { return (None, false); };
        if !crate::battle::is_sound_move(&action.move_name) { return (None, false); }
        let both = mv.target == firered_data::pokedex::TARGET_BOTH;
        let targets: Vec<(Side, usize)> = if let Some(target)=only_target {vec![target]} else if both {
            self.alive_foes(action.side).into_iter().map(|s| (action.side.other(), s)).collect()
        } else {
            let target = self.pick_target(action, mv);
            self.obedience_random_target = target;
            target.into_iter().collect()
        };
        let Some(&(side, slot)) = targets.first() else { return (None, false); };
        if !self.soundproof_blocks(side, slot, &action.move_name) { return (None, false); }
        if !printed {
            let mon = &self.battler(action.side, action.slot).mon;
            let actor = if action.side == Side::Enemy { format!("Foe {}", mon.display_name()) }
                else { mon.display_name().to_string() };
            self.record_attack_string(action);
            self.messages.push(format!("{actor} used {}!", self.move_label(&action.move_name)));
            if !multi { self.spend_move_pp(dex, action); }
        }
        if !printed { self.record_last_move(action,None); }
        self.soundproof_message(side, slot, &action.move_name);
        // Its script reached MoveEnd before the next target's canceler sets
        // OBEYS. Keep that first pass unavailable rather than borrowing the
        // eventual successful second pass's mobility result.
        self.commit_native_move_pass();
        if let Some(&(second_side, second_slot)) = targets.get(1) {
            self.native_target_pass(action,(second_side,second_slot),mv.type_id);
            if !self.soundproof_blocks(second_side, second_slot, &action.move_name) {
                return (Some((side, slot)), false);
            }
            self.soundproof_message(second_side, second_slot, &action.move_name);
        }
        (Some((side, slot)), true)
    }

    /// SYNCHRONIZE (`battle_util.c:2185-2210`, hung off the move-end hooks
    /// MOVEEND_SYNCHRONIZE_TARGET / _ATTACKER, battle_script_commands.c:
    /// 4120-4140): burn, poison and paralysis caught by the holder bounce
    /// back onto the battler that inflicted them. TOXIC is downgraded to
    /// plain poison on the way out (`synchronizeMoveEffect == MOVE_EFFECT_TOXIC
    /// → MOVE_EFFECT_POISON`), sleep and freeze never travel, and in a double
    /// battle each struck holder reflects onto *its own* attacker — the ally
    /// is not involved.
    pub(super) fn synchronize_reflect(
        &mut self,
        dex: &Pokedex,
        from_contact: bool,
        victim_side: Side,
        victim_slot: usize,
        source_side: Side,
        source_slot: usize,
        status: &StatusCondition,
    ) {
        if let Some(requests)=&mut self.synchronize_capture {
            requests.push(SynchronizeRequest {from_contact,victim_side,victim_slot,source_side,source_slot,status:status.clone()});
            return;
        }

        if self.battler(victim_side, victim_slot).mon.ability.as_deref() != Some("SYNCHRONIZE") {
            return;
        }
        let reflected = match status {
            StatusCondition::Burn => StatusCondition::Burn,
            StatusCondition::Paralysis => StatusCondition::Paralysis,
            StatusCondition::Poison => StatusCondition::Poison,
            _ => return,
        };
        let receiver = self.battler(source_side, source_slot);
        if !receiver.alive() { return; }
        let victim_name = self.prefixed_battler_name(victim_side, victim_slot);
        let receiver_name = self.prefixed_battler_name(source_side, source_slot);
        if firered_data::status_immune(dex, receiver.mon.ability.as_deref(), &receiver.mon.type_ids, reflected) {
            let prevention = match reflected {
                StatusCondition::Poison => "IMMUNITY", StatusCondition::Burn => "WATER_VEIL",
                StatusCondition::Paralysis => "LIMBER", _ => unreachable!(),
            };
            if receiver.mon.ability.as_deref() == Some(prevention) {
                let prevention = prevention.replace('_', " ");
                // STRINGID_PKMNSXPREVENTSYSZ uses fixed attacker/defender
                // placeholders, including attacker-side contact Synchronize.
                let (atk, atk_ability, def, def_ability) = if from_contact {
                    (&victim_name, "SYNCHRONIZE", &receiver_name, prevention.as_str())
                } else { (&receiver_name, prevention.as_str(), &victim_name, "SYNCHRONIZE") };
                self.messages.push(format!("{atk}'s {atk_ability}\nprevents {def}'s\n{def_ability} from working!"));
            } else {
                self.messages.push(format!("{victim_name}'s SYNCHRONIZE\nhad no effect on {receiver_name}!"));
            }
            return;
        }
        // Primary immunity prevention is selected before the existing-status gate.
        if !receiver.status.is_none() { return; }
        self.battler_mut(source_side, source_slot).status = reflected;
        self.messages.push(Self::ability_status_text(&victim_name, "SYNCHRONIZE", &receiver_name, reflected));
        self.record_major_status_visual(source_side,source_slot,reflected);
    }

    /// INTIMIDATE on entry (battle start / bench-in): every opposing battler
    /// loses one ATTACK stage, whatever its stage already is — the ROM's
    /// `statbuffchange` only refuses at the -6 floor — behind the
    /// SUBSTITUTE / CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE gates
    /// (`BattleScript_IntimidateActivates`, data/battle_scripts_1.s:3985-4011).
    pub(super) fn entry_intimidate(&mut self, side: Side, slot: usize) {
        self.battler_mut(side,slot).entry_flags.intimidate_pending=false;
        for target in 0..2 {self.entry_intimidate_target(side,slot,target);}
    }

    pub(super) fn entry_intimidate_target(&mut self, side: Side, slot: usize, s:usize) {
        if let Some((text,_))=self.apply_entry_intimidate_target(side,slot,s) {
            self.messages.push(text);
        }
    }

    pub(super) fn apply_entry_intimidate_target(&mut self, side: Side, slot: usize, s:usize) -> Option<(String,bool)> {
        let holder = self.battler(side, slot);
        if holder.mon.ability.as_deref() != Some("INTIMIDATE") {
            return None;
        }
        let name = match side {
            Side::Enemy => format!("Foe {}", holder.mon.display_name()),
            Side::Player => holder.mon.display_name().to_string(),
        };
        let foe_side = side.other();
            let (target, alive, sub, attack, guard) = {
                let d = self.battler(foe_side, s);
                let target = match foe_side {
                    Side::Enemy => format!("Foe {}", d.mon.display_name()),
                    Side::Player => d.mon.display_name().to_string(),
                };
                let guard = abilities::stat_drop_blocked(d.mon.ability.as_deref(), StatKind::Attack, -1)
                    .then(|| {
                        let ability = d.mon.ability.as_deref().unwrap_or_default().replace('_'," ");
                        format!("{target}'s {ability}\nprevented {name}'s\nINTIMIDATE from working!")
                    });
                (target, d.alive(), self.has_sub(foe_side, s), d.stages.attack, guard)
            };
            // `jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE, BattleScript_IntimidateFail`
            // prints nothing (:3990).
            if !alive || sub {
                return None;
            }
            if let Some(text) = guard {
                // `BattleScript_IntimidateAbilityFail` (:4007-4011).
                return Some((text,false));
            }
            if attack <= -6 { return None; }
            self.battler_mut(foe_side, s).stages.attack = attack - 1;
            // `sText_PkmnCutsAttackWith` (src/battle_message.c:276) — the
            // same line the singles print (M711).
            Some((format!("{name}'s INTIMIDATE\ncuts {target}'s ATTACK!"),true))
    }
}
