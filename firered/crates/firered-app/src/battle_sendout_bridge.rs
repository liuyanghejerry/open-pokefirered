//! Install as battle.rs child module: private actual Battle data is borrowed,
//! no cloned Battle, copied task pool, runtime setter, or aggregate endpoint.
use super::*;
use crate::{battle_sendout as sendout,field_tasks::FieldTasks,sfx::SfxBus};
use firered_data::Growth;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Stage {SeedPending,PrintGo,WaitGo,WaitSendout,Done}
pub(super) struct NativeSendout {
    pub owner:sendout::Opening,pub stage:Stage,pub task_tail_pending:bool,
    /// Diagnostic only: actual CB2 RunTasks calls, never a completion input.
    pub task_passes:u64,
}
impl Battle {
    /// Ordinary/FRLG legendary single is the first concrete host batch.
    /// Existing trainer/double/Safari/tutorial/roamer paths keep their current owners.
    pub(crate) fn enable_native_single_sendout(&mut self,raw_flags:u32) {
        let icons=self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared());
        let graphics_supported=|mon:&Mon|!matches!(icons.graphics_source(mon.species_data()),"DEOXYS"|"CASTFORM"|"UNOWN");
        self.native_sendout_enabled=!self.is_trainer&&!self.safari&&!self.old_man&&self.pokedude.is_none()
            &&self.loss_multistring==0&&raw_flags&(1|2|0x200|0x400|0x800|0x8000|0x10000)==0
            &&graphics_supported(&self.player)&&graphics_supported(&self.enemy);
        self.native_sendout_flags=raw_flags;
    }
    pub(super) fn request_native_single_sendout(&mut self) {
        assert!(self.native_sendout_enabled&&self.native_sendout.is_none());
        // Unused flank indexes are native zero-initialized, not invented1.
        let mut owner=sendout::Opening::new(sendout::NativeFlags(self.native_sendout_flags),[0,1,2,3],[0;4],u8::from(self.player_female));
        owner.state.terrain=self.terrain;
        owner.state.icons=self.studio_icons.clone();
        self.native_sendout=Some(NativeSendout{owner,stage:Stage::SeedPending,task_tail_pending:false,task_passes:0});
    }
    fn sendout_host<'a>(&'a mut self,tasks:&'a mut FieldTasks,sfx:&'a mut SfxBus,
        growth:&'a Growth,seen:&'a [String],caught:&'a [String])->Option<sendout::Host<'a>> {
        let native=self.native_sendout.as_mut()?;
        let player=std::iter::once(&self.player).chain(self.party.iter().skip(1)).collect();
        let enemy=std::iter::once(&self.enemy).chain(self.enemy_queue.iter()).collect();
        Some(sendout::Host{state:&mut native.owner.state,sprites:&mut native.owner.sprites,
            palettes:&mut native.owner.palettes,tasks,sfx,mons:sendout::LiveParty{player,enemy},growth,
            dex_seen:seen,dex_caught:caught})
    }
    /// Call instead of legacy update_main_callback only while this director
    /// owns Intro. New input is ignored during automatic Go/sendout waits.
    pub(crate) fn native_sendout_main(&mut self,tasks:&mut FieldTasks,sfx:&mut SfxBus,
        growth:&Growth,seen:&[String],caught:&[String])->bool {
        let Some(stage)=self.native_sendout.as_ref().map(|n|n.stage)else{return false;};
        if stage==Stage::Done{return false;}
        self.tick_hp_scroll();
        match stage {
            Stage::SeedPending=>{}, // Seed is a CB2 resource handoff, see below.
            Stage::PrintGo=>{
                let flags=self.native_sendout.as_ref().unwrap().owner.state.flags.0;
                let original=crate::battle_text::intro_player_single(flags,self.player.display_name());
                self.message=original.display.split('\n').map(str::to_owned).collect();
                let mut next=crate::battle_text::Message::from_raw(1,original.raw,self.native_text_policy());
                if let Some(previous)=&self.native_text{next.reuse_window(previous);}
                self.native_text=Some(next);self.typing=true;
                let native=self.native_sendout.as_mut().unwrap();
                // PrepareStringBattle marks this same battler exec bit. The
                // actual printer controller, not a duration, will clear it.
                native.owner.state.exec_mask|=1;native.owner.state.completed_mask&=!1;
                native.owner.state.controllers[0]=sendout::Controller::WaitTextPrinter;
                native.stage=Stage::WaitGo;
            }
            Stage::WaitGo=>{
                if self.native_sendout.as_ref().unwrap().owner.state.exec_mask==0
                    &&self.native_text.as_ref().is_some_and(|text|text.complete()) {
                    let owner=&mut self.native_sendout.as_mut().unwrap().owner;
                    owner.state.exec_mask|=1;owner.state.completed_mask&=!1;
                    self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().command_intro_throw(0,sendout::Kind::Player);
                    self.native_sendout.as_mut().unwrap().stage=Stage::WaitSendout;
                }
            }
            Stage::WaitSendout=>{
                if self.native_sendout.as_ref().unwrap().owner.state.exec_mask==0 {
                    self.native_sendout.as_mut().unwrap().stage=Stage::Done;
                    self.native_text=None;self.bounce_t=Some(0);
                    // Existing abilities/weather/event path is preserved. Its
                    // full pre-first-turn original owner is a separate gap.
                    self.open_action_menu_or_abilities();
                }
            }
            Stage::Done=>unreachable!(),
        }
        // BattleMainCB1: director first, actual battler controllers after it.
        self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().run_controllers();
        // PlayerHandlePrintString registers CompleteOnInactiveTextPrinter2;
        // the newly installed controller is not called again in that CB1.
        if stage!=Stage::PrintGo {
            if let Some(text)=&mut self.native_text {
                text.controller();
                let native=self.native_sendout.as_mut().unwrap();
                if native.owner.state.controllers[0]==sendout::Controller::WaitTextPrinter&&text.complete() {
                    native.owner.state.exec_mask&=!1;native.owner.state.completed_mask|=1;
                    native.owner.state.controllers[0]=sendout::Controller::RunCommand;
                }
            }
        }
        true
    }
    pub(crate) fn native_sendout_sprite_tail(&mut self,tasks:&mut FieldTasks,sfx:&mut SfxBus,
        growth:&Growth,seen:&[String],caught:&[String]) {
        let Some(stage)=self.native_sendout.as_ref().map(|n|n.stage)else{return;};
        if stage==Stage::SeedPending {
            self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().seed_post_greeting_single();
            self.native_sendout.as_mut().unwrap().stage=Stage::PrintGo;
        }
        let state=&mut self.native_sendout.as_mut().unwrap().owner.state;
        let transform=[if self.player_transformed{state.species_id(self.player.species_data())}else{0},if self.enemy_transformed{state.species_id(self.enemy.species_data())}else{0},0,0];
        let behind=[self.shown_substitute(true),self.shown_substitute(false),false,false];
        let native=&mut self.native_sendout.as_mut().unwrap().owner;
        native.state.transform_species=transform;native.state.behind_substitute=behind;native.state.battle_animation_active=self.move_anim.is_some();
        self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().cb2_sprites_and_oam();
    }
    pub(crate) fn native_sendout_palette_tail(&mut self) {
        if let Some(native)=&mut self.native_sendout{native.owner.palettes.update();}
    }
    pub(crate) fn native_sendout_task(&mut self,id:u8,function:sendout::TaskFunction,
        tasks:&mut FieldTasks,sfx:&mut SfxBus,growth:&Growth,seen:&[String],caught:&[String]) {
        self.sendout_host(tasks,sfx,growth,seen,caught).expect("active battle native task owner").task_callback(id,function);
    }
    pub(crate) fn native_sendout_record_task_tail(&mut self,tasks:&FieldTasks) {
        if let Some(n)=&mut self.native_sendout {
            n.task_passes=n.task_passes.wrapping_add(1);
            n.task_tail_pending=tasks.pool.slots.iter().any(|t|t.active&&matches!(t.function,crate::field_tasks::Function::Battle(_)));
        }
    }
    pub(crate) fn has_native_sendout(&self)->bool {self.native_sendout.is_some()}
    pub(crate) fn native_sendout_vblank(&mut self) {if let Some(n)=&mut self.native_sendout{n.owner.vblank();}}
    pub(super) fn native_sendout_rendering(&self)->bool {
        self.native_sendout.as_ref().is_some_and(|n|!n.owner.sprites.published_oam.is_empty()
            &&(n.stage!=Stage::Done||matches!(self.phase,BattlePhase::Intro)||n.task_tail_pending||n.owner.palettes.active()))
    }
    pub(super) fn native_sendout_draw_scene(&self,fb:&mut FrameBuffer) {
        let n=self.native_sendout.as_ref().unwrap();n.owner.draw_terrain(fb);n.owner.draw_objects(fb);
    }
    pub(super) fn native_sendout_completed(&self)->bool {self.native_sendout.as_ref().is_some_and(|n|n.stage==Stage::Done)}
    pub(crate) fn native_sendout_debug(&self)->Option<serde_json::Value> {
        self.native_sendout.as_ref().map(|n|serde_json::json!({"stage":format!("{:?}",n.stage),"flags":n.owner.state.flags.0,"task_passes":n.task_passes,
            "exec":n.owner.state.exec_mask,"completed":n.owner.state.completed_mask,
            "healthbox_sprites":n.owner.state.healthbox_sprites,"mon_sprites":n.owner.state.mon_sprites,
            "health":n.owner.state.health.iter().map(|h|serde_json::json!({"ball":h.ball_active,"tried_shiny":h.tried_shiny,"finished_shiny":h.finished_shiny,"intro_delay":h.intro_delay})).collect::<Vec<_>>(),
            "sprites":n.owner.sprites.slots.iter().enumerate().filter(|(_,s)|s.in_use).map(|(id,s)|serde_json::json!({"id":id,"callback":format!("{:?}",s.callback),"data":s.data,"x":s.x,"y":s.y,"x2":s.x2,"y2":s.y2,"invisible":s.invisible,"image_ended":s.image.ended(),"affine_ended":s.affine.as_ref().is_some_and(|a|a.ended)})).collect::<Vec<_>>(),
            "controllers":n.owner.state.controllers.iter().map(|c|format!("{:?}",c)).collect::<Vec<_>>(),
            "queued_oam_ids":n.owner.sprites.queued_oam.iter().map(|o|o.sprite).collect::<Vec<_>>(),
            "published_oam_ids":n.owner.sprites.published_oam.iter().map(|o|o.sprite).collect::<Vec<_>>(),
            "num_ball_particles":n.owner.state.animation.num_ball_particles,
            "palette_active":n.owner.palettes.active(),"palette_pending":n.owner.palettes.transfer_pending,
            "task_tail_pending":n.task_tail_pending,"queued_oam":n.owner.sprites.queued_oam.len(),"published_oam":n.owner.sprites.published_oam.len()}))
    }
}
