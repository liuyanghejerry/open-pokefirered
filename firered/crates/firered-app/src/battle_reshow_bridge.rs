//! Concrete current Battle resource bridge, independent of unfinished MoveEnd
//! Runtime/ActionContext. Actual current Summary supplies its Destroy answer.
use super::*;
use crate::{battle_reshow::{Reshow,ReshowServices,Video},field_tasks::FieldTasks,sfx::SfxBus};
struct ReshowResources<'a>{b:&'a mut Battle,tasks:&'a mut FieldTasks,sfx:&'a mut SfxBus,video:&'a mut Video}
impl ReshowResources<'_>{
    fn reshow_native(&mut self)->Result<&mut crate::battle_sendout::Opening,String>{
        self.b.native_sendout.as_mut().map(|n|&mut n.owner).ok_or("Reshow lost admitted shared battle resource owner".into())
    }
    fn reshow_source_party_host(&mut self)->Result<crate::battle_sendout::Host<'_>,String>{
        let battle=&mut *self.b;
        let player:Vec<_>=battle.party.iter().collect();
        let enemy=std::iter::once(battle.enemy_transform_original.as_ref().unwrap_or(&battle.enemy)).chain(battle.enemy_queue.iter()).collect();
        let scene=&mut battle.native_sendout.as_mut().ok_or("Reshow has no actual Opening")?.owner;
        Ok(crate::battle_sendout::Host{state:&mut scene.state,sprites:&mut scene.sprites,palettes:&mut scene.palettes,
            tasks:self.tasks,sfx:self.sfx,mons:crate::battle_sendout::LiveParty{player,enemy},
            growth:firered_data::Growth::shared(),dex_seen:&battle.caught_species,dex_caught:&battle.caught_species})
    }
    fn reshow_picture(&self,b:u8)->Result<(crate::battle_sendout::PictureRequest,crate::battle_sendout::PictureRequest,bool,bool,u16,u16),String>{
        use crate::battle_sendout::{PictureRequest,PictureKind};
        let scene=&self.b.native_sendout.as_ref().ok_or("Reshow shared resources missing")?.owner;let i=usize::from(b);
        let party=if b==0{self.b.party.first().ok_or("Reshow active player party empty")?}
            else if b==1{self.b.enemy_transform_original.as_ref().unwrap_or(&self.b.enemy)}else{return Err("ordinary single Reshow has no absent flank party owner".into());};
        let current=if b==0{&self.b.player}else{&self.b.enemy};let transformed=if b==0{self.b.player_transformed}else{self.b.enemy_transformed};
        let image_pid=if b==0{self.b.player_picture_personality}else{self.b.enemy_picture_personality}.unwrap_or(party.personality);
        let species_name=if transformed{current.species_data()}else{party.species_data()};
        let species=Pokedex::shared().native_species_id(species_name).ok_or("native Reshow picture species absent")?;
        let party_species=Pokedex::shared().native_species_id(party.species_data()).ok_or("native Reshow party species absent")?;
        let kind=if b&1!=0&&scene.state.flags.ghost_without_scope(){PictureKind::Ghost}else{PictureKind::RealMon};
        let image=PictureRequest{species,species_name:species_name.into(),kind,ot_id:party.ot_id,personality:image_pid,form:scene.state.forms[i],side:b&1};
        let mut palette=image.clone();palette.personality=party.personality;
        Ok((image,palette,self.b.shown_substitute(b==0),transformed,party_species,party.hp))
    }
}
impl ReshowServices for ReshowResources<'_>{
    type Error=String;
    fn begin_reshow(&mut self)->Result<(),String>{
        let scene=self.reshow_native()?;
        // Ordinary/FRLG single is the currently admitted actual Battle host.
        // A future Trainer/Double/Safari/Ghost owner must supply its true
        // party, trainer back-picture and wireless resources before admission.
        if scene.state.battler_count!=2||scene.state.flags.0&(1|2|8|0x40|0x80|0x200|0x800|0x8000|0x10000)!=0{
            return Err("Reshow native Main admission lacks this battle kind's actual resource owner".into());
        }
        scene.palettes.transfer_disabled=true;scene.state.backgrounds.mosaic=0;
        self.video.hblank=false;self.video.help_context="HELPCONTEXT_WILD_BATTLE";Ok(())
    }
    fn reset_sprite_data(&mut self)->Result<(),String>{self.reshow_native()?.reshow_reset_sprite_data();Ok(())}
    fn init_bgs_windows_and_reset_fade(&mut self)->Result<(),String>{
        self.video.vblank=crate::battle_reshow::VBlank::None;self.b.native_text=None;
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
    fn load_all_healthbox_gfx(&mut self,state:u8)->Result<bool,String>{self.reshow_source_party_host()?.reshow_load_healthbox_gfx(state)}
    fn load_battler_gfx(&mut self,b:u8)->Result<bool,String>{
        let count=self.b.native_sendout.as_ref().ok_or("Reshow retained resources missing")?.owner.state.battler_count;
        if b<count{let(image,palette,sub,transformed,_,_)=self.reshow_picture(b)?;self.reshow_native()?.reshow_load_picture(b,image,palette,sub,transformed)?;}
        Ok(true)
    }
    fn create_battler(&mut self,b:u8)->Result<(),String>{
        let count=self.b.native_sendout.as_ref().ok_or("Reshow retained resources missing")?.owner.state.battler_count;if b>=count{return Ok(());}
        let(image,_,sub,_,party_species,hp)=self.reshow_picture(b)?;
        // This admission has no Castform/Unown/Deoxys initial image owner.
        // Reject real missing form/coordinate resources instead of silently
        // reusing a generic species/default offset or completing the command.
        if matches!(image.species_name.as_str(),"UNOWN"|"CASTFORM"|"DEOXYS"){return Err("native Reshow needs form-specific original coordinate/image owner".into());}
        let(coords,elevation)=firered_data::battle_bg::mon_coords(&image.species_name);let player=b&1==0;
        let x=if player{72}else{176};let base=if player{80}else{40};
        let ghost=self.b.native_sendout.as_ref().unwrap().owner.state.flags.ghost_without_scope();
        let y=if ghost&&!player{base}else if sub{base+if player{17}else{16}}
            else{(base+if player{coords.back_y as i16}else{coords.front_y as i16-i16::from(elevation)})as u8 as i16};
        self.reshow_native()?.reshow_create_battler(b,party_species,hp,x,y)
    }
    fn create_healthbox(&mut self,b:u8)->Result<(),String>{self.reshow_source_party_host()?.reshow_create_healthbox(b)}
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
    pub(crate) fn native_reshow_supported(&self)->bool{
        self.native_sendout.as_ref().is_some_and(|n|n.stage==super::battle_bridge::Stage::Done
            &&n.owner.state.battler_count==2&&n.owner.state.flags.0&(1|2|8|0x40|0x80|0x200|0x800|0x8000|0x10000)==0)
            &&!matches!(self.player.species_data(),"UNOWN"|"CASTFORM"|"DEOXYS")&&!matches!(self.enemy.species_data(),"UNOWN"|"CASTFORM"|"DEOXYS")
    }
    pub(crate) fn native_reshow_begin(&mut self,owner:&mut Reshow,video:&mut Video,tasks:&mut FieldTasks,sfx:&mut SfxBus)->Result<(),String>{
        // Existing Summary renders its actual exit fade through its own
        // indexed view. Its Destroy request is only emitted after black.
        // Adopt that visible PLTT state at this explicit resource handoff;
        // Summary's own whole physical RAM backend is not migrated here.
        self.native_sendout.as_mut().ok_or("Summary return lost native Opening")?.owner.palettes.published.fill(0);
        owner.begin(&mut ReshowResources{b:self,tasks,sfx,video})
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
