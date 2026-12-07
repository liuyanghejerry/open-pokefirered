//! Concrete current Battle resource bridge, independent of unfinished MoveEnd
//! Runtime/ActionContext. Actual current Summary supplies its Destroy answer.
use super::*;
use crate::{battle_reshow::{Reshow,ReshowServices,Video},field_tasks::FieldTasks,sfx::SfxBus};
#[cfg(test)]
#[path="battle/reshow_tests.rs"]
mod tests;
struct ReshowResources<'a>{b:&'a mut Battle,tasks:&'a mut FieldTasks,sfx:&'a mut SfxBus,video:&'a mut Video}
impl ReshowResources<'_>{
    fn reshow_native(&mut self)->Result<&mut crate::battle_sendout::Opening,String>{
        self.b.native_sendout.as_mut().map(|n|&mut n.owner).ok_or("Reshow lost admitted shared battle resource owner".into())
    }
    fn reshow_source_party_host(&mut self)->Result<crate::battle_sendout::Host<'_>,String>{
        let battle=&mut *self.b;
        let player=native_party::player(&battle.player,&battle.party,&battle.origin);
        let enemy=native_party::enemy(&battle.enemy,battle.enemy_slot,&battle.enemy_queue,&battle.enemy_queue_slots,&battle.enemy_retired);
        let scene=&mut battle.native_sendout.as_mut().ok_or("Reshow has no actual Opening")?.owner;
        Ok(crate::battle_sendout::Host{state:&mut scene.state,sprites:&mut scene.sprites,palettes:&mut scene.palettes,
            tasks:self.tasks,sfx:self.sfx,mons:crate::battle_sendout::LiveParty{player,enemy},
            growth:&battle.growth,dex_seen:&battle.caught_species,dex_caught:&battle.caught_species})
    }
    fn reshow_picture(&mut self,b:u8)->Result<(crate::battle_sendout::PictureRequest,crate::battle_sendout::PictureRequest,bool,bool,u16,u16),String>{
        self.b.native_single_picture(b)
    }
}
impl Battle {
    pub(super) fn native_single_picture(&mut self,b:u8)->Result<(crate::battle_sendout::PictureRequest,crate::battle_sendout::PictureRequest,bool,bool,u16,u16),String>{
        use crate::battle_sendout::{PictureRequest,PictureKind};
        let i=usize::from(b);
        let party=if b==0{self.party.first().ok_or("Reshow active player party empty")?}
            else if b==1{self.enemy_transform_original.as_deref().unwrap_or(&self.enemy)}else{return Err("ordinary single Reshow has no absent flank party owner".into());};
        let current=if b==0{&self.player}else{&self.enemy};let transformed=if b==0{self.player_transformed}else{self.enemy_transformed};
        let image_pid=if b==0{self.player_picture_personality}else{self.enemy_picture_personality}.unwrap_or(party.personality);
        let species_name=if transformed{current.species_data()}else{party.species_data()};
        let scene=&mut self.native_sendout.as_mut().ok_or("Reshow shared resources missing")?.owner;
        let species=scene.state.species_id(species_name);
        let party_species=scene.state.species_id(party.species_data());
        let kind=if b&1!=0&&scene.state.flags.ghost_without_scope(){PictureKind::Ghost}else{PictureKind::RealMon};
        let image=PictureRequest{species,species_name:species_name.into(),kind,ot_id:party.ot_id,personality:image_pid,form:self.single_picture_form(i) as u8,side:b&1};
        let mut palette=image.clone();palette.personality=party.personality;
        Ok((image,palette,self.shown_substitute(b==0),transformed,party_species,current.hp))
    }
}
impl ReshowServices for ReshowResources<'_>{
    type Error=String;
    fn begin_reshow(&mut self)->Result<(),String>{
        let scene=self.reshow_native()?;
        // Non-link singles with a Pokemon on the player's side share this
        // return. Safari/old-man/TV use their own trainer-back controllers.
        if scene.state.battler_count!=2||scene.state.flags.0&(1|2|0x40|0x80|0x200|0x10000)!=0{
            return Err("Reshow native Main admission lacks this battle kind's actual resource owner".into());
        }
        scene.palettes.transfer_disabled=true;scene.state.backgrounds.mosaic=0;
        let trainer=scene.state.flags.trainer();
        self.video.hblank=false;self.video.help_context=if trainer{"HELPCONTEXT_TRAINER_BATTLE_SINGLE"}else{"HELPCONTEXT_WILD_BATTLE"};Ok(())
    }
    fn reset_sprite_data(&mut self)->Result<(),String>{
        let scene=self.reshow_native()?;scene.reshow_reset_sprite_data();scene.state.mon_sprites.fill(64);Ok(())
    }
    fn init_bgs_windows_and_reset_fade(&mut self)->Result<(),String>{
        self.video.vblank=crate::battle_reshow::VBlank::None;self.b.drop_native_text_windows();
        let scene=self.reshow_native()?;scene.state.backgrounds.reshow_init_bgs_windows();scene.palettes.reset_control();Ok(())
    }
    fn clear_vram(&mut self)->Result<(),String>{self.reshow_native()?.reshow_clear_vram();Ok(())}
    fn load_textbox_background(&mut self)->Result<(),String>{
        let frame=USER_FRAME_TYPE.with(|f|f.get());let scene=self.reshow_native()?;
        scene.state.backgrounds.adopt_post_intro_bg0(frame,&mut scene.palettes)?;
        scene.state.backgrounds.load_battle_terrain(scene.state.terrain,&mut scene.palettes)
    }
    fn free_all_sprite_palettes_and_reserve4(&mut self)->Result<(),String>{self.reshow_native()?.reshow_free_palette_tags();Ok(())}
    fn clear_healthbox_animation_data(&mut self)->Result<(),String>{
        self.reshow_native()?.reshow_clear_health_animation_data();Ok(())
    }
    fn load_all_healthbox_gfx(&mut self,state:u8)->Result<bool,String>{self.reshow_source_party_host()?.load_healthbox_graphics_step(state)}
    fn load_battler_gfx(&mut self,b:u8)->Result<bool,String>{
        let count=self.b.native_sendout.as_ref().ok_or("Reshow retained resources missing")?.owner.state.battler_count;
        if b<count{let(image,palette,sub,transformed,_,_)=self.reshow_picture(b)?;self.reshow_native()?.state.forms[usize::from(b)]=image.form;self.reshow_native()?.reshow_load_picture(b,image,palette,sub,transformed)?;}
        Ok(true)
    }
    fn create_battler(&mut self,b:u8)->Result<(),String>{
        let count=self.b.native_sendout.as_ref().ok_or("Reshow retained resources missing")?.owner.state.battler_count;if b>=count{return Ok(());}
        let(_,_,sub,_,party_species,hp)=self.reshow_picture(b)?;
        let (x,mut y)=self.reshow_source_party_host()?.reshow_battler_coords(b,sub);
        let ghost=self.b.native_sendout.as_ref().unwrap().owner.state.flags.ghost_without_scope();
        if ghost&&b&1!=0 {y=40;}
        self.reshow_native()?.reshow_create_battler(b,party_species,hp,x,y)
    }
    fn create_healthbox(&mut self,b:u8)->Result<(),String>{
        if b>=2 {return Ok(());}
        let mut mon=if b==0{self.b.party[0].clone()}else{self.b.enemy_party_mon()};
        if b==0{mon.hp=self.b.player.hp;mon.status=Some(self.b.player_status);}
        self.reshow_source_party_host()?.reshow_create_healthbox_from(b,&mon)
    }
    fn shadows_action_cursor_wireless(&mut self)->Result<(),String>{
        self.reshow_source_party_host()?.reshow_shadows()?;
        let cursor=self.b.cursor as u8;self.reshow_native()?.state.backgrounds.reshow_action_cursor(cursor);Ok(())
    }
    fn restore_display_and_battle_callback(&mut self)->Result<(),String>{
        self.video.vblank=crate::battle_reshow::VBlank::Battle;
        let scene=self.reshow_native()?;let bg=&mut scene.state.backgrounds;
        bg.bldcnt=0;bg.bldalpha=0;bg.bldy=0;bg.winin=0x3f;bg.winout=0x3f;bg.window_registers=[0;4];
        bg.dispcnt|=0x40|0x1000|0x2000|0x8000;
        scene.palettes.begin_hardware(0xff,0,16,0,1);scene.palettes.transfer_disabled=false;
        bg.interface_set_window_pals();Ok(())
    }
}

impl Battle{
    pub(crate) fn begin_learning_summary_fade(&mut self) {
        self.prepare_single_reshow_scene();
        self.native_sendout.as_mut().unwrap().owner.palettes
            .begin_normal(u32::MAX, 0, 0, 16, crate::fade::FadeColor::Black);
    }
    pub(crate) fn learning_summary_palette_active(&self)->bool {
        self.native_sendout.as_ref().is_some_and(|s|s.owner.palettes.active())
    }
    pub(crate) fn learning_summary_published_fade(&self)->Option<crate::fade::PaletteFade> {
        self.native_sendout.as_ref().and_then(|s|s.owner.palettes.published_normal)
    }
    /// BattleMainCB2 used while a menu is leaving or returning. Gameplay CB1
    /// remains paused; real sprite, printer, palette and task owners continue.
    pub(crate) fn native_menu_battle_cb2(&mut self,input:&InputState,tasks:&mut FieldTasks,sfx:&mut SfxBus,
        growth:&firered_data::Growth,seen:&[String],caught:&[String],learning:Option<&mut crate::live_battle_learn::Prompt>) {
        self.native_sendout_sprite_tail(tasks,sfx,growth,seen,caught);
        for request in self.take_sfx_requests(){sfx.request(request);}
        let learning_audio=if let Some(prompt)=learning {prompt.printer(input,sfx.native_se_playing())}
            else {self.native_text_printer(input,sfx.native_se_playing());Vec::new()};
        for sound in self.take_native_text_audio().into_iter().chain(learning_audio){match sound{
            crate::mail_message::Sound::Bgm(id)=>{sfx.bgm(id);},crate::mail_message::Sound::Se(id)=>{sfx.play(id);},
            crate::mail_message::Sound::PauseMusic=>{sfx.pause_bgm();},crate::mail_message::Sound::ResumeMusic=>{sfx.resume_bgm();},
        }}
        if !self.has_native_sendout(){return;}
        self.native_sendout_palette_tail();
        let mut id=tasks.pool.first_active();
        while id<crate::native_tasks::CAPACITY as u8{
            let index=usize::from(id);
            if tasks.pool.slots[index].active{match tasks.pool.slots[index].function{
                crate::field_tasks::Function::Battle(function)=>self.native_sendout_task(id,function,tasks,sfx,growth,seen,caught),
                crate::field_tasks::Function::Dummy=>{},_=>unreachable!("field task survived native battle ResetTasks"),
            }}
            id=tasks.pool.slots[index].next;
        }
        self.native_sendout_record_task_tail(tasks);
    }

    pub(crate) fn native_reshow_supported(&self)->bool{
        #[cfg(target_os = "none")]
        {
            return false;
        }
        #[cfg(not(target_os = "none"))]
        {
            !self.safari&&!self.old_man&&self.pokedude.is_none()
                &&self.native_sendout_flags&(1|2|0x40|0x80|0x200|0x10000)==0
                &&self.native_sendout.as_ref().is_none_or(|n|n.stage==super::battle_bridge::Stage::Done)
        }
    }
    pub(crate) fn native_reshow_begin(&mut self,owner:&mut Reshow,video:&mut Video,tasks:&mut FieldTasks,sfx:&mut SfxBus)->Result<(),String>{
        self.prepare_single_reshow_scene();
        // Existing Summary renders its actual exit fade through its own
        // indexed view. Its Destroy request is only emitted after black.
        // Adopt that visible PLTT state at this explicit resource handoff;
        // Summary's own whole physical RAM backend is not migrated here.
        self.native_sendout.as_mut().ok_or("Summary return lost native Opening")?.owner.palettes.published.fill(0);
        owner.begin(&mut ReshowResources{b:self,tasks,sfx,video})
    }

    /// Summary has already reached black. Legacy single openings have no
    /// native video owner yet; Reshow now reconstructs their actual current
    /// combatants, without replaying the opening or fabricating a sendout.
    pub(super) fn prepare_single_reshow_scene(&mut self) {
        if self.native_sendout.is_none() {
            use super::battle_bridge::{NativeSendout,Stage};
            use crate::battle_sendout::{NativeFlags,Opening};
            let flags=self.native_sendout_flags|4|if self.is_trainer{8}else{0}
                |if self.has_first_battle_tutorial(){16}else{0}
                |if self.trainer_id.as_deref().is_some_and(|id|id.starts_with("TOWER_")){1<<19}else{0}
                |if self.ghost_battle{0x8000|if self.ghost_art_visible(){0}else{0x2000}}else{0};
            let mut scene=Opening::new(NativeFlags(flags),[0,1,2,3],[0;4],u8::from(self.player_female));
            scene.state.terrain=self.terrain;scene.state.icons=self.studio_icons.clone();
            self.native_sendout=Some(Box::new(NativeSendout{owner:scene,stage:Stage::Done,opening:None,task_tail_pending:false,
                task_passes:0,capture_request:None,capture_result_pending:false,safari_count_pending:false,general_request:None,stat_change_request:None,stat_change_active:false,host_connected:false}));
        }
        let invisible=[semi_target_move(self,false).is_some(),semi_target_move(self,true).is_some(),false,false];
        self.native_sendout.as_mut().unwrap().owner.state.battler_invisible=invisible;
        self.native_sendout.as_mut().unwrap().owner.state.party_indexes=[self.origin.first().copied().unwrap_or(0) as u8,self.enemy_slot,0,0];
    }
    pub(crate) fn native_reshow_callback(&mut self,owner:&mut Reshow,video:&mut Video,tasks:&mut FieldTasks,sfx:&mut SfxBus)->Result<bool,String>{
        owner.callback(&mut ReshowResources{b:self,tasks,sfx,video})
    }
    pub(crate) fn native_reshow_global_dma(&mut self){if let Some(n)=&mut self.native_sendout{n.owner.state.backgrounds.global_dma_tail();}}
    pub(crate) fn native_reshow_fade_active(&self)->bool{self.native_sendout.as_ref().expect("admitted Reshow").owner.palettes.active()}
    pub(crate) fn native_reshow_draw(&self,fb:&mut FrameBuffer){
        fb.clear(Rgba::BLACK);let scene=&self.native_sendout.as_ref().expect("admitted Reshow").owner;scene.draw_objects(fb);
    }
}
#[cfg(test)]
impl Battle{
    pub(crate) fn native_reshow_probe(&self)->serde_json::Value{
        let n=&self.native_sendout.as_ref().expect("native Reshow probe").owner;
        serde_json::json!({"fade_active":n.palettes.active(),"hardware":n.palettes.hardware.as_ref().map(|h|(h.active,h.y,h.target,h.finishing)),
            "bldcnt":n.state.backgrounds.bldcnt,"bldy":n.state.backgrounds.bldy,
            "object_vram":n.sprites.obj_vram.to_vec(),"bg_vram":n.state.backgrounds.vram.to_vec(),"published_palette":n.palettes.published.to_vec(),
            "sprites":n.sprites.slots.iter().filter(|s|s.in_use).count(),"matrices":n.sprites.matrix_used.iter().filter(|&&v|v).count(),
            "windows":n.state.backgrounds.windows.len(),"state":self.native_sendout_debug()})
    }
}
