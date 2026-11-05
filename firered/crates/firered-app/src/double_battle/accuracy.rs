//! Accuracy for double battles.

use super::*;

impl DoubleBattle {

    /// Both native scripts check substitute before ACC_CURR_MOVE. Their
    /// Normal-type, 100-accuracy calculation is shared with the singles port.
    pub(super) fn normal_status_target_lands(&mut self,action:&Action,mv:&MoveData,side:Side,slot:usize)->bool {
        let defender=self.battler(side,slot);
        if defender.sub_hp>0 {self.native_but_it_failed();return false;}
        if defender.protected && mv.protect_affected {
            let name=defender.mon.display_name().to_string();
            self.native_accuracy_missed((side,slot),1);self.messages.push(format!("{name}\nprotected itself!"));return false;
        }
        if self.sure_hit(action,side,slot) {return true;}
        if defender.semi_move().is_some() {
            let actor=self.battler(action.side,action.slot).mon.display_name().to_string();
            self.native_accuracy_missed((side,slot),0x21);self.messages.push(format!("{actor}'s\nattack missed!"));return false;
        }
        let actor=self.battler(action.side,action.slot);
        let chance=firered_data::battle::normal_status_accuracy(&actor.mon,actor.stages.accuracy,
            &defender.mon,defender.stages.evasion,defender.foresight,self.eff_weather());
        let name=actor.mon.display_name().to_string();
        if !move_hits(chance,self.rng.next(100)) {
            self.native_accuracy_missed((side,slot),0x21);self.messages.push(format!("{name}'s\nattack missed!"));return false;
        }
        true
    }

    pub(super) fn sure_hit(&self,action:&Action,target_side:Side,target:usize)->bool {
        let marked=self.battler(target_side,target);
        marked.always_hit>0 && marked.sure_hit_by==Some((action.side,action.slot))
    }
}
