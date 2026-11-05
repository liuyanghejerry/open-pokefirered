//! Mobility for single battles and field menus.

use super::*;

impl Battle {

    pub(super) fn prevent_action(&mut self, is_player: bool) {
        self.cancel_multi_turn(is_player);
        if is_player { self.player_couldnt_move = true; } else { self.enemy_couldnt_move = true; }
    }

    /// BattleScript_DoSelfConfusionDmg: cancel multi-turn locks, apply the
    /// normal damage adjustment, then update the attacker's own HP.
    pub(super) fn self_hit(&mut self, is_player: bool, current_move: &str, steps: &mut Vec<Step>) {
        use firered_data::obedience::{self_hit_damage, adjust_self_hit, SelfHitSurvival};
        let (mon, stages, status, sub, endure) = if is_player {
            (&self.player, self.player_stages, self.player_status, self.player_sub, self.player_endure)
        } else {
            (&self.enemy, self.enemy_stages, self.enemy_status, self.enemy_sub, self.enemy_endure)
        };
        let base = self_hit_damage(mon, stages, status,
            if is_player { self.badges } else { Default::default() }, current_move);
        let hp = mon.hp;
        let band = mon.held_behavior() == Some("FOCUS_BAND");
        let name = if is_player { mon.display_name().to_string() } else { format!("Foe {}", mon.display_name()) };
        let (damage, survival) = adjust_self_hit(base, hp, band, endure, sub > 0, |bound| self.rng.next(bound));
        self.hp_show[usize::from(!is_player)].get_or_insert(hp);
        if is_player {
            self.player.hp = hp.saturating_sub(damage);
            self.player_couldnt_move = true;
        } else {
            self.enemy.hp = hp.saturating_sub(damage);
            self.enemy_couldnt_move = true;
        }
        self.cancel_multi_turn(is_player);
        steps.push(Step::SelfHit { is_player, damage });
        match survival {
            SelfHitSurvival::None => {},
            SelfHitSurvival::Endure => steps.push(Step::ShowText(format!("{name} endured the hit!"))),
            SelfHitSurvival::FocusBand => steps.push(Step::ShowTextPage(format!("{name} hung on using"), "its FOCUS BAND!".into())),
        }
    }

    /// ENDTURN_ABILITIES: TRUANT advances even when sleep/freeze stopped the
    /// action. Faint replacements planned early represent entry after this pass.
    pub(super) fn ent_truant(&mut self, is_player: bool) {
        if is_player && self.player.ability.as_deref() == Some("TRUANT") && self.player.hp > 0 {
            self.player_truant = !self.player_truant;
        } else if !is_player && self.enemy.ability.as_deref() == Some("TRUANT")
            && self.enemy.hp > 0 && !self.enemy_truant_late_entry {
            self.enemy_truant = !self.enemy_truant;
        }
    }

    /// Primary status progresses even for sleep-compatible moves. Wake/thaw
    /// messages resume the same action; a thaw-hit move clears FREEZE later.
    pub(super) fn check_mobility(&mut self, is_player: bool, mv: &firered_data::MoveData, steps: &mut Vec<Step>) -> bool {
        use abilities::PrimaryNotice as N;
        let mon = if is_player { &self.player } else { &self.enemy };
        let status = if is_player { self.player_status } else { self.enemy_status };
        let name = if is_player { mon.display_name().to_string() } else { self.foe_name() };
        let gate = abilities::primary_action_gate(status, mon.ability.as_deref(), &mv.name,
            mv.effect == "EFFECT_THAW_HIT", self.player_uproar > 0 || self.enemy_uproar > 0, |bound| self.rng.next(bound));
        if is_player { self.player_status = gate.status; } else { self.enemy_status = gate.status; }
        if matches!(gate.notice, N::WokeUp | N::UproarWake) {
            if is_player { self.player_nightmare = false; } else { self.enemy_nightmare = false; }
        }
        match gate.notice {
            N::None => {},
            N::Asleep => steps.push(Step::Immobile { is_player, reason: "is fast asleep" }),
            N::Frozen => steps.push(Step::Immobile { is_player, reason: "is frozen solid" }),
            N::WokeUp => steps.push(Step::ShowText(format!("{name} woke up!"))),
            N::UproarWake => steps.push(Step::ShowTextPage(format!("{name} woke up"), "in the UPROAR!".into())),
            N::Defrosted => steps.push(Step::ShowTextPage(format!("{name} was"), "defrosted!".into())),
        }
        if gate.blocked {
            if gate.notice != N::Frozen {
                if is_player { self.player_couldnt_move = true; } else { self.enemy_couldnt_move = true; }
            }
            return true;
        }
        // CANCELLER_TRUANT reads the counter; ENDTURN_ABILITIES advances it.
        if (if is_player { self.player.ability.as_deref() } else { self.enemy.ability.as_deref() }) == Some("TRUANT") {
            let lazy = if is_player { self.player_truant } else { self.enemy_truant };
            if lazy {
                self.cancel_multi_turn(is_player);
                steps.push(Step::Immobile { is_player, reason: "is loafing around" });
                if is_player { self.player_couldnt_move = true; } else { self.enemy_couldnt_move = true; }
                return true;
            }
        }
        false
    }
}
