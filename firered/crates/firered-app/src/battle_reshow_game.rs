//! Actual current learning Summary return hook. Upstream EXP/lesson text still
//! uses its existing owner; this checkpoint does not claim complete MoveEnd.
use super::*;
use crate::battle_reshow::{Reshow,Video,VBlank};
pub(super) struct Return{pub owner:Reshow,pub video:Video,pub returned_to_battle:bool,who:usize,slot:Option<usize>,pub callbacks:u64}
impl FireRedGame{
    pub(super) fn begin_native_battle_summary_return(&mut self,who:usize,slot:Option<usize>)->bool{
        let Some(battle)=self.battle.as_mut().filter(|b|b.native_reshow_supported())else{return false;};
        let mut saved=Return{owner:Reshow::default(),video:Video::default(),returned_to_battle:false,who,slot,callbacks:0};
        battle.native_reshow_begin(&mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx).expect("native Reshow actual begin resources");
        self.menu=None;self.notice=None;self.dialogue=None;self.native_battle_reshow=Some(saved);true
    }
    pub(super) fn tick_native_battle_reshow(&mut self,input:&InputState){
        let mut saved=self.native_battle_reshow.take().expect("actual Reshow callback owner");saved.callbacks=saved.callbacks.wrapping_add(1);
        if !saved.returned_to_battle{
            saved.returned_to_battle=self.battle.as_mut().expect("Reshow retained Battle").native_reshow_callback(&mut saved.owner,&mut saved.video,&mut self.native_field_tasks,&mut self.sfx).expect("native Reshow actual loader resources");
            // case20 changes callback2 but does not recurse into BattleMainCB2.
            self.native_battle_reshow=Some(saved);return;
        }
        // Cmd_yesnoboxlearnmove state3 checks OLD active in CB1. The hardware
        // fade is cleared by TransferPlttBuffer at the actual update-start VB.
        if !self.battle.as_ref().unwrap().native_reshow_fade_active(){
            self.apply_live_battle_summary_answer(saved.who,saved.slot);
        }else{self.native_battle_reshow=Some(saved);}
        self.native_reshow_battle_cb2(input);
    }
    fn native_reshow_battle_cb2(&mut self,input:&InputState){
        let b=self.battle.as_mut().expect("BattleMain return retained Battle");
        b.native_sendout_sprite_tail(&mut self.native_field_tasks,&mut self.sfx,firered_data::Growth::shared(),&self.dex_seen,&self.dex_caught);
        for req in b.take_sfx_requests(){self.sfx.request(req);}
        b.native_text_printer(input,self.sfx.native_se_playing());
        for sound in b.take_native_text_audio(){match sound{
            crate::mail_message::Sound::Bgm(id)=>{self.sfx.bgm(id);},crate::mail_message::Sound::Se(id)=>{self.sfx.play(id);},
            crate::mail_message::Sound::PauseMusic=>{self.sfx.pause_bgm();},crate::mail_message::Sound::ResumeMusic=>{self.sfx.resume_bgm();},
        }}
        b.native_sendout_palette_tail();
        let mut id=self.native_field_tasks.pool.first_active();
        while id<crate::native_tasks::CAPACITY as u8{
            let index=usize::from(id);if self.native_field_tasks.pool.slots[index].active{match self.native_field_tasks.pool.slots[index].function{
                crate::field_tasks::Function::Battle(function)=>b.native_sendout_task(id,function,&mut self.native_field_tasks,&mut self.sfx,firered_data::Growth::shared(),&self.dex_seen,&self.dex_caught),
                crate::field_tasks::Function::Dummy=>{},_=>unreachable!("field task reached actual Reshow BattleMainCB2"),
            }}id=self.native_field_tasks.pool.slots[index].next;
        }b.native_sendout_record_task_tail(&self.native_field_tasks);
    }
    pub(super) fn native_learning_battle_vblank_allowed(&self)->bool{
        if let Some(saved)=&self.native_battle_reshow{return saved.video.vblank==VBlank::Battle;}
        // Existing Summary is a separate actual selected callback. Do not
        // publish/advance the dormant Battle resource view underneath it.
        !(self.battle_move_learning&&self.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Summary))
    }
    pub(super) fn draw_native_battle_reshow(&self,fb:&mut FrameBuffer)->bool{
        if self.native_battle_reshow.is_none(){return false;}
        self.battle.as_ref().expect("visible Reshow retained Battle").native_reshow_draw(fb);true
    }
}
