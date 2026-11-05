//! CalculateBaseDamage and AI_CalcDmg for the replacement controller.
//! No random damage roll: the original AI does not execute that opcode.
use super::*;

impl State {
    /// ABILITYEFFECT_FIELD_SPORT scans all battler records, including HP0 and
    /// absent ones; CHECK_ON_FIELD is a different service with different rules.
    fn field_effect(&mut self, ability:u8, sport:u32) -> bool {
        if self.battle_type & BATTLE_TYPE_SAFARI != 0 {return false;}
        self.last_ability=if sport == STATUS3_MUDSPORT {253}
            else if sport == STATUS3_WATERSPORT {254} else {self.battlers[0].ability};
        if self.battle_type & (BATTLE_TYPE_GHOST | BATTLE_TYPE_GHOST_UNVEILED) == BATTLE_TYPE_GHOST
            && matches!(self.last_ability,ABILITY_INTIMIDATE | ABILITY_TRACE) {return false;}
        let mut found=false;
        for mon in self.battlers.iter().take(self.battlers_count as usize) {
            if sport != 0 {
                if mon.status3 & sport != 0 {found=true;}
            } else if mon.ability == ability {self.last_ability=ability;found=true;}
        }
        found
    }
    fn stat_badge(&self, mask:u8, battler:usize) -> bool {
        self.battle_type & (BATTLE_TYPE_LINK | BATTLE_TYPE_EREADER_TRAINER) == 0
            && self.badges & mask != 0 && self.positions[battler] & 1 == 0
    }

    pub(super) fn ai_damage(&mut self, attacker:usize, defender:usize) {
        // AI_CalcDmg intentionally reads current_move, never the candidate move.
        self.damage=self.base_damage(attacker,defender);
        self.dynamic_power=0;
        self.damage=self.damage.wrapping_mul(i32::from(self.critical_multiplier))
            .wrapping_mul(i32::from(self.damage_multiplier));
        if self.battlers[attacker].status3 & STATUS3_CHARGED_UP != 0
            && self.current_move.kind == TYPE_ELECTRIC {self.damage=self.damage.wrapping_mul(2);}
        if self.battlers[attacker].helping_hand {self.damage=self.damage.wrapping_mul(15)/10;}
    }

    pub fn base_damage(&mut self, attacker:usize, defender:usize) -> i32 {
        let a=self.battlers[attacker].clone();let d=self.battlers[defender].clone();
        let mv=self.current_move;
        self.move_power=if self.dynamic_power == 0 {u16::from(mv.power)} else {self.dynamic_power};
        let kind=if self.dynamic_type == 0 {mv.kind} else {self.dynamic_type & 63};
        let [mut attack,_,mut spatk,_]=a.stats;
        let [_,mut defense,_,mut spdef]=d.stats;
        let scaled=|value:u16,n:u32,den:u32| (u32::from(value)*n/den) as u16;
        if matches!(a.ability,ABILITY_HUGE_POWER | ABILITY_PURE_POWER) {attack=attack.wrapping_mul(2);}
        if self.stat_badge(1,attacker) {attack=scaled(attack,110,100);}
        if self.stat_badge(2,defender) {defense=scaled(defense,110,100);}
        if self.stat_badge(4,attacker) {spatk=scaled(spatk,110,100);}
        if self.stat_badge(4,defender) {spdef=scaled(spdef,110,100);}
        for &[effect,item_type] in &HOLD_EFFECT_TO_TYPE {
            if a.hold_effect == effect && kind == item_type {
                if kind < TYPE_MYSTERY {attack=scaled(attack,100+u32::from(a.hold_param),100);}
                else {spatk=scaled(spatk,100+u32::from(a.hold_param),100);}
                break;
            }
        }
        if a.hold_effect == HOLD_EFFECT_CHOICE_BAND {attack=scaled(attack,150,100);}
        if self.battle_type & BATTLE_TYPE_BATTLE_TOWER == 0 {
            if a.hold_effect == HOLD_EFFECT_SOUL_DEW && matches!(a.species,SPECIES_LATIAS | SPECIES_LATIOS) {spatk=scaled(spatk,150,100);}
            if d.hold_effect == HOLD_EFFECT_SOUL_DEW && matches!(d.species,SPECIES_LATIAS | SPECIES_LATIOS) {spdef=scaled(spdef,150,100);}
        }
        if a.hold_effect == HOLD_EFFECT_DEEP_SEA_TOOTH && a.species == SPECIES_CLAMPERL {spatk=spatk.wrapping_mul(2);}
        if d.hold_effect == HOLD_EFFECT_DEEP_SEA_SCALE && d.species == SPECIES_CLAMPERL {spdef=spdef.wrapping_mul(2);}
        if a.hold_effect == HOLD_EFFECT_LIGHT_BALL && a.species == SPECIES_PIKACHU {spatk=spatk.wrapping_mul(2);}
        if d.hold_effect == HOLD_EFFECT_METAL_POWDER && d.species == SPECIES_DITTO {defense=defense.wrapping_mul(2);}
        if a.hold_effect == HOLD_EFFECT_THICK_CLUB && matches!(a.species,SPECIES_CUBONE | SPECIES_MAROWAK) {attack=attack.wrapping_mul(2);}
        if d.ability == ABILITY_THICK_FAT && matches!(kind,TYPE_FIRE | TYPE_ICE) {spatk/=2;}
        if a.ability == ABILITY_HUSTLE {attack=scaled(attack,150,100);}
        if a.ability == ABILITY_PLUS && self.field_effect(ABILITY_MINUS,0) {spatk=scaled(spatk,150,100);}
        if a.ability == ABILITY_MINUS && self.field_effect(ABILITY_PLUS,0) {spatk=scaled(spatk,150,100);}
        if a.ability == ABILITY_GUTS && a.status1 != 0 {attack=scaled(attack,150,100);}
        if d.ability == ABILITY_MARVEL_SCALE && d.status1 != 0 {defense=scaled(defense,150,100);}
        if kind == TYPE_ELECTRIC && self.field_effect(0,STATUS3_MUDSPORT) {self.move_power/=2;}
        if kind == TYPE_FIRE && self.field_effect(0,STATUS3_WATERSPORT) {self.move_power/=2;}
        if matches!((kind,a.ability),(TYPE_GRASS,ABILITY_OVERGROW) | (TYPE_FIRE,ABILITY_BLAZE)
            | (TYPE_WATER,ABILITY_TORRENT) | (TYPE_BUG,ABILITY_SWARM)) && a.hp <= a.max_hp/3 {
            self.move_power=scaled(self.move_power,150,100);
        }
        if mv.effect == EFFECT_EXPLOSION {defense/=2;}

        let double_targets=self.double() && (0..4).filter(|&i|
            self.positions[i]&1 == self.positions[self.target as usize]&1 && self.absent&(1<<i)==0).count()==2;
        let crit=self.critical_multiplier==2;
        let side=self.side_status[(self.positions[defender]&1) as usize];
        let mut damage=0i32;
        if kind < TYPE_MYSTERY {
            damage=formula(attack,defense,a.stages[0],d.stages[1],self.move_power,a.level,crit);
            if a.status1 & STATUS1_BURN != 0 && a.ability != ABILITY_GUTS {damage/=2;}
            if side & SIDE_STATUS_REFLECT != 0 && self.critical_multiplier==1 {
                damage=if double_targets {2*(damage/3)} else {damage/2};
            }
            if double_targets && mv.target == MOVE_TARGET_BOTH {damage/=2;}
            if damage==0 {damage=1;}
        }
        if kind > TYPE_MYSTERY {
            damage=formula(spatk,spdef,a.stages[2],d.stages[3],self.move_power,a.level,crit);
            if side & SIDE_STATUS_LIGHTSCREEN != 0 && self.critical_multiplier==1 {
                damage=if double_targets {2*(damage/3)} else {damage/2};
            }
            if double_targets && mv.target == MOVE_TARGET_BOTH {damage/=2;}
            if !self.field_effect(ABILITY_CLOUD_NINE,0) && !self.field_effect(ABILITY_AIR_LOCK,0) {
                if self.weather & B_WEATHER_RAIN_TEMPORARY != 0 {
                    if kind==TYPE_FIRE {damage/=2;}
                    if kind==TYPE_WATER {damage=damage.wrapping_mul(15)/10;}
                }
                if self.weather & (B_WEATHER_RAIN | B_WEATHER_SANDSTORM | B_WEATHER_HAIL_TEMPORARY) != 0
                    && mv.id==MOVE_SOLAR_BEAM {damage/=2;}
                if self.weather & B_WEATHER_SUN != 0 {
                    if kind==TYPE_FIRE {damage=damage.wrapping_mul(15)/10;}
                    if kind==TYPE_WATER {damage/=2;}
                }
            }
            if a.flash_fire && kind==TYPE_FIRE {damage=damage.wrapping_mul(15)/10;}
        }
        damage.wrapping_add(2)
    }
}

fn formula(attack:u16,defense:u16,atk_stage:u8,def_stage:u8,power:u16,level:u8,crit:bool) -> i32 {
    const RATIOS:[(i32,i32);13]=[(10,40),(10,35),(10,30),(10,25),(10,20),(10,15),
        (10,10),(15,10),(20,10),(25,10),(30,10),(35,10),(40,10)];
    let stage=|value:u16,index:u8| {let(n,d)=RATIOS[index as usize];i32::from(value)*n/d};
    let atk=if crit && atk_stage<=6 {i32::from(attack)} else {stage(attack,atk_stage)};
    let def=if crit && def_stage>=6 {i32::from(defense)} else {stage(defense,def_stage)};
    atk.wrapping_mul(i32::from(power)).wrapping_mul(2*i32::from(level)/5+2)
        .checked_div(def).unwrap_or(0)/50
}
