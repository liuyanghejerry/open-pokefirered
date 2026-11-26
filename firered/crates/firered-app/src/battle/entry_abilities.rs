//! Entry abilities for single battles and field menus.

use super::*;

impl Battle {
    pub fn set_enigma_berry(&mut self, berry: Option<firered_data::enigma_berry::EnigmaBerry>) {
        let arc = berry.map(std::sync::Arc::new);
        self.player.bind_enigma_berry(arc.clone());
        for mon in &mut self.party {
            mon.bind_enigma_berry(arc.clone());
        }
    }

    /// ABILITYEFFECT_TRACE (battle_util.c:2231-2288): the incoming mon copies
    /// the opposing active's ability — TRACE itself is what it keeps on
    /// copying, so the source is read before the swap.
    pub(super) fn entry_trace_for(&mut self, is_player: bool) -> Option<String> {
        if self.ghost_concealed { return None; }
        let (ability, source, name) = if is_player {
            (
                self.player.ability.clone(),
                self.enemy.ability.clone(),
                self.player.display_name().to_string(),
            )
        } else {
            (
                self.enemy.ability.clone(),
                self.player.ability.clone(),
                self.enemy.display_name().to_string(),
            )
        };
        if ability.as_deref() != Some("TRACE") {
            return None;
        }
        // A single battle is the one-opponent case of the same picker the
        // doubles engine uses.
        let candidates = [source.as_deref()];
        let Some(0) = abilities::trace_pick(&candidates, 0) else {
            return None;
        };
        let ability_name = source.unwrap_or_default();
        if is_player {
            self.player.ability = Some(ability_name.clone());
        } else {
            self.enemy.ability = Some(ability_name.clone());
        }
        Some(format!("{name} traced the foe's {ability_name}!"))
    }

    /// One INTIMIDATE activation against the other battler
    /// (`BattleScript_IntimidateActivates`, data/battle_scripts_1.s:3985-4011):
    /// one Attack stage off whatever the target's stage already is —
    /// `statbuffchange` refuses only at the -6 floor (:3994 jumps to
    /// `BattleScript_IntimidateFail`) — behind the SUBSTITUTE / CLEAR_BODY /
    /// HYPER_CUTTER / WHITE_SMOKE gates of :3990-3993. A substitute or the
    /// floor prints nothing at all; a blocking ability prints the ROM's
    /// `STRINGID_PREVENTEDFROMWORKING` page (:4007-4011), which the port
    /// phrases like its other stat-drop guards. `user_is_player` is the side
    /// whose ability fires; the line is `sText_PkmnCutsAttackWith`
    /// (src/battle_message.c:276).
    pub(super) fn intimidate_drop(&mut self, user_is_player: bool) -> Vec<String> {
        if self.ghost_concealed { return Vec::new(); }
        let (sub, attack) = if user_is_player {
            (self.enemy_sub, self.enemy_stages.attack)
        } else {
            (self.player_sub, self.player_stages.attack)
        };
        if sub > 0 || attack <= -6 {
            return Vec::new();
        }
        let (guard, name, foe) = if user_is_player {
            (
                stat_drop_guard(&self.enemy, StatKind::Attack, -1),
                self.player.display_name().to_string(),
                self.foe_name(),
            )
        } else {
            (
                stat_drop_guard(&self.player, StatKind::Attack, -1),
                self.foe_name(),
                self.player.display_name().to_string(),
            )
        };
        if let Some(text) = guard {
            return vec![text];
        }
        if user_is_player {
            self.enemy_stages.attack -= 1;
        } else {
            self.player_stages.attack -= 1;
        }
        vec![format!("{name}'s INTIMIDATE\ncut {foe}'s ATTACK!")]
    }

    pub(super) fn intimidate_steps(&mut self, user_is_player: bool) -> Vec<Step> {
        let before = if user_is_player {
            self.enemy_stages.attack
        } else {
            self.player_stages.attack
        };
        let lines = self.intimidate_drop(user_is_player);
        let after = if user_is_player {
            self.enemy_stages.attack
        } else {
            self.player_stages.attack
        };
        let mut out = Vec::new();
        if after < before {
            // BattleScript_IntimidateActivates: playanimation BS_TARGET,
            // B_ANIM_STATS_CHANGE, STAT_ANIM_MINUS1 + STAT_ATK (22).
            out.push(Step::PlayStatChangeAnim {
                target_is_player: !user_is_player,
                arg: 22,
                controller_behind_substitute: false,
            });
        }
        out.extend(lines.into_iter().map(Step::ShowText));
        out
    }

    /// INTIMIDATE on entry, both battlers at the battle's start (the weather /
    /// TRACE halves of the same switch-in step are
    /// [`Self::entry_weather_for`] and [`Self::entry_trace_for`]).
    pub(super) fn apply_intimidate(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        if self.player.ability.as_deref() == Some("INTIMIDATE") {
            out.extend(self.intimidate_drop(true));
        }
        if self.enemy.ability.as_deref() == Some("INTIMIDATE") {
            out.extend(self.intimidate_drop(false));
        }
        out
    }

    /// The whole switch-in step for one side, in the ROM's order: entry
    /// weather (battle_util.c:1748) then TRACE (:2231). Returns the lines for
    /// the caller to route (the intro's message queue, or a switch's steps).
    pub(super) fn switchin_ability_texts(&mut self, is_player: bool) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(t) = self.entry_weather_for(is_player) {
            out.push(t);
        }
        let mut changes = Vec::new();
        self.single_forecast_immediate(&mut changes);
        out.extend(changes.into_iter().filter_map(|step| if let Step::ShowText(text) = step {Some(text)} else {None}));
        out.extend(self.switchin_other_ability_texts(is_player));
        out
    }

    pub(super) fn switchin_other_ability_texts(&mut self, is_player: bool) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(t) = self.entry_trace_for(is_player) {
            out.push(t);
        }
        let mon = if is_player { &mut self.player } else { &mut self.enemy };
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(mon, "entry_heal",Some(if is_player { self.player_status } else { self.enemy_status })) { out.push(t); }
        let stages = if is_player { &mut self.player_stages } else { &mut self.enemy_stages };
        out.extend(firered_data::studio_abilities::stat_event(mon, stages, "entry_stat"));
        out.extend(self.authored_stat_texts(is_player, AbilityTrigger::Entry));
        out
    }

    pub(super) fn authored_hit_texts(&mut self, is_player:bool, trigger:AbilityTrigger, mv:&firered_data::MoveData, physical:bool)->Vec<String> {
        let mon=if is_player{&self.player}else{&self.enemy};
        let chance=firered_data::authored_abilities::get_for(mon)
            .and_then(|a|a.hit_chance(trigger,mv,physical,mon.hp,mon.max_hp));
        let Some(chance)=chance else{return Vec::new()};
        if chance<100 && self.rng.next(100)>=chance as u32{return Vec::new();}
        self.authored_stat_texts(is_player,trigger)
    }

    pub(super) fn authored_stat_texts(&mut self, is_player: bool, trigger: AbilityTrigger) -> Vec<String> {
        let mut out = Vec::new();
        let mon = if is_player { &self.player } else { &self.enemy };
        if mon.hp == 0 { return out; }
        if let Some(custom) = firered_data::authored_abilities::get_for(mon).cloned() {
            let name = mon.display_name().to_string();
            let stages = if is_player { &mut self.player_stages } else { &mut self.enemy_stages };
            for change in custom.changes(trigger) {
                let (stat, delta) = change.change();
                if stages.modify(stat, delta) {
                    out.push(format!("{name}'s {}: {} {}!",custom.display,stat_label(stat),if delta>0 {"rose"} else {"fell"}));
                }
            }
            {
                let mon=if is_player { &mut self.player } else { &mut self.enemy };
                let heal=custom.heal_amount_for(trigger,mon.hp,mon.max_hp);
                if heal>0 {mon.hp+=heal;out.push(format!("{name}'s {} restored HP!",custom.display));}
            }
        }
        out
    }

    pub(super) fn authored_recovery_steps(&mut self, before: [u16; 2], mut lines: Vec<String>) -> Vec<Step> {
        let after = [self.player.hp, self.enemy.hp];
        let mut steps = Vec::new();
        // An authored trigger heals only its own bearer; its recovery text
        // is the final line after any stat-change lines.
        let recovery = lines.pop();
        steps.extend(lines.into_iter().map(Step::ShowText));
        if let Some(text) = recovery {
            for side in 0..2 {
                if after[side] > before[side] {
                    self.hp_show[side].get_or_insert(before[side]);
                    steps.push(Step::ChangeHp { enemy: side == 1, before: before[side], after: after[side] });
                }
            }
            steps.push(Step::ShowText(text));
        }
        steps
    }

    pub(super) fn authored_hit_steps(&mut self, is_player: bool, trigger: AbilityTrigger, mv: &firered_data::MoveData, physical: bool) -> Vec<Step> {
        let before = [self.player.hp, self.enemy.hp];
        let lines = self.authored_hit_texts(is_player, trigger, mv, physical);
        self.authored_recovery_steps(before, lines)
    }

    pub(super) fn authored_turn_end_steps(&mut self, is_player: bool) -> Vec<Step> {
        let before = [self.player.hp, self.enemy.hp];
        let lines = self.authored_stat_texts(is_player, AbilityTrigger::TurnEnd);
        self.authored_recovery_steps(before, lines)
    }

    /// The battle-opening switch-in step: the foe's mon is out first, then
    /// ours (the ROM runs HandleIntimidate-style switch-in effects per battler
    /// in battler order), then the INTIMIDATE stage drop. The lines come back
    /// to the caller — they print *before* the action menu
    /// (`BattleScript_IntimidateActivates`, data/battle_scripts_1.s:3985-
    /// 4002), so the intro shows them as its own boxes instead of burying them
    /// under the prompt (M711).
    pub(super) fn apply_switchin_abilities(&mut self) -> Vec<String> {
        let mut out = self.switchin_ability_texts(false);
        out.extend(self.switchin_ability_texts(true));
        out.extend(self.apply_intimidate());
        out
    }

    /// AbilityBattleEffects(MOVES_BLOCK) precedes NoPP and obedience.
    /// Called moves use the same gate before their effect, charging the
    /// originally selected move's PP.
    pub(super) fn soundproof_gate(&mut self, is_player: bool, mv: &firered_data::pokedex::MoveData, pp_move: &str,
        rebound: bool, after_obedience: bool, steps: &mut Vec<Step>) -> bool {
        let defender = if is_player { &self.enemy } else { &self.player };
        if !is_sound_move(&mv.name) || defender.ability.as_deref() != Some("SOUNDPROOF") {
            return false;
        }
        let defender_name = if is_player { self.foe_name() } else { self.player.display_name().to_string() };
        let actor_name = if is_player { self.player.display_name().to_string() } else { self.foe_name() };
        let multi = if is_player {
            self.forced_move.is_some() || self.player_uproar > 0 || self.bide_lock.is_some()
                || invuln_active_for(self) || self.player_chargeup.is_some()
        } else {
            self.enemy_forced_move.is_some() || self.enemy_uproar > 0
                || self.enemy_bide_lock.is_some() || self.enemy_chargeup.is_some()
        };
        if !rebound && !multi {
            let mon = if is_player { &mut self.player } else { &mut self.enemy };
            if let Some((_, pp)) = mon.moves.iter_mut().find(|(n, _)| n == pp_move) {
                *pp = pp.saturating_sub(1);
            }
        }
        if !rebound {
            let last = if after_obedience { Some(pp_move.to_string()) } else { None };
            if is_player { self.player_last_move = last; self.player_last_printed_move = Some(pp_move.to_string()); }
            else { self.enemy_last_move = last; self.enemy_last_printed_move = Some(pp_move.to_string()); }
            steps.push(Step::ShowTextPage(format!("{actor_name} used"), format!("{}!", move_label(pp_move))));
        }
        steps.push(Step::ShowTextPage(format!("{defender_name}'s SOUNDPROOF"),
            format!("blocks {}!", move_label(&mv.name))));
        true
    }
}
