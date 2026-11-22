//! Native damage commands; the multiplier belongs after CalculateBaseDamage.
use super::{
    abilities, crit_rolls, crit_stage, DoubleBattle, Hit, LiveDoubleStrike, Pokedex,
    PreparedDoubleStrike,
};
use crate::battle::opponent_switch::native_move;

impl DoubleBattle {
    pub(super) fn pursuit_critical(&mut self, p: &Hit) -> bool {
        let (side, slot) = p.target();
        if abilities::crit_immune(self.battler(side, slot).mon.ability.as_deref()) {
            return false;
        }
        let b = self.battler(p.action.side, p.action.slot);
        let held = match b.mon.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if b.mon.species == "CHANSEY" => 2,
            Some("STICK") if b.mon.species == "FARFETCHD" => 2,
            _ => 0,
        };
        let stage = crit_stage(b.focus_energy, false)
            .saturating_add(held)
            .min(4);
        crit_rolls(stage, self.rng.next(65536))
    }

    pub(super) fn pursuit_base(&self, dex: &Pokedex, p: &mut Hit) {
        // This existing native snapshot includes current species, original
        // IDs, stages, held effects, all four abilities, screens and badges.
        let mut s = self.opponent_switch_state(dex, 0);
        s.current_move = native_move(dex, "PURSUIT");
        s.target = p.target_id() as u8;
        s.critical_multiplier = if p.critical { 2 } else { 1 };
        s.damage_multiplier = 2;
        s.damage = s
            .base_damage(p.actor(), p.target_id())
            .wrapping_mul(i32::from(s.critical_multiplier))
            .wrapping_mul(2);
        if s.battlers[p.actor()].helping_hand {
            s.damage = s.damage.wrapping_mul(15) / 10;
        }
        s.result_flags = p.flags;
        p.base = Some(s);
    }

    pub(super) fn pursuit_type(&mut self, p: &mut Hit) {
        let (actor, target) = (p.actor(), p.target_id());
        let s = p.base.as_mut().unwrap();
        s.script_type_calc(actor, target);
        p.flags = s.result_flags;
        p.damage = s.damage;
        if p.flags & 1 != 0 {
            self.native_clear_incoming(p.target());
        }
    }

    pub(super) fn pursuit_adjust(&mut self, p: &mut Hit) {
        let percent = 100 - self.rng.next(16) as i32;
        if p.damage != 0 {
            p.damage = p.damage.wrapping_mul(percent) / 100;
            if p.damage == 0 {
                p.damage = 1;
            }
        }
        let (side, slot) = p.target();
        let band = self.battler(side, slot).mon.held_behavior() == Some("FOCUS_BAND");
        // SpecialStatuses are cleared at ActionFinished, not between the
        // two Pursuit calls. A successful first band roll remains set.
        if band && self.rng.next(100) < 10 {
            p.banded = true;
        }
        let target = self.battler(side, slot);
        if target.sub_hp == 0
            && (target.endured || p.banded)
            && i32::from(target.mon.hp) <= p.damage
        {
            p.damage = i32::from(target.mon.hp) - 1;
            p.flags |= if target.endured { 0x40 } else { 0x80 };
        }
    }

    pub(super) fn pursuit_prepared(&self, dex: &Pokedex, p: &Hit) -> PreparedDoubleStrike {
        let mv = dex.move_("PURSUIT").expect("native Pursuit").clone();
        let (side, slot) = p.target();
        PreparedDoubleStrike {
            action: p.action.clone(),
            mv: mv.clone(),
            mv_use: mv,
            foe_side: side,
            target_slot: slot,
            dmg: p.damage as u32,
            eff: if p.flags & 8 != 0 {
                0
            } else if p.flags & 2 != 0 {
                20
            } else if p.flags & 4 != 0 {
                5
            } else {
                10
            },
            fixed_damage: None,
            actor_name: self
                .battler(p.action.side, p.action.slot)
                .mon
                .display_name()
                .into(),
            def_name: self.battler(side, slot).mon.display_name().into(),
            broken_screen: None,
            ohko_result: None,
            ohko_effectiveness: None,
            focus_banded: p.banded,
            critical: p.critical && p.affected(),
        }
    }

    pub(super) fn pursuit_result_strings(&self, p: &mut Hit) -> Vec<String> {
        let (side, slot) = p.target();
        let name = self.prefixed_battler_name(side, slot);
        if p.flags & 1 != 0 {
            return vec![format!("{name} avoided\ndamage with WONDER GUARD!")];
        }
        if p.flags & 8 != 0 {
            return vec![format!("It doesn't affect\n{name}…")];
        }
        let mut out = Vec::new();
        if p.flags & 0x40 != 0 {
            out.push(format!("{name} ENDURED\nthe hit!"));
            if p.flags != 0x40 {
                p.flags &= !0xc0;
            }
        } else if p.flags & 0x80 != 0 {
            let item = self
                .battler(side, slot)
                .mon
                .held_item
                .as_deref()
                .unwrap_or("FOCUS_BAND");
            let label = firered_data::ItemDb::shared().display_name(item);
            out.push(format!("{name} hung on\nusing its {label}!"));
            p.flags &= !0xc0;
        }
        if p.flags & 0x20 != 0 {
            out.push("But it failed!".into());
        } else if p.flags & 2 != 0 {
            out.push("It's super effective!".into());
        } else if p.flags & 4 != 0 {
            out.push("It's not very effective…".into());
        }
        out
    }

    pub(in crate::double_battle) fn pursuit_damage_results(&self, page: &mut LiveDoubleStrike) {
        if let Some(p) = page.pursuit.as_mut() {
            page.committed.as_mut().unwrap().results = self.pursuit_result_strings(p);
        }
    }
}
