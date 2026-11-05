//! Shared resource boundaries from LaunchBattleAnimation(FALSE) and Cmd_end.
//! Each script keeps its own live task/child gates and frees its own tags.
use super::Host;
impl Host<'_> {
    pub(super) fn begin_nonmove_animation_resources(&mut self) {
        self.init_visible_battler_priorities();
        self.capture_health_priorities(0);
        self.state.backgrounds.window_registers=[0;4];
    }
    pub(super) fn end_animation_resources(&mut self) {
        self.sfx.set_bgm_volume(256);
        self.init_visible_battler_priorities();
        self.capture_health_priorities(1);
    }
    fn init_visible_battler_priorities(&mut self) {
        for b in 0..self.state.battler_count {
            let i=b as usize;let id=self.state.mon_sprites[i];
            if self.state.positions[i]!=0xff&&self.mon(self.party_mon(b)).hp!=0&&id<=64
                &&(!self.state.battler_invisible[i]||!self.sprites.slot(id).invisible) {
                let s=self.sprites.slot_mut(id);s.subpriority=[30,40,20,50][self.state.positions[i]as usize];s.priority=2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty,sprites::Slot};
    use crate::{field_tasks::FieldTasks,sfx::SfxBus};
    use firered_data::{Pokedex,Mon};
    #[test]
    fn original_160_priority_rows_keep_party_hp_position_visibility_and_freed_slots() {
        let dex=Pokedex::shared();let growth=dex.growth();let mut checked=0;
        for line in include_str!("../../../../assets/recreation-battle-pp/animation-priority-native/expected.jsonl").lines() {
            let r:serde_json::Value=serde_json::from_str(line).unwrap();
            let mut mon=Mon::new(dex,"PORYGON",50,&["TACKLE"]);mon.hp=r["hp"].as_u64().unwrap()as u16;
            let mut o=Opening::new(NativeFlags(0),[0,1,2,3],[0;4],0);o.state.battler_count=1;o.state.positions[0]=r["position"].as_u64().unwrap()as u8;
            o.state.mon_sprites[0]=0;o.state.absent[0]=r["absent"]==1;o.state.battler_invisible[0]=r["data_invisible"]==1;
            let mut slot=Slot::new(8,8,0,0,7);slot.priority=0;slot.invisible=r["sprite_invisible"]==1;slot.in_use=r["in_use"]==1;o.sprites.slots[0]=slot;
            let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&mon],enemy:vec![&mon]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.init_visible_battler_priorities();let s=h.sprites.slot(0);
            assert_eq!(s.priority,r["priority"].as_u64().unwrap()as u8,"{r}");assert_eq!(s.subpriority,r["subpriority"].as_u64().unwrap()as u8,"{r}");
            assert_eq!(s.in_use,r["in_use"]==1,"priority reset must not resurrect a freed Sprite");checked+=1;
        }
        assert_eq!(checked,160);
    }
}
