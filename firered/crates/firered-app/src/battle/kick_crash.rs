//! BattleScript_MoveMissedDoDamage skips critcalc and bills BS_ATTACKER.
use super::{
    is_physical, studio_damage_percent, Battle, Mon, Pokedex, StatStages, StatusCondition, Step,
    TypeChart,
};
use firered_data::{
    battle::{typed_damage, DamageModifiers},
    damage_spread, EncounterRng, MoveData,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KickCrash {
    damage: u32,
    target_hp: u16,
    target_max_hp: u16,
    substitute: bool,
    endure: bool,
    focus_band: bool,
}

impl KickCrash {
    pub(crate) fn calculate(
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
        mods: DamageModifiers,
        actor: (&Mon, &StatStages, StatusCondition),
        target: (&Mon, &StatStages, StatusCondition),
        foresight: bool,
        screened_battlers: usize,
        helping_hand: bool,
        substitute: bool,
        endure: bool,
        weather: u8,
    ) -> Option<Self> {
        let (attacker, a_stages, a_status) = actor;
        let (defender, d_stages, d_status) = target;
        let mut marked;
        let defender =
            if foresight && matches!(mv.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
                marked = defender.clone();
                marked
                    .type_ids
                    .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
                &marked
            } else {
                defender
            };
        if chart.effectiveness(dex, mv.type_id, defender) == 0 {
            return None;
        }
        let mut base = mods.base_damage(
            attacker,
            a_stages,
            a_status,
            defender,
            d_stages,
            d_status,
            mv,
            mv.power.into(),
        );
        if screened_battlers != 0 {
            let raw = base - 2;
            let screened = if screened_battlers == 2 {
                2 * (raw / 3)
            } else {
                raw / 2
            };
            base = screened.max(u32::from(is_physical(mv))) + 2;
        }
        if helping_hand {
            base = base * 15 / 10;
        }
        let damage = typed_damage(dex, chart, attacker, defender, mv, base)
            * studio_damage_percent(attacker, defender, mv, weather)
            / 100;
        Some(Self {
            damage,
            target_hp: defender.hp,
            target_max_hp: defender.max_hp,
            substitute,
            endure,
            focus_band: defender.held_behavior() == Some("FOCUS_BAND"),
        })
    }

    pub(crate) fn roll(self, rng: &mut EncounterRng) -> u16 {
        let mut damage = damage_spread(self.damage, rng.next(16) as u8);
        let banded = self.focus_band && rng.next(100) < 10;
        if !self.substitute && (self.endure || banded) {
            damage = damage.min(u32::from(self.target_hp.saturating_sub(1)));
        }
        (damage / 2).max(1).min(u32::from(self.target_max_hp / 2)) as u16
    }
}

impl Battle {
    pub(super) fn missed_kick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
        player: bool,
        steps: &mut Vec<Step>,
    ) {
        let (actor, target, foresight, reflect, sub, endure) = if player {
            (
                (&self.player, &self.player_stages, self.player_status),
                (&self.enemy, &self.enemy_stages, self.enemy_status),
                self.enemy_foresight,
                self.enemy_reflect,
                self.enemy_sub,
                self.enemy_endure,
            )
        } else {
            (
                (&self.enemy, &self.enemy_stages, self.enemy_status),
                (&self.player, &self.player_stages, self.player_status),
                self.player_foresight,
                self.player_reflect,
                self.player_sub,
                self.player_endure,
            )
        };
        let Some(kick) = KickCrash::calculate(
            dex,
            chart,
            mv,
            self.damage_modifiers(player),
            actor,
            target,
            foresight,
            usize::from(reflect != 0),
            false,
            sub != 0,
            endure,
            self.eff_weather(),
        ) else {
            self.native_single_move_flag(8);
            return;
        };
        let name = if player {
            self.player.display_name().to_string()
        } else {
            self.foe_name()
        };
        steps.push(Step::ShowText(format!("{name} kept going and crashed!")));
        if self.live_strike_execution {
            steps.push(Step::RollKickCrash { player, kick });
        } else {
            let damage = kick.roll(&mut self.rng);
            self.apply_kick_crash(dex, player, damage, steps);
        }
    }

    pub(super) fn apply_kick_crash(
        &mut self,
        dex: &Pokedex,
        player: bool,
        damage: u16,
        steps: &mut Vec<Step>,
    ) {
        let id = usize::from(!player);
        let (mon, taken) = if player {
            (&mut self.player, &mut self.player_took_phys)
        } else {
            (&mut self.enemy, &mut self.enemy_took_phys)
        };
        let old_hp = mon.hp;
        mon.hp = old_hp.saturating_sub(damage);
        let fainted = mon.hp == 0;
        let loss = old_hp - mon.hp;
        *taken = loss;
        self.single_damage_record(id, damage, loss, Some(true));
        self.bide_feed(player, u32::from(damage));
        if fainted {
            self.faint_followup(dex, !player, steps);
        }
    }
}
