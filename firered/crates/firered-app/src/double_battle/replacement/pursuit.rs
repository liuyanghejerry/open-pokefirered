//! BattleScript_PursuitDmgOnSwitchOut is a call inside ActionSwitch.
//! It has no attack canceller/accuracy command and only moveend cases 3..6.
use super::super::{
    abilities, battler_at, battler_index, crit_rolls, crit_stage, Action, CommittedDoubleStrike,
    DoubleBattle, DoubleStrikePhase, InputState, LiveDoubleStrike, Pokedex, PreparedDoubleStrike,
    Side,
};
use super::ordinary::Switch;
use crate::{game::BattleLearnPage, move_anim::MoveAnim};
use firered_data::opponent_switch as native;

mod animation;
mod damage;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Pause,
    AttackString,
    AttackWait,
    Pp,
    PpCommit,
    Critical,
    Damage,
    Type,
    Adjust,
    Move,
    MoveWait,
    AnimationOff,
    EffectSound,
    HitStart,
    HitBlink,
    Hp,
}

pub(in crate::double_battle) struct Hit {
    pub action: Action,
    slot: usize,
    phase: Phase,
    counter: u8,
    pub flags: u8,
    pub banded: bool,
    critical: bool,
    damage: i32,
    base: Option<native::State>,
    party_pp: Option<u8>,
    animation: Option<MoveAnim<'static>>,
    movie: Option<animation::Movie>,
    body: bool,
    hidden: bool,
    healthbox: Option<(i16, u8)>,
    healthbox_y: i16,
}

impl Hit {
    pub(super) fn new(action: Action, slot: usize, flags: u8, banded: bool) -> Self {
        Self {
            action,
            slot,
            phase: Phase::Pause,
            counter: 32,
            flags,
            banded,
            critical: false,
            damage: 0,
            base: None,
            party_pp: None,
            animation: None,
            movie: None,
            body: false,
            hidden: false,
            healthbox: None,
            healthbox_y: 0,
        }
    }
    fn actor(&self) -> usize {
        battler_index(self.action.side, self.action.slot)
    }
    fn target(&self) -> (Side, usize) {
        self.action.target_battler()
    }
    fn target_id(&self) -> usize {
        let (s, i) = self.target();
        battler_index(s, i)
    }
    pub(in crate::double_battle) fn affected(&self) -> bool {
        self.flags & 0x29 == 0
    }
}

impl DoubleBattle {
    // The caller swaps attacker and target after the admission command.
    pub(super) fn begin_pursuit_roles(&mut self, action: &Action) {
        self.native_action_actor(action);
        let (side, slot) = action.target_battler();
        self.native_global_target = battler_index(side, slot) as u8;
    }

    pub(in crate::double_battle) fn tick_pursuit(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        input: &InputState,
    ) {
        let mut p = page.pursuit.take().expect("Pursuit call");
        match p.phase {
            Phase::Pause => {
                p.counter -= 1;
                if p.counter == 0 {
                    p.phase = Phase::AttackString;
                }
            }
            Phase::AttackString => {
                self.native_attack_string();
                let text = self.pursuit_attack_string(&p);
                self.messages[page.position] = text.clone();
                page.printer = BattleLearnPage::new_script_wait(
                    &text.replace('\n', "\\n"),
                    0,
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                );
                p.phase = Phase::AttackWait;
            }
            Phase::AttackWait => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done {
                    p.phase = Phase::Pp;
                }
            }
            Phase::Pp => {
                self.pursuit_pay_pp(&mut p);
                p.phase = Phase::PpCommit;
            }
            Phase::PpCommit => {
                self.pursuit_commit_pp(&mut p);
                p.phase = Phase::Critical;
            }
            Phase::Critical => {
                p.critical = self.pursuit_critical(&p);
                p.phase = Phase::Damage;
            }
            Phase::Damage => {
                self.pursuit_base(dex, &mut p);
                p.phase = Phase::Type;
            }
            Phase::Type => {
                self.pursuit_type(&mut p);
                p.phase = Phase::Adjust;
            }
            Phase::Adjust => {
                self.pursuit_adjust(&mut p);
                page.prepared = Some(self.pursuit_prepared(dex, &p));
                p.phase = Phase::Move;
            }
            Phase::Move => {
                if !self.anim_on || !p.affected() {
                    p.counter = 32;
                    p.phase = Phase::AnimationOff;
                } else if self.native_se_playing && p.counter < 29 {
                    p.counter += 1;
                } else {
                    if self.native_se_playing {
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::stop_se_players());
                    }
                    p.counter = 0;
                    p.movie = Some(animation::Movie::Before);
                    p.phase = Phase::MoveWait;
                }
            }
            Phase::MoveWait => {
                if self.pursuit_movie(&mut p) {
                    p.phase = Phase::EffectSound;
                }
            }
            Phase::AnimationOff => {
                p.counter -= 1;
                if p.counter == 0 {
                    p.phase = Phase::EffectSound;
                }
            }
            Phase::EffectSound => {
                if p.affected() {
                    let song = if p.flags & 2 != 0 {
                        firered_data::sfx::SE_SUPER_EFFECTIVE
                    } else if p.flags & 4 != 0 {
                        firered_data::sfx::SE_NOT_EFFECTIVE
                    } else {
                        firered_data::sfx::SE_EFFECTIVE
                    };
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        song,
                        if p.target_id() & 1 == 0 { -64 } else { 63 },
                        crate::sfx::SfxSource::Battle,
                    ));
                }
                p.phase = Phase::HitStart;
            }
            Phase::HitStart => {
                let (side, slot) = p.target();
                if !p.affected() || self.battler(side, slot).semi_move().is_some() {
                    p.phase = Phase::Hp;
                } else {
                    p.counter = 0;
                    p.healthbox = Some((1, 0));
                    p.phase = Phase::HitBlink;
                }
            }
            Phase::HitBlink => {
                if p.counter == 32 {
                    p.hidden = false;
                    p.phase = Phase::Hp;
                } else {
                    if p.counter % 4 == 0 {
                        p.hidden = !p.hidden;
                    }
                    p.counter += 1;
                }
            }
            Phase::Hp => {
                if p.affected() {
                    page.phase = DoubleStrikePhase::AnimationController;
                } else {
                    self.remove_front_message();
                    let (s, i) = p.target();
                    page.committed = Some(CommittedDoubleStrike {
                        prepared: page.prepared.take().unwrap(),
                        hp_before: self.battler(s, i).mon.hp,
                        ko: false,
                        sub_hp: None,
                        results: Vec::new(),
                    });
                    page.phase = DoubleStrikePhase::CriticalRegister;
                }
            }
        }
        if let Some((direction, count)) = p.healthbox {
            p.healthbox_y = direction;
            p.healthbox = if count == 20 {
                p.healthbox_y = 0;
                None
            } else {
                Some((-direction, count + 1))
            };
        }
        page.pursuit = Some(p);
    }

    fn pursuit_attack_string(&self, p: &Hit) -> String {
        format!(
            "{} used\n{}!",
            self.prefixed_battler_name(p.action.side, p.action.slot),
            self.move_label("PURSUIT")
        )
    }

    fn pursuit_pay_pp(&mut self, p: &mut Hit) {
        let (side, slot) = p.target();
        let cost =
            1 + u8::from(self.battler(side, slot).mon.ability.as_deref() == Some("PRESSURE"));
        let b = self.battler_mut(p.action.side, p.action.slot);
        let cell = b.mon.moves.get_mut(p.slot).expect("selected PP byte");
        if cell.1 == 0 {
            return;
        }
        cell.1 = cell.1.saturating_sub(cost);
        if !b.transformed
            && b.pre_transform.is_none()
            && b.party_moves.get(p.slot).is_some_and(|m| m.0 == cell.0)
        {
            p.party_pp = Some(cell.1);
        }
    }

    fn pursuit_commit_pp(&mut self, p: &mut Hit) {
        if let Some(value) = p.party_pp.take() {
            self.battler_mut(p.action.side, p.action.slot).party_moves[p.slot].1 = value;
            if p.action.side == Side::Player {
                self.player_party[self.slot_party_index[p.action.slot]].moves[p.slot].1 = value;
            }
        }
    }

    pub(in crate::double_battle) fn pursuit_choice(&mut self, page: &LiveDoubleStrike) {
        let p = page.pursuit.as_ref().unwrap();
        self.pursuit_choice_for(&p.action, p.flags);
    }

    fn pursuit_choice_for(&mut self, action: &Action, flags: u8) {
        // jumpifnopursuitswitchdmg does NOT assign gChosenMove or OBEYS.
        let chosen = self
            .current_chosen_move
            .clone()
            .unwrap_or_else(|| "NONE".into());
        self.record_choice_moveend(
            action.side,
            action.slot,
            &chosen,
            self.current_move_obeyed,
            flags & 0x20 != 0,
        );
    }

    fn pursuit_give_exp(&mut self, dex: &Pokedex, target: (Side, usize)) {
        let (side, slot) = target;
        if self.battler(side, slot).mon.hp != 0 || self.battler(side, slot).fainted {
            return;
        }
        self.battler_mut(side, slot).fainted = true;
        if side == Side::Player {
            self.store_battler(slot);
        } else {
            let m = &self.enemy[slot].mon;
            let (species, level) = (m.species.clone(), m.level);
            self.fainted_foes.push((species.clone(), level));
            self.grant_faint_exp(dex, &species, level);
        }
    }

    pub(in crate::double_battle) fn finish_pursuit(
        &mut self,
        dex: &Pokedex,
        page: &LiveDoubleStrike,
    ) {
        let p = page.pursuit.as_ref().unwrap();
        self.pursuit_give_exp(dex, p.target());
        let switch = self
            .replacement
            .ordinary
            .as_mut()
            .expect("Pursuit returns to switch");
        switch.flags = p.flags;
        switch.banded = p.banded;
        switch.waiting_exp = true;
        let action = switch.action.clone();
        self.native_action_actor(&action);
        // The caller's swap leaves Target naming the just-completed pursuer.
        self.native_global_target = p.actor() as u8;
    }

    pub(super) fn pursuit_immediate(
        &mut self,
        dex: &Pokedex,
        switch: &mut Switch,
        action: Action,
        slot: usize,
    ) {
        self.begin_pursuit_roles(&action);
        let mut p = Hit::new(action, slot, switch.flags, switch.banded);
        self.native_attack_string();
        self.messages.push(self.pursuit_attack_string(&p));
        self.pursuit_pay_pp(&mut p);
        self.pursuit_commit_pp(&mut p);
        p.critical = self.pursuit_critical(&p);
        self.pursuit_base(dex, &mut p);
        self.pursuit_type(&mut p);
        self.pursuit_adjust(&mut p);
        let prepared = self.pursuit_prepared(dex, &p);
        let hit = if p.affected() {
            self.commit_strike_hp(prepared)
        } else {
            let (s, i) = p.target();
            CommittedDoubleStrike {
                prepared,
                hp_before: self.battler(s, i).mon.hp,
                ko: false,
                sub_hp: None,
                results: Vec::new(),
            }
        };
        if hit.sub_hp.is_some() {
            let count = if self.battler(p.target().0, p.target().1).sub_hp == 0 {
                2
            } else {
                1
            };
            self.messages
                .extend(hit.results.iter().take(count).cloned());
        }
        if hit.prepared.critical {
            self.messages.push("A critical hit!".into());
        }
        self.messages.extend(self.pursuit_result_strings(&mut p));
        let actor_was_alive = self.battler(p.action.side, p.action.slot).mon.hp != 0;
        self.announce_hit_faint(&hit);
        if hit.ko {
            self.clear_fainted_battler(dex, p.target().0, p.target().1);
        }
        if actor_was_alive && self.battler(p.action.side, p.action.slot).mon.hp == 0 {
            self.clear_fainted_battler(dex, p.action.side, p.action.slot);
        }
        self.synchronize_capture = Some(Vec::new());
        if p.affected() {
            self.apply_hit_contact(dex, &hit);
        }
        let sync = self.synchronize_capture.take().unwrap();
        while let Some(cure) = self.next_immunity_cure() {
            self.apply_immunity_cure(cure);
            self.write_immunity_status(cure);
            let (s, i) = battler_at(cure.battler);
            self.messages.push(format!(
                "{}'s {} cured its {}!",
                self.prefixed_battler_name(s, i),
                cure.ability,
                cure.reason
            ));
        }
        for r in sync {
            self.synchronize_reflect(
                dex,
                r.from_contact,
                r.victim_side,
                r.victim_slot,
                r.source_side,
                r.source_slot,
                &r.status,
            );
        }
        self.pursuit_choice_for(&p.action, p.flags);
        self.pursuit_give_exp(dex, p.target());
        switch.flags = p.flags;
        switch.banded = p.banded;
        self.native_action_actor(&switch.action);
        self.native_global_target = p.actor() as u8;
    }

    pub(crate) fn pursuit_debug(&self) -> Option<serde_json::Value> {
        let switch = self.replacement.ordinary.as_ref().filter(|_| self.replacement.return_script.as_ref().is_some_and(|s| s.stage == super::finish::Stage::Pursuit))?;
        let hit = self
            .live_strike
            .as_ref()
            .and_then(|page| page.pursuit.as_ref());
        Some(
            serde_json::json!({"switcher":battler_index(switch.action.side,switch.action.slot),
            "next":switch.next,"candidates":switch.candidates.iter().map(|(a,physical)|serde_json::json!({
                "actor":battler_index(a.side,a.slot),"target":battler_index(a.target_side,a.target),
                "move":a.move_name,"physical_slot":physical,"switch":a.is_switch,"item":a.is_item
            })).collect::<Vec<_>>(),
            "waiting_exp":switch.waiting_exp,"hit":hit.map(|p|serde_json::json!({
                "actor":p.actor(),"target":p.target_id(),"phase":format!("{:?}",p.phase),
                "slot":p.slot,"flags":p.flags,"damage":p.damage,"critical":p.critical,
                "banded":p.banded,"counter":p.counter,"hidden":p.hidden,
                "movie":p.movie.map(|m|format!("{m:?}"))}))}),
        )
    }
}
