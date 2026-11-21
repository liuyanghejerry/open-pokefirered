//! Native damage commands yield to the controller host between RNG draws.
use super::*;

impl DoubleBattle {
    fn group_damage_base(
        &self,
        p: &Present,
        mv: &MoveData,
        dex: &Pokedex,
    ) -> firered_data::opponent_switch::State {
        let (actor, target) = (p.actor(), p.target_id());
        let mut state = self.opponent_switch_state(dex, 0);
        state.current_move = crate::battle::opponent_switch::native_move(dex, &mv.name);
        state.target = target as u8;
        state.dynamic_power = p.power;
        state.critical_multiplier = if p.critical { 2 } else { 1 };
        let multiplier =
            semi_multiplier(self.battler(p.target.0, p.target.1).semi_move(), &mv.name).max(1);
        state.damage = state
            .base_damage(actor, target)
            .wrapping_mul(i32::from(state.critical_multiplier))
            .wrapping_mul(i32::from(multiplier));
        if state.battlers[actor].helping_hand {
            state.damage = state.damage.wrapping_mul(15) / 10;
        }
        state
    }

    fn group_damage_type(
        &mut self,
        p: &mut Present,
        mv: &MoveData,
        state: &mut firered_data::opponent_switch::State,
    ) {
        let (actor, target) = (p.actor(), p.target_id());
        state.result_flags = p.flags;
        state.script_type_calc(actor, target);
        p.flags = state.result_flags;
        p.eff = if p.flags & 8 != 0 {
            0
        } else if p.flags & 2 != 0 {
            20
        } else if p.flags & 4 != 0 {
            5
        } else {
            10
        };
        let ability = self.battler(p.target.0, p.target.1).mon.ability.as_deref();
        let ability_miss = if p.flags & 1 == 0 {
            None
        } else {
            match ability {
                Some("LEVITATE") if mv.move_type == "TYPE_GROUND" => Some((4, "LEVITATE")),
                Some("WONDER_GUARD") if mv.power != 0 && (p.flags & 2 == 0 || p.flags & 4 != 0) => {
                    Some((3, "WONDER_GUARD"))
                }
                _ => None,
            }
        };
        if let Some((kind, ability)) = ability_miss {
            p.miss = Some(kind);
            p.last_used_ability = Some(ability);
            self.native_clear_incoming(p.target);
        }
        p.immune = p.flags & 8 != 0;
        let actor_mon = &self.battler(p.action.side, p.action.slot).mon;
        let target_mon = &self.battler(p.target.0, p.target.1).mon;
        let damage = firered_data::battle::apply_authored_damage_rules(
            state.damage.max(0) as u32,
            actor_mon,
            target_mon,
            mv,
        );
        let physical = is_physical_type(mv);
        let percent = firered_data::studio_abilities::damage_percent(
            100,
            actor_mon,
            target_mon,
            mv,
            physical,
            self.eff_weather(),
        );
        let percent = firered_data::studio_items::held_damage_percent(
            percent,
            actor_mon,
            target_mon,
            mv,
            physical,
            self.eff_weather(),
        );
        p.damage = (u64::from(damage) * u64::from(percent) / 100).min(u64::from(u32::MAX)) as u32;
    }

    /// The underground sweep calls typecalc again on its miss branch. A
    /// floating target can therefore replace the preceding Protect caption.
    pub(super) fn group_ground_miss(&mut self, p: &mut Present, mv: &MoveData, dex: &Pokedex) {
        let mut state = self.opponent_switch_state(dex, 0);
        state.current_move = crate::battle::opponent_switch::native_move(dex, &mv.name);
        self.group_damage_type(p, mv, &mut state);
    }

    /// The immediate battle API uses the same native calculation and gates as
    /// the controller-driven action; its caller owns target iteration and PP.
    pub(in crate::double_battle) fn plan_spread_hit(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        target: (Side, usize),
        mv: &MoveData,
        power: u16,
    ) {
        let explosion = move_effect(mv) == MoveEffect::Explosion;
        let mut p = Present::new(self, action, target, true, true);
        self.group_begin_target(&mut p, mv, target);
        p.power = power;
        if !explosion {
            self.present_check_accuracy(&mut p, mv, dex, chart);
            if p.miss.is_some() {
                if matches!(mv.effect.as_str(), "EFFECT_EARTHQUAKE" | "EFFECT_MAGNITUDE") {
                    self.group_ground_miss(&mut p, mv, dex);
                }
                self.messages.push(self.present_failure(&p).1);
                self.present_move_end_target(&p);
                return;
            }
            if let Some((_, text)) = self.absorbing_group_result(&mut p, mv) {
                if p.raw_damage < 0 {
                    self.battler_mut(target.0, target.1).mon.hp = p.final_hp;
                    self.present_commit_party_hp(target.0, target.1);
                }
                self.messages.push(text);
                self.present_move_end_target(&p);
                return;
            }
        }
        p.critical = self.present_critical(&p, mv);
        let mut state = self.group_damage_base(&p, mv, dex);
        self.group_damage_type(&mut p, mv, &mut state);
        self.present_adjust(&mut p);
        if explosion {
            let flags = (p.flags, p.miss, p.immune);
            self.present_check_accuracy(&mut p, mv, dex, chart);
            if p.miss.is_none() {
                (p.flags, p.miss, p.immune) = flags;
            }
        }
        if p.flags & NO_EFFECT != 0 {
            self.messages.push(self.present_failure(&p).1);
            if mv.target == firered_data::pokedex::TARGET_BOTH {
                self.rng.next(100);
            }
        } else {
            let prepared = self.present_prepared(&p, mv);
            let mut packet = mv.clone();
            packet.power = state.move_power.min(255) as u8;
            self.queue_move_animation(action, target.0, target.1, &packet);
            self.apply_prepared_strike(dex, prepared, &mut 0);
        }
        self.present_move_end_target(&p);
        self.commit_native_move_pass();
    }

    pub(super) fn group_damage_command(
        &mut self,
        p: &mut Present,
        g: &mut Group,
        mv: &MoveData,
        dex: &Pokedex,
    ) {
        match g.command {
            Command::Critical => {
                if g.kind == Kind::TripleKick {
                    p.power = 10 * u16::from(g.landed + 1);
                }
                p.critical = self.present_critical(p, mv);
                g.command = Command::BaseDamage;
            }
            Command::BaseDamage => {
                let state = self.group_damage_base(p, mv, dex);
                g.packet_power = state.move_power;
                p.damage = state.damage.max(0) as u32;
                g.damage_state = Some(Box::new(state));
                g.command = Command::TypeCalc;
            }
            Command::TypeCalc => {
                let mut state = g.damage_state.take().expect("base damage before typecalc");
                self.group_damage_type(p, mv, &mut state);
                if g.kind == Kind::Multi && p.flags & NO_EFFECT != 0 {
                    g.wait = 32;
                    p.pc = Pc::MissString;
                    g.command = Command::Shared;
                } else {
                    g.command = Command::AdjustDamage;
                }
            }
            Command::AdjustDamage => {
                p.band = g.band;
                self.present_adjust(p);
                if matches!(g.kind, Kind::Multi | Kind::TripleKick) {
                    g.band |= p.band;
                }
                if g.kind == Kind::Explosion {
                    g.command = Command::Accuracy;
                } else if g.kind == Kind::TripleKick && p.flags & NO_EFFECT != 0 {
                    g.wait = 32;
                    p.pc = Pc::MissString;
                    g.command = Command::Shared;
                } else {
                    p.pc = Pc::AttackAnimation;
                    g.command = Command::Shared;
                }
            }
            _ => unreachable!(),
        }
    }
}
