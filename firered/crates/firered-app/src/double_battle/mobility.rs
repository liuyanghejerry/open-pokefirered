//! Mobility for double battles.

use super::*;

impl DoubleBattle {

    /// The primary gate precedes Truant, recharge, flinch and Bide.
    pub(super) fn immobile(&mut self, action: &Action, dex: &Pokedex) -> bool {
        use abilities::PrimaryNotice as N;
        let b = self.battler(action.side, action.slot);
        let name = if action.side == Side::Enemy { format!("Foe {}", b.mon.display_name()) }
            else { b.mon.display_name().to_string() };
        let uproar = self.player.iter().chain(self.enemy.iter()).any(|b| b.uproar > 0);
        let thaw_hit = dex.move_(&action.move_name).is_some_and(|m| m.effect == "EFFECT_THAW_HIT");
        let (status, ability) = (b.status, b.mon.ability.clone());
        let gate = abilities::primary_action_gate(status, ability.as_deref(), &action.move_name,
            thaw_hit, uproar, |bound| self.rng.next(bound));
        let b = self.battler_mut(action.side, action.slot);
        b.status = gate.status;
        if matches!(gate.notice, N::WokeUp | N::UproarWake) { b.nightmare = false; }
        if gate.blocked && gate.notice != N::Frozen { b.couldnt_move = true; }
        match gate.notice {
            N::None => {},
            N::Asleep => self.messages.push(format!("{name} is fast asleep!")),
            N::Frozen => self.messages.push(format!("{name} is frozen solid!")),
            N::WokeUp => self.messages.push(format!("{name} woke up!")),
            N::UproarWake => self.messages.push(format!("{name} woke up\nin the UPROAR!")),
            N::Defrosted => self.messages.push(format!("{name} was\ndefrosted!")),
        }
        gate.blocked
    }

    pub(super) fn bide_gate(&mut self, dex: &Pokedex, chart: &TypeChart, action: &Action) -> bool {
        let b = self.battler(action.side, action.slot);
        let phase = b.bide_phase;
        if phase == 0 { return false; }
        let name = b.mon.display_name().to_string();
        let stored = b.bide_stored;
        let source=b.bide_source;
        if phase < 3 {
            self.battler_mut(action.side, action.slot).bide_phase += 1;
            self.messages.push(format!("{name} is biding its time!"));
        } else {
            // Both original release scripts re-enter attackcanceler after
            // CANCELLER_BIDE advanced its tracker. MULTIPLETURNS still skips
            // a new obedience roll, but that second entry sets HITMARKER_OBEYS
            // before clearing charging. StoringEnergy has no second entry.
            self.native_canceller_obeyed();
            let b = self.battler_mut(action.side, action.slot);
            b.bide_phase = 0; b.bide_stored = 0; b.bide_source=None; b.locked_action=None;b.multiple_turns=false;
            self.messages.push(format!("{name} unleashed its energy!"));
            if stored == 0 { self.native_but_it_failed(); }
            else {
                let target=source.filter(|&(side,slot)|self.battler(side,slot).alive()).or_else(|| {
                    let foes=self.alive_foes(action.side);
                    if foes.is_empty() {return None;}
                    if let Some(slot)=self.followme[side_index(action.side.other())].filter(|slot|foes.contains(slot)) {
                        return Some((action.side.other(),slot));
                    }
                    loop {
                        let (side,slot)=battler_at(self.rng.next(4) as usize);
                        if side!=action.side && self.battler(side,slot).alive() {return Some((side,slot));}
                    }
                });
                if let Some((side,slot))=target {
                    if let Some(mv)=dex.move_("BIDE") {
                        self.strike_with_fixed_damage(dex,chart,action,side,slot,mv,false,
                            Some(stored.saturating_mul(2).min(u16::MAX as u32) as u16));
                    }
                } else {self.native_but_it_failed();}
            }
        }
        true
    }

    pub(super) fn cancel_multi_turn(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.charging = false; b.locked_action=None; b.rampage_left = 0; b.uproar = 0;b.multiple_turns=false;
        b.bide_phase = 0; b.bide_stored = 0; b.bide_source=None; b.rollout_count = 0; b.fury_count = 0;
    }

    pub(super) fn self_hit(&mut self, action: &Action) {
        use firered_data::obedience::{self_hit_damage, adjust_self_hit, SelfHitSurvival};
        let b = self.battler(action.side, action.slot);
        let base = self_hit_damage(&b.mon, b.stages, b.status,
            if action.side == Side::Player { self.badges } else { Default::default() }, &action.move_name);
        let hp = b.mon.hp;
        let band = b.mon.held_behavior() == Some("FOCUS_BAND");
        let (endure, sub) = (b.endured, b.sub_hp > 0);
        let name = if action.side == Side::Player { b.mon.display_name().to_string() }
            else { format!("Foe {}", b.mon.display_name()) };
        let (damage, survival) = adjust_self_hit(base, hp, band, endure, sub, |bound| self.rng.next(bound));
        let b = self.battler_mut(action.side, action.slot);
        b.mon.hp = hp.saturating_sub(damage); b.couldnt_move = true;
        self.cancel_multi_turn(action.side, action.slot);
        self.messages.push("It hurt itself in its\nconfusion!".into());
        match survival {
            SelfHitSurvival::None => {},
            SelfHitSurvival::Endure => self.messages.push(format!("{name} endured the hit!")),
            SelfHitSurvival::FocusBand => self.messages.push(format!("{name} hung on using\nits FOCUS BAND!")),
        }
    }

    pub(super) fn late_immobile(&mut self, action: &Action) -> bool {
        use firered_data::obedience::{tick_confusion, ConfusionAction};
        let mut turns = self.battler(action.side, action.slot).confusion;
        if turns > 0 {
            let outcome = tick_confusion(&mut turns, |bound| self.rng.next(bound));
            self.battler_mut(action.side, action.slot).confusion = turns;
            let name = self.battler(action.side, action.slot).mon.display_name().to_string();
            if outcome == ConfusionAction::Clear {
                self.messages.push(format!("{name} snapped out of its confusion!"));
            } else {
                self.messages.push(format!("{name} is confused!"));
                if outcome == ConfusionAction::SelfHit { self.self_hit(action); return true; }
            }
        }
        if self.battler(action.side, action.slot).status == StatusCondition::Paralysis && self.rng.next(4) == 0 {
            let b = self.battler_mut(action.side, action.slot);
            b.couldnt_move = true;
            let name = b.mon.display_name().to_string();
            self.messages.push(format!("{name} is paralyzed! It can't move!"));
            // FRLG omits the C canceller call but its paralysis script still
            // executes cancelmultiturnmoves before MoveEnd restores visibility.
            self.cancel_multi_turn(action.side,action.slot);
            return true;
        }
        if self.battler(action.side, action.slot).infatuated && self.rng.next(2) == 0 {
            let b = self.battler_mut(action.side, action.slot);
            b.couldnt_move = true;
            let name = b.mon.display_name().to_string();
            self.cancel_multi_turn(action.side, action.slot);
            self.messages.push(format!("{name} is in love with its foe!"));
            return true;
        }
        false
    }
}
