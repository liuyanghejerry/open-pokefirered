//! Install as battle.rs child module: private actual Battle data is borrowed,
//! no cloned Battle, copied task pool, runtime setter, or aggregate endpoint.
use super::*;
use crate::{battle_sendout as sendout,field_tasks::FieldTasks,sfx::SfxBus};
use firered_data::Growth;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Stage {Opening,SeedPending,PrintGo,SafariIntro,WaitGo,WaitSendout,Done}
pub(super) struct NativeSendout {
    pub owner:sendout::Opening,pub stage:Stage,pub task_tail_pending:bool,
    pub opening:Option<opening::Runtime>,
    /// Diagnostic only: actual CB2 RunTasks calls, never a completion input.
    pub task_passes:u64,
    pub capture_request:Option<(u16,u8)>,pub capture_result_pending:bool,
    pub safari_count_pending:bool,
    pub general_request:Option<(&'static str,u8)>,
    pub stat_change_request:Option<(u8,sendout::GeneralAnimation,bool)>,pub stat_change_active:bool,
    pub host_connected:bool,
}
impl Battle {
    /// Compatibility post-greeting admission for standalone Battle callers.
    /// Game's full single opening installs its owner in battle/opening instead.
    pub(crate) fn enable_native_single_sendout(&mut self,raw_flags:u32) {
        #[cfg(target_os = "none")]
        {
            self.native_sendout_enabled = false;
            self.native_sendout_flags = raw_flags;
            return;
        }
        #[cfg(not(target_os = "none"))]
        {
            let icons=self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared());
            let graphics_supported=|mon:&Mon|!matches!(icons.graphics_source(mon.species_data()),"DEOXYS"|"CASTFORM"|"UNOWN");
            self.native_sendout_enabled=!self.is_trainer&&!self.old_man&&self.pokedude.is_none()
                &&self.loss_multistring==0&&raw_flags&(1|2|0x200|0x400|0x800|0x8000|0x10000)==0
                &&graphics_supported(&self.player)&&graphics_supported(&self.enemy);
            self.native_sendout_flags=raw_flags;
        }
    }
    pub(super) fn request_native_single_sendout(&mut self) {
        assert!(self.native_sendout_enabled&&self.native_sendout.is_none());
        // Unused flank indexes are native zero-initialized, not invented1.
        let mut owner=sendout::Opening::new(sendout::NativeFlags(self.native_sendout_flags),[0,1,2,3],[0;4],u8::from(self.player_female));
        owner.state.terrain=self.terrain;
        owner.state.icons=self.studio_icons.clone();
        owner.state.safari_balls=self.bag.count("SAFARI_BALL")as u8;
        if self.safari {self.party_tray=None;}
        self.native_sendout=Some(Box::new(NativeSendout{owner,stage:Stage::SeedPending,opening:None,task_tail_pending:false,task_passes:0,capture_request:None,capture_result_pending:false,safari_count_pending:false,general_request:None,stat_change_request:None,stat_change_active:false,host_connected:false}));
    }
    pub(super) fn queue_native_general_animation(&mut self,animation:sendout::GeneralAnimation,actor_is_player:bool,behind_substitute:bool)->bool {
        if behind_substitute && !animation.ignores_substitute() {return false;}
        let Some(n)=self.native_sendout.as_mut()else{return false;};
        let b=u8::from(!actor_is_player);
        let sprite=n.owner.state.mon_sprites[usize::from(b)];
        if !n.host_connected||n.stage!=Stage::Done||n.task_passes==0||n.owner.sprites.published_oam.is_empty()
            ||sprite>=64||!n.owner.sprites.slot(sprite).in_use
            ||n.owner.state.reaction.as_ref().is_some_and(|r|r.active)
            ||n.owner.state.capture.as_ref().is_some_and(|c|c.active) {return false;}
        n.stat_change_request=Some((b,animation,behind_substitute));n.stat_change_active=true;true
    }
    pub(super) fn queue_native_stat_change(&mut self,target_is_player:bool,arg:u8,behind_substitute:bool)->bool {
        self.queue_native_general_animation(sendout::GeneralAnimation::StatsChange(arg),target_is_player,behind_substitute)
    }
    pub(super) fn native_stat_change_active(&self)->bool {
        self.native_sendout.as_ref().is_some_and(|n|n.stat_change_active)
    }
    pub(crate) fn native_general_animation_active(&self)->bool {
        self.native_stat_change_active()
    }
    pub(crate) fn native_general_animation_label(&self)->Option<&str> {
        let n=self.native_sendout.as_ref().filter(|n|n.stat_change_active)?;
        if let Some((_,anim,_))=n.stat_change_request {return Some(anim.label());}
        n.owner.state.reaction.as_ref().filter(|r|r.active).map(|r|r.label.as_str())
    }
    pub(super) fn publish_native_safari_count(&mut self,count:u8) {
        if let Some(n)=&mut self.native_sendout {n.owner.state.safari_balls=count;n.safari_count_pending=true;}
    }
    pub(super) fn queue_native_safari_general(&mut self,label:&'static str,chooser:u8)->bool {
        let Some(n)=self.native_sendout.as_mut()else{return false;};
        if n.stage!=Stage::Done||n.owner.state.reaction.as_ref().is_some_and(|r|r.active)
            ||n.owner.state.capture.as_ref().is_some_and(|c|c.active){return false;}
        n.general_request=Some((label,chooser));true
    }
    pub(super) fn native_safari_general_done(&self)->bool {
        self.native_sendout.as_ref().is_some_and(|n|n.general_request.is_none()
            &&n.owner.state.reaction.as_ref().is_some_and(|r|!r.active))
    }
    pub(super) fn queue_native_capture(&mut self,item:u16,case:u8)->bool {
        // Substitute-to-mon special swaps still have their separate owner.
        if self.shown_substitute(true)||self.shown_substitute(false) {return false;}
        let Some(n)=self.native_sendout.as_mut()else{return false;};
        let target=n.owner.state.mon_sprites[1];
        if n.stage!=Stage::Done||target>=64||!n.owner.sprites.slot(target).in_use
            ||n.owner.state.capture.as_ref().is_some_and(|c|c.active) {return false;}
        n.capture_request=Some((item,case));n.capture_result_pending=true;true
    }
    pub(super) fn tick_native_capture_result(&mut self,dex:&Pokedex)->bool {
        let Some(n)=self.native_sendout.as_mut().filter(|n|n.capture_result_pending)else{return false;};
        self.frame+=1;
        if n.owner.state.capture.as_ref().is_some_and(|c|c.acknowledged)&&n.owner.state.exec_mask==0 {
            n.capture_result_pending=false;
            self.finish_ball_throw(dex);
        }
        true
    }
    /// Actual ascending controller pass, after the script in CB1 and before
    /// AnimateSprites. The animation's script task lives in Game's RunTasks.
    pub(crate) fn native_capture_controllers(&mut self,tasks:&mut FieldTasks,sfx:&mut SfxBus,
        growth:&Growth,seen:&[String],caught:&[String]) {
        if let Some(n)=&mut self.native_sendout {n.host_connected=true;}
        let request=self.native_sendout.as_mut().and_then(|n|n.capture_request.take());
        let count_pending=self.native_sendout.as_mut().is_some_and(|n|std::mem::take(&mut n.safari_count_pending));
        if count_pending {self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().update_safari_balls_text(0);}
        if let Some((item,case))=request {self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().start_capture(item,case);}
        else if let Some(mut host)=self.sendout_host(tasks,sfx,growth,seen,caught) {host.capture_controller();}
        let reaction=self.native_sendout.as_mut().and_then(|n|n.general_request.take());
        if let Some((label,chooser))=reaction{self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().start_safari_general(label,chooser);}
        let stat_req=self.native_sendout.as_mut().and_then(|n|n.stat_change_request.take());
        if let Some((b,anim,behind_sub))=stat_req {
            let mut host=self.sendout_host(tasks,sfx,growth,seen,caught).unwrap();
            host.state.behind_substitute[usize::from(b)]=behind_sub;
            host.command_general_animation(b,anim);
            if self.native_sendout.as_ref().is_some_and(|n|n.owner.state.exec_mask==0) {
                self.native_sendout.as_mut().unwrap().stat_change_active=false;
            }
        } else if self.native_sendout.as_ref().is_some_and(|n|n.stat_change_active) {
            self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().run_controllers();
            if self.native_sendout.as_ref().is_some_and(|n|n.owner.state.exec_mask==0) {
                self.native_sendout.as_mut().unwrap().stat_change_active=false;
            }
        }
    }
    pub(super) fn sendout_host<'a>(&'a mut self,tasks:&'a mut FieldTasks,sfx:&'a mut SfxBus,
        growth:&'a Growth,seen:&'a [String],caught:&'a [String])->Option<sendout::Host<'a>> {
        self.sendout_host_and_rng(tasks,sfx,growth,seen,caught).map(|(host,_)|host)
    }
    fn sendout_host_and_rng<'a>(&'a mut self,tasks:&'a mut FieldTasks,sfx:&'a mut SfxBus,
        growth:&'a Growth,seen:&'a [String],caught:&'a [String])->Option<(sendout::Host<'a>, &'a mut firered_data::EncounterRng)> {
        let native=self.native_sendout.as_mut()?;
        let player=native_party::player(&self.player,&self.party,&self.origin);
        let enemy=native_party::enemy(&self.enemy,self.enemy_slot,&self.enemy_queue,&self.enemy_queue_slots,&self.enemy_retired);
        Some((sendout::Host{state:&mut native.owner.state,sprites:&mut native.owner.sprites,
            palettes:&mut native.owner.palettes,tasks,sfx,mons:sendout::LiveParty{player,enemy},growth,
            dex_seen:seen,dex_caught:caught}, &mut self.rng))
    }
    /// Call instead of legacy update_main_callback only while this director
    /// owns Intro. New input is ignored during automatic Go/sendout waits.
    pub(crate) fn native_sendout_main(&mut self,tasks:&mut FieldTasks,sfx:&mut SfxBus,
        growth:&Growth,seen:&[String],caught:&[String])->bool {
        if let Some(n)=&mut self.native_sendout {n.host_connected=true;}
        let Some(stage)=self.native_sendout.as_ref().map(|n|n.stage)else{return false;};
        if stage==Stage::Done{return false;}
        if stage==Stage::Opening{return self.native_single_opening_main(tasks,sfx,growth,seen,caught);}
        self.tick_hp_scroll();
        match stage {
            Stage::SeedPending=>{}, // Seed is a CB2 resource handoff, see below.
            Stage::PrintGo=>{
                if self.safari {
                    // BattleIntroPrintPlayerSendsOut skips the print, but
                    // consumes this CB1 before the next trainer controller.
                    self.native_sendout.as_mut().unwrap().stage=Stage::SafariIntro;
                } else {
                let flags=self.native_sendout.as_ref().unwrap().owner.state.flags.0;
                let original=crate::battle_text::intro_player_single(flags,self.player.display_name());
                self.message=original.display.split('\n').map(str::to_owned).collect();
                self.install_native_raw(1, original.raw);
                self.typing=true;
                let native=self.native_sendout.as_mut().unwrap();
                // PrepareStringBattle marks this same battler exec bit. The
                // actual printer controller, not a duration, will clear it.
                native.owner.state.exec_mask|=1;native.owner.state.completed_mask&=!1;
                native.owner.state.controllers[0]=sendout::Controller::WaitTextPrinter;
                native.stage=Stage::WaitGo;
                }
            }
            Stage::SafariIntro=>{
                if self.native_sendout.as_ref().unwrap().owner.state.exec_mask==0 {
                    let state=&mut self.native_sendout.as_mut().unwrap().owner.state;
                    state.exec_mask|=1;state.completed_mask&=!1;
                    self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().command_intro_throw(0,sendout::Kind::Safari);
                    self.native_sendout.as_mut().unwrap().stage=Stage::WaitSendout;
                }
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
                    self.clear_native_text();self.bounce_t=Some(0);
                    // Existing abilities/weather/event path is preserved. Its
                    // full pre-first-turn original owner is a separate gap.
                    self.open_action_menu_or_abilities();
                }
            }
            Stage::Done|Stage::Opening=>unreachable!(),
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
        native.state.transform_species=transform;native.state.behind_substitute=behind;native.state.battle_animation_active=self.move_anim.is_some()||native.state.recall.is_some()||native.state.capture.as_ref().is_some_and(|c|c.active)||native.state.reaction.as_ref().is_some_and(|r|r.active);
        self.sendout_host(tasks,sfx,growth,seen,caught).unwrap().cb2_sprites_and_oam();
    }
    pub(crate) fn native_sendout_palette_tail(&mut self) {
        if let Some(native)=&mut self.native_sendout{native.owner.palettes.update();}
    }
    pub(crate) fn native_sendout_task(&mut self,id:u8,function:sendout::TaskFunction,
        tasks:&mut FieldTasks,sfx:&mut SfxBus,growth:&Growth,seen:&[String],caught:&[String]) {
        let (mut host,rng)=self.sendout_host_and_rng(tasks,sfx,growth,seen,caught).expect("active battle native task owner");
        if function==sendout::TaskFunction::SafariReactionScript {
            host.safari_reaction_script(id,&mut ||rng.next(65536)as u16);
        } else if function==sendout::TaskFunction::Raindrops {
            host.raindrops_task(id,&mut ||rng.next(65536)as u16);
        } else {host.task_callback(id,function);}
        if function==sendout::TaskFunction::GhostTransform
            && self.native_sendout.as_ref().unwrap().owner.state.pictures[1].as_ref().is_some_and(|p|p.kind==sendout::PictureKind::RealMon) {
            // Type255 writes the physical enemy party nickname at the graphics
            // replacement callback. Keep this same CB2 write in Battle's owner.
            self.enemy.nickname.clear();
        }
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
            &&(self.single_replacement_active()||n.stage!=Stage::Done||matches!(self.phase,BattlePhase::Intro)||n.task_tail_pending||n.owner.palettes.active()
                ||n.owner.state.capture.as_ref().is_some_and(|c|c.active||c.case==4)
                ||n.stat_change_active
                ||n.owner.state.reaction.as_ref().is_some_and(|r|r.active)
                ||n.owner.sprites.slots.iter().any(|s|s.in_use&&s.callback==sendout::SpriteFunction::Raindrop)))
    }
    pub(super) fn native_sendout_draw_scene(&self,fb:&mut FrameBuffer,
        bg_mix:impl Fn(Rgba)->Rgba,obj_mix:impl Fn(Rgba)->Rgba) {
        let n=self.native_sendout.as_ref().unwrap();
        if !n.owner.state.backgrounds.plane_enabled(3) {
            n.owner.draw_terrain(fb);
        }
        n.owner.sprites.draw_composited_with_mix(fb,&n.owner.palettes,&n.owner.state.backgrounds,bg_mix,obj_mix);
    }
    pub(super) fn native_sendout_completed(&self)->bool {self.native_sendout.as_ref().is_some_and(|n|n.stage==Stage::Done)}
    pub(crate) fn native_sendout_debug(&self)->Option<serde_json::Value> {
        self.native_sendout.as_ref().map(|n|serde_json::json!({"stage":format!("{:?}",n.stage),"flags":n.owner.state.flags.0,"task_passes":n.task_passes,
            "exec":n.owner.state.exec_mask,"completed":n.owner.state.completed_mask,
            "capture":n.owner.state.capture.as_ref().map(|c|c.projection()),
            "recall":n.owner.state.recall.as_ref().map(|r|r.projection()),
            "party_indexes":n.owner.state.party_indexes,
            "reaction":n.owner.state.reaction.as_ref().map(|r|r.projection()),
            "blend":[n.owner.state.backgrounds.bldcnt,n.owner.state.backgrounds.bldalpha],
            "mosaic":n.owner.state.backgrounds.mosaic,
            "bg1_mosaic":n.owner.state.backgrounds.planes[0].gpu.mosaic,
            "pictures":n.owner.state.pictures.iter().map(|p|p.as_ref().map(|p|format!("{:?}",p.kind))).collect::<Vec<_>>(),
            "anim_bg_nonzero":n.owner.state.backgrounds.vram[0x4000..0x6000].iter().filter(|&&b|b!=0).count(),
            "anim_bg_scroll":n.owner.state.backgrounds.planes[0].live_scroll,
            "safari_balls":n.owner.state.safari_balls,"safari_count_pending":n.safari_count_pending,
            "healthbox_sprites":n.owner.state.healthbox_sprites,"mon_sprites":n.owner.state.mon_sprites,
            "health":n.owner.state.health.iter().map(|h|serde_json::json!({"ball":h.ball_active,"tried_shiny":h.tried_shiny,"finished_shiny":h.finished_shiny,"intro_delay":h.intro_delay})).collect::<Vec<_>>(),
            "sprites":n.owner.sprites.slots.iter().enumerate().filter(|(_,s)|s.in_use).map(|(id,s)|serde_json::json!({"id":id,"callback":format!("{:?}",s.callback),"data":s.data,"x":s.x,"y":s.y,"x2":s.x2,"y2":s.y2,"invisible":s.invisible,"image_ended":s.image.ended(),"affine_ended":s.affine.as_ref().is_some_and(|a|a.ended)})).collect::<Vec<_>>(),
            "controllers":n.owner.state.controllers.iter().map(|c|format!("{:?}",c)).collect::<Vec<_>>(),
            "queued_oam_ids":n.owner.sprites.queued_oam.iter().map(|o|o.sprite).collect::<Vec<_>>(),
            "image_bytes":n.owner.sprites.image_banks.iter().flatten().map(Vec::len).sum::<usize>(),
            "published_oam_ids":n.owner.sprites.published_oam.iter().map(|o|o.sprite).collect::<Vec<_>>(),
            "num_ball_particles":n.owner.state.animation.num_ball_particles,
            "palette_active":n.owner.palettes.active(),"palette_pending":n.owner.palettes.transfer_pending,
            "task_tail_pending":n.task_tail_pending,"queued_oam":n.owner.sprites.queued_oam.len(),"published_oam":n.owner.sprites.published_oam.len()}))
    }
}
