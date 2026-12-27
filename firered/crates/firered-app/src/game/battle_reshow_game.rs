//! Battle callbacks while the live learning prompt owns CB1, and the native
//! single/double Summary return. EXP and move writes retain their own owners.
use super::*;
use crate::battle_reshow::{Reshow,Video,VBlank};
pub(super) struct Return{pub owner:Reshow,pub video:Video,pub returned_to_battle:bool,who:usize,slot:Option<usize>,pub callbacks:u64}
impl FireRedGame{
    pub(super) fn begin_native_battle_summary_return(&mut self,who:usize,slot:Option<usize>)->bool{
        let mut saved=Box::new(Return{owner:Reshow::default(),video:Video::default(),returned_to_battle:false,who,slot,callbacks:0});
        if let Some(battle)=self.battle.as_mut() {
            if !battle.native_reshow_supported(){return false;}
            battle.native_reshow_begin(&mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx).expect("native Reshow actual begin resources");
        } else if let Some(battle)=self.double_battle.as_mut() {
            battle.learning_reshow_begin(&mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx,
                &self.pokedex.growth(),&self.dex_seen,&self.dex_caught).expect("native double Reshow resources");
        } else {return false;}
        self.menu=None;self.notice=None;self.dialogue=None;self.native_battle_reshow=Some(saved);true
    }
    pub(super) fn tick_native_battle_reshow(&mut self,input:&InputState){
        let mut saved=self.native_battle_reshow.take().expect("actual Reshow callback owner");saved.callbacks=saved.callbacks.wrapping_add(1);
        if !saved.returned_to_battle{
            saved.returned_to_battle=if let Some(battle)=self.battle.as_mut() {
                battle.native_reshow_callback(&mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx).expect("native Reshow actual loader resources")
            } else {
                self.double_battle.as_mut().expect("Reshow retained battle").learning_reshow_callback(
                    &mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx,
                    &self.pokedex.growth(),&self.dex_seen,&self.dex_caught).expect("native double Reshow loader resources")
            };
            // case20 changes callback2 but does not recurse into BattleMainCB2.
            self.native_battle_reshow=Some(saved);return;
        }
        // Cmd_yesnoboxlearnmove state3 checks OLD active in CB1. The hardware
        // fade is cleared by TransferPlttBuffer at the actual update-start VB.
        let active=self.battle.as_ref().map_or_else(
            ||self.double_battle.as_ref().unwrap().learning_summary_palette_active(),
            |b|b.native_reshow_fade_active());
        if !active{
            self.apply_live_battle_summary_answer(saved.who,saved.slot);
        }else{self.native_battle_reshow=Some(saved);}
        self.run_learning_battle_cb2(input);
    }
    /// Learning text/choices retain BattleMainCB2. Summary and its loader
    /// replace it, so only the currently selected battle callback runs here.
    pub(super) fn run_learning_battle_cb2(&mut self,input:&InputState){
        if !self.native_learning_battle_vblank_allowed(){return;}
        if let Some(b)=self.battle.as_mut(){
            b.rng=self.rng.clone();
            b.native_menu_battle_cb2(input,&mut self.native_field_tasks,&mut self.sfx,
                &self.pokedex.growth(),&self.dex_seen,&self.dex_caught,self.native_battle_learn.as_deref_mut());
            self.rng=b.rng.clone();
        }else if let Some(db)=self.double_battle.as_mut(){
            db.rng=self.rng.clone();
            self.run_double_battle_cb2(input);
        }
    }
    pub(super) fn native_learning_battle_vblank_allowed(&self)->bool{
        if let Some(saved)=&self.native_battle_reshow{return saved.video.vblank==VBlank::Battle;}
        // Existing Summary is a separate actual selected callback. Do not
        // publish/advance the dormant Battle resource view underneath it.
        !(self.battle_move_learning&&self.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Summary))
    }
    pub(super) fn draw_native_battle_reshow(&self,fb:&mut FrameBuffer)->bool{
        if self.native_battle_reshow.is_none(){return false;}
        if let Some(battle)=self.battle.as_ref(){battle.native_reshow_draw(fb);}
        else{self.double_battle.as_ref().expect("visible Reshow retained battle").learning_reshow_draw(fb);}
        true
    }
}
