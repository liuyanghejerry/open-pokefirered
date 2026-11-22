//! Current single Battle adapter. The raw native leaf accepts all true native
//! inputs. Current host producer limits are explicitly documented in README.
use super::*;
impl Battle {
    fn pp_battlers(&self)->[native_pp::Battler;2] {
        [native_pp::Battler{pressure:self.player.ability.as_deref()==Some("PRESSURE"),side:0},
         native_pp::Battler{pressure:self.enemy.ability.as_deref()==Some("PRESSURE"),side:1}]
    }
    fn pp_slot_permanent(&self,player:bool,slot:usize,name:&str)->bool {
        // Actual native MOVE_IS_PERMANENT uses TRANSFORMED/mimickedMoves.
        // This host represents Transform explicitly and copied Mimic slots
        // by differing saved move identity. Raw mimickedMoves remains open.
        if !player{return !self.enemy_transformed;}
        !self.player_moves_are_transformed()&&self.party.first().and_then(|m|m.moves.get(slot)).is_some_and(|(saved,_)|saved==name)
    }
    fn apply_pp_value(&mut self,player:bool,slot:usize,name:&str,remaining:u8,write_party:bool) {
        let active=if player{&mut self.player}else{&mut self.enemy};
        active.moves[slot].1=remaining;
        if player&&write_party {
            // Permanent original controller copies the new active byte, not
            // another subtraction from a stale saved PP value.
            if let Some((saved,pp))=self.party.first_mut().and_then(|m|m.moves.get_mut(slot)) {
                if saved==name{*pp=remaining;}
            }
        }
    }
    pub(super) fn reduce_pp_command(&mut self,player:bool,name:&str,move_target:u8,suppressed:bool) {
        let actor=usize::from(!player);let battlers=self.pp_battlers();
        let target=if move_target==0x10{actor}else{actor^1};
        let active=if player{&self.player}else{&self.enemy};
        let Some(slot)=active.moves.iter().position(|(n,_)|n==name)else{return;};
        let pp=active.moves[slot].1;let permanent=self.pp_slot_permanent(player,slot,name);
        let result=native_pp::command(native_pp::Request{battlers:&battlers,attacker:actor,target,move_target,
            slot:slot as u8,pp,permanent,ignore_pressure:false,
            hit_marker:if suppressed{native_pp::NO_PP}else{0},controller_exec:0,not_first_strike:false});
        self.apply_pp_value(player,slot,name,result.pp,result.write_party);
    }
    pub(super) fn reduce_pp_at(&mut self,player:bool,slot:usize,target:usize,move_target:u8,marker:u32,ignore_pressure:bool,not_first_strike:bool)->Option<native_pp::Result> {
        let active=if player{&self.player}else{&self.enemy};
        let (name,pp)=active.moves.get(slot)?;let name=name.clone();let pp=*pp;
        let permanent=self.pp_slot_permanent(player,slot,&name);let battlers=self.pp_battlers();
        let result=native_pp::command(native_pp::Request{battlers:&battlers,attacker:usize::from(!player),target,move_target,slot:slot as u8,pp,permanent,ignore_pressure,hit_marker:marker,controller_exec:0,not_first_strike});
        self.apply_pp_value(player,slot,&name,result.pp,result.write_party);Some(result)
    }
    /// PressurePPLose and PressurePPLoseOnUsingImprison charge the named
    /// move's slot separately from the current action's ppreduce command.
    pub(super) fn lose_named_move_pp_to_pressure(&mut self,source_player:bool,holder_player:bool,move_name:&str) {
        let source=if source_player{&self.player}else{&self.enemy};
        if source.ability.as_deref()!=Some("PRESSURE"){return;}
        let holder=if holder_player{&self.player}else{&self.enemy};
        let Some(slot)=holder.moves.iter().position(|(name,_)|name==move_name)else{return;};
        let remaining=holder.moves[slot].1.saturating_sub(1);
        let permanent=self.pp_slot_permanent(holder_player,slot,move_name);
        self.apply_pp_value(holder_player,slot,move_name,remaining,permanent);
    }
    pub(super) fn reduce_perish_pressure(&mut self,player:bool) {
        let actor=usize::from(!player);let battlers=self.pp_battlers();
        let active=if player{&self.player}else{&self.enemy};
        let Some(slot)=active.moves.iter().position(|(n,_)|n=="PERISH_SONG")else{return;};
        let pp=active.moves[slot].1;let permanent=self.pp_slot_permanent(player,slot,"PERISH_SONG");
        let result=native_pp::perish_pressure(&battlers,actor,true,pp,permanent);
        self.apply_pp_value(player,slot,"PERISH_SONG",result.pp,result.write_party);
    }
}
