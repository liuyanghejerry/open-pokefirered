//! Runtime adapter for the original opponent replacement controller.
use super::*;
use firered_data::opponent_switch::{self as native, native as n};

pub(crate) fn native_move(dex:&Pokedex,name:&str)->native::Move {
    let Some(m)=dex.move_(name) else {return native::Move::default();};
    let id=n::move_id(name);
    let id=if id!=0 || name=="NONE" {id} else {
        (1..dex.moves_count()).find(|&i|dex.move_by_id(i).is_some_and(|x|x.name==name)).unwrap_or(0) as u16
    };
    native::Move {id,power:m.power,kind:m.type_id,effect:n::effect_id(&m.effect),
        target:m.target}
}
fn native_types(types:&[u8])->[u8;2] {
    let a=types.first().copied().unwrap_or(0);[a,types.get(1).copied().unwrap_or(a)]
}
pub(crate) fn native_party(dex:&Pokedex,m:&Mon)->native::PartyMon {
    let types=dex.species(&m.species).map(|s|s.types.iter().filter_map(|t|dex.type_id(t)).collect::<Vec<_>>()).unwrap_or_default();
    native::PartyMon {species:dex.native_species_id(&m.species).unwrap_or(0),hp:m.hp,
        types:native_types(&types),moves:std::array::from_fn(|i|m.moves.get(i).map(|(name,_)|native_move(dex,name)).unwrap_or_default())}
}
pub(crate) fn native_battler(dex:&Pokedex,m:&Mon,stages:&StatStages,status:StatusCondition)->native::Battler {
    let [hold_effect,hold_param]=n::item_effect(m.held_behavior().unwrap_or("NONE"));
    native::Battler {species:dex.native_species_id(&m.species).unwrap_or(0),types:native_types(&m.type_ids),
        ability:n::ability_id(m.ability.as_deref().unwrap_or("NONE")),hold_effect,hold_param,
        level:m.level,hp:m.hp,max_hp:m.max_hp,stats:[m.attack,m.defense,m.sp_atk,m.sp_def],
        stages:[stages.attack,stages.defense,stages.sp_atk,stages.sp_def].map(|x|(x+6)as u8),
        status1:match status {StatusCondition::None|StatusCondition::Confusion(_)=>0,StatusCondition::Sleep(t)=>u32::from(t),StatusCondition::Poison=>8,
            StatusCondition::Burn=>16,StatusCondition::Freeze=>32,StatusCondition::Paralysis=>64},
        ..native::Battler::default()}
}

impl Battle {
    /// Cmd_forcerandomswitch's trainer/single branch samples the original
    /// six slots, rejecting active, empty, egg and fainted records.
    pub(super) fn force_enemy_replacement(&mut self)->Option<usize> {
        if !self.enemy_queue.iter().any(|m|m.hp!=0&&!m.is_egg) {return None;}
        loop {
            let slot=(self.rng.next(65536)%6)as u8;
            if let Some(i)=self.enemy_queue_slots.iter().position(|&s|s==slot) {
                if self.enemy_queue[i].hp!=0&&!self.enemy_queue[i].is_egg {return Some(i);}
            }
        }
    }
    /// Selection returns a queue offset to the existing action scheduler;
    /// comparison itself always uses the original six party slots.
    pub(super) fn choose_enemy_replacement(&mut self,dex:&Pokedex)->Option<usize> {
        assert_eq!(self.enemy_queue.len(),self.enemy_queue_slots.len(),"enemy party slot ownership");
        let mut state=native::State::default();
        state.party_indexes[1]=self.enemy_slot;
        state.party[self.enemy_slot as usize]=native_party(dex,&self.enemy_party_mon());
        for (mon,&slot) in self.enemy_queue.iter().zip(&self.enemy_queue_slots) {
            state.party[slot as usize]=native_party(dex,mon);
        }
        state.battlers[0]=native_battler(dex,&self.player,&self.player_stages,self.player_status);
        state.battlers[1]=native_battler(dex,&self.enemy,&self.enemy_stages,self.enemy_status);
        for (id,foresight,charge,mud,water,flash) in [
            (0,self.player_foresight,self.player_charged,self.player_mud_sport,self.player_water_sport,self.player_flash_fire),
            (1,self.enemy_foresight,self.enemy_charged,self.enemy_mud_sport,self.enemy_water_sport,self.enemy_flash_fire)] {
            state.battlers[id].status2=if foresight {n::STATUS2_FORESIGHT}else{0};
            state.battlers[id].status3=if charge!=0 {n::STATUS3_CHARGED_UP}else{0}
                | if mud!=0 {n::STATUS3_MUDSPORT}else{0} | if water!=0 {n::STATUS3_WATERSPORT}else{0};
            state.battlers[id].flash_fire=flash;
        }
        // The shared game weather names represent native flags, not an
        // effectiveness result: FIELD_SPORT performs its own ability scan.
        state.weather=match self.weather {1=>if self.weather_permanent {5}else{1},
            2=>if self.weather_permanent {96}else{32},3=>if self.weather_permanent {24}else{8},4=>128,_=>0};
        state.side_status=[(u16::from(self.player_reflect!=0)*n::SIDE_STATUS_REFLECT)
                | (u16::from(self.player_light_screen!=0)*n::SIDE_STATUS_LIGHTSCREEN),
            (u16::from(self.enemy_reflect!=0)*n::SIDE_STATUS_REFLECT)
                | (u16::from(self.enemy_light_screen!=0)*n::SIDE_STATUS_LIGHTSCREEN)];
        state.badges=u8::from(self.badges.atk)|u8::from(self.badges.def)<<1|u8::from(self.badges.sp_atk)<<2;
        if !self.trick_allowed {state.battle_type|=n::BATTLE_TYPE_BATTLE_TOWER;}
        state.current_move=native_move(dex,self.native_current_move.as_deref().unwrap_or("NONE"));
        state.hitmarker=self.native_move_marker;
        // A completed send-out controller clears monToSwitchIntoId before
        // switch-in effects, so a later Spikes faint starts a fresh choice.
        let chosen=state.choose(&mut ||self.rng.next(65536)as u16);
        self.enemy_queue_slots.iter().position(|&slot|slot==chosen)
    }

    /// Mirror every physical recall/replacement in the stable party slot map.
    pub(super) fn install_enemy_from_queue(&mut self,offset:usize,recall:bool) {
        let packet = self.enemy_queue[offset].clone();
        self.install_enemy_switch_packet(offset, packet, recall);
    }

    pub(super) fn install_enemy_switch_packet(&mut self,offset:usize,packet:Mon,recall:bool) {
        assert_eq!(self.enemy_queue.len(),self.enemy_queue_slots.len(),"enemy party slot ownership");
        let outgoing=self.enemy_party_mon();
        let old_slot=self.enemy_slot;
        self.enemy_queue.remove(offset);
        self.enemy=packet;
        self.enemy_slot=self.enemy_queue_slots.remove(offset);
        if let Some(native) = &mut self.native_sendout {
            native.owner.state.party_indexes[1] = self.enemy_slot;
        }
        if recall {
            self.enemy_queue.push(outgoing);self.enemy_queue_slots.push(old_slot);
        } else {
            self.enemy_retired.push((old_slot,outgoing));
        }
    }

    /// Explicit fixture admission for legacy tests which build a trainer
    /// from a wild battle. Production admission is exclusively new_trainer.
    #[cfg(test)]
    pub(super) fn admit_test_enemy_bench(&mut self,mons:Vec<Mon>) {
        self.enemy_queue=mons;
        self.enemy_queue_slots=(0..6).filter(|&i|i!=self.enemy_slot).take(self.enemy_queue.len()).collect();
        assert_eq!(self.enemy_queue_slots.len(),self.enemy_queue.len());
    }
    #[cfg(test)]
    pub(super) fn admit_test_enemy(&mut self,mon:Mon) {
        let slot=(0..6).find(|&i|i!=self.enemy_slot&&!self.enemy_queue_slots.contains(&i)
            &&!self.enemy_retired.iter().any(|(retired,_)|*retired==i)).unwrap();
        self.enemy_queue.push(mon);self.enemy_queue_slots.push(slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_move_adapter_matches_all_original_move_records() {
        let dex=Pokedex::shared();
        let catalog:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/opponent_switch_native/catalog.json")).unwrap();
        for (name,row) in catalog["moves"].as_object().unwrap() {
            let expected:Vec<u16>=row.as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u16).collect();
            let m=native_move(dex,name);
            assert_eq!([m.id,m.power as u16,m.kind as u16,m.effect as u16,m.target as u16].as_slice(),expected,"{name}");
        }
    }
}
