//! FLASH field-move ownership and saved illumination.
use super::*;
use crate::field_tasks::Function;
use firered_data::movement::Instruction;

pub(super) enum FlashMenu {
    Closing(usize),
    Dispatch(usize),
    Returning(usize, field_party_return::FieldReturn),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flash_selected_mon_precedes_flag_and_script_waits_for_scanline_tasks() {
        let mut game=FireRedGame::new("RockTunnel_1F").unwrap();
        game.teleport(17,3);
        game.party=vec![Mon::new(Pokedex::shared(),"CHARMELEON",35,&["CUT"]),
            Mon::new(Pokedex::shared(),"ODDISH",19,&["FLASH"])];
        game.set_flag("FLAG_BADGE01_GET");
        game.menu=Some(game.new_start_menu());
        assert_eq!(game.field_move_from_party("FLASH",1),None);
        assert!(!game.flash_active);
        assert!(matches!(game.flash_menu,Some(FlashMenu::Closing(1))));
        let position=game.actor.tile();
        let mut show_frame=None;let mut flag_frame=None;let mut done_frame=None;
        for frame in 0..600 {
            game.update(&InputState::new());
            if let Some(banner)=&game.flash_banner {
                assert_eq!(banner.mon,1);assert!(!game.flash_active);
                show_frame.get_or_insert(frame);
            }
            if game.flash_active && flag_frame.is_none() {
                flag_frame=Some(frame);
                assert!(game.flash_banner.is_none());
                assert_eq!(game.flash_screen.level,4);
                assert_eq!(game.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_FldEffFlash"));
            }
            assert_eq!(game.actor.tile(),position);
            assert!(game.native_script.error.is_none(),"{:?}",game.native_script.error);
            if game.flash_active&&game.flash_screen.level==0&&!game.field_controls_locked() {done_frame=Some(frame);break;}
        }
        eprintln!("FLASH show={show_frame:?} flag={flag_frame:?} done={done_frame:?} debug={}",game.flash_move_debug_state());
        assert!(show_frame.is_some());
        let flag=flag_frame.expect("ShowMon callback set flag");
        // Oracle: 179 RunTasks calls; the stopped bytecode resumes next CB.
        assert_eq!(done_frame.expect("Flash task and script completed")-flag,180);
        assert_eq!(game.to_save().flash_level,Some(0));
        assert!(game.to_save().flash_active);
        game.enter_map("RockTunnel_B1F",20,10);
        assert_eq!(game.flash_screen.level,0);assert!(game.flash_active);
        game.enter_map("Route10",10,10);
        assert_eq!(game.flash_screen.level,0);assert!(!game.flash_active);
        game.enter_map("RockTunnel_1F",17,3);
        assert_eq!(game.flash_screen.level,4);
    }

    #[test]
    fn flash_saved_level_round_trips_and_old_saves_derive_native_default() {
        let mut game=FireRedGame::new("RockTunnel_1F").unwrap();
        let mut save=game.to_save();
        save.flash_level=Some(2);save.flash_active=false;
        game.load_save(&save);assert_eq!(game.flash_screen.level,2);
        assert_eq!(game.to_save().flash_level,Some(2));
        save.flash_level=None;
        game.load_save(&save);assert_eq!(game.flash_screen.level,4);
        let mut from_title=FireRedGame::new("PalletTown").unwrap();
        from_title.load_save(&save);
        assert_eq!(from_title.map.name(),"RockTunnel_1F");
        assert_eq!(from_title.flash_screen.level,4,"legacy Continue reads the saved cave header");
        save.flash_active=true;
        game.load_save(&save);assert_eq!(game.flash_screen.level,0);
        save.flash_level=Some(255);
        game.load_save(&save);assert_eq!(game.flash_screen.level,0);
    }
}

impl FireRedGame {
    pub(super) fn default_flash_level(&self) -> u8 {
        if self.map.instance_requires_flash() && !self.flash_active { 4 } else { 0 }
    }

    pub(super) fn reset_default_flash_level(&mut self) {
        self.flash_screen.load(self.default_flash_level());
        self.flash_screen.vblank();
    }

    pub(super) fn begin_flash_from_party(&mut self, mon: usize) {
        if let Some(selected)=self.party.get(mon) {
            let species=self.pokedex.native_species_id(&selected.species).unwrap_or(0);
            let [lo,hi]=species.to_le_bytes();
            let field_move=firered_data::party_menu::field_move_index("FLASH").unwrap() as u8;
            self.record_quest_log_event(36,&[lo,hi,field_move,255]);
        }
        self.script_lock=true;
        if let Some(menu)=self.menu.as_mut() {
            menu.state=crate::battle::MenuState::Party;
            menu.begin_exit_fade();
            menu.advance_owned_party_fade();
            self.flash_menu=Some(FlashMenu::Closing(mon));
        } else {
            // Direct engine/test caller already owns the field; the Party UI
            // path above always finishes its real palette fade first.
            self.flash_menu=Some(FlashMenu::Dispatch(mon));
        }
    }

    pub(super) fn tick_flash_menu(&mut self) {
        let Some(phase)=self.flash_menu.take() else{return;};
        self.flash_menu=match phase {
            FlashMenu::Closing(mon)=>{
                if self.menu.as_ref().is_none_or(|m|m.owned_party_fade_ready()) {
                    self.menu=None;Some(FlashMenu::Dispatch(mon))
                } else {
                    if let Some(menu)=&mut self.menu {menu.animate_mailbox_party();menu.advance_owned_party_fade();}
                    Some(FlashMenu::Closing(mon))
                }
            }
            FlashMenu::Dispatch(mon)=>Some(FlashMenu::Returning(mon,field_party_return::FieldReturn::new())),
            FlashMenu::Returning(mon,mut returning)=>{
                let done=returning.step_field_move(self,|game| {
                    game.field_effect_args.insert(0,mon as u16);
                    let task=game.native_field_tasks.pool.create(Function::FlashShowMon,8);
                    game.native_field_tasks.pool.slots[task as usize].data[7]=mon as i16;
                    // Task_FieldMoveWaitForFade creates another priority8
                    // task after itself, which RunTasks visits on this call.
                    game.tick_native_field_tasks();
                });
                if done {None}else{Some(FlashMenu::Returning(mon,returning))}
            }
        };
    }

    pub(super) fn flash_move_vblank(&mut self) {
        self.flash_menu=match self.flash_menu.take() {
            Some(FlashMenu::Returning(mon,mut returning))=>{
                returning.vblank(self);Some(FlashMenu::Returning(mon,returning))
            },other=>other,
        };
        if let Some(banner)=&mut self.flash_banner {banner.vblank();}
    }
    pub(super) fn flash_move_field_coeffs(&self)->Option<(u8,u8)> {
        match &self.flash_menu {Some(FlashMenu::Returning(_,r))=>Some(r.visible),_=>None}
    }
    pub(super) fn flash_move_loading(&self)->bool {
        matches!(&self.flash_menu,Some(FlashMenu::Dispatch(_)))
            || matches!(&self.flash_menu,Some(FlashMenu::Returning(_,r)) if r.state<4)
    }

    pub(super) fn run_flash_show_mon_task(&mut self,id:u8) {
        let task=self.native_field_tasks.pool.slots[id as usize];
        if task.function==Function::FieldMoveBanner {
            if self.flash_banner.as_mut().is_none_or(|banner|!banner.task()) {
                self.flash_banner=None;
                self.native_field_tasks.pool.destroy(id);
            }
            return;
        }
        match task.data[0] {
            0=>{
                self.script_lock=true;
                if self.held_state(ObjectSlotOwner::Player).is_none_or(|h|h==HeldMovement::Finished) {
                    self.clear_finished_held_owner(ObjectSlotOwner::Player);
                    self.flash_player_pose=true;
                    self.player_animation=Default::default();
                    self.player_animation_graphics=self.player_graphics_id();
                    self.player_animation.start(0); // ANIM_FIELD_MOVE
                    self.start_player_held_movement(Instruction::StartAnimInDirection);
                    self.native_field_tasks.pool.slots[id as usize].data[0]=1;
                }
            }
            1 if self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished)=>{
                let mon=task.data[7] as usize;
                self.flash_banner=Some(Box::new(crate::field_move_show_mon::ShowMon::new(mon,
                    !Self::map_type_is_outdoor(self.map.instance_map_type()))));
                if let Some(mon)=self.party.get(mon) {
                    let species=self.pokedex.native_species_id(&mon.species).unwrap_or(0);
                    self.field_effect_args.insert(0,species);
                }
                self.native_field_tasks.pool.create(Function::FieldMoveBanner,255);
                self.native_field_tasks.pool.slots[id as usize].data[0]=2;
            }
            2 if self.flash_banner.is_none()=>{
                self.field_effect_args.insert(1,match self.actor.facing(){Direction::Down=>1,Direction::Up=>2,Direction::Left=>3,Direction::Right=>4});
                self.field_effect_args.insert(2,u16::from(self.player_animation_direction()));
                self.flash_player_pose=false;
                self.reset_player_animation();
                self.native_field_tasks.pool.slots[id as usize].data[0]=3;
            }
            3=>{
                self.sfx.play(firered_data::sfx::SE_M_REFLECT);
                self.flash_active=true;
                if !self.start_native_script("EventScript_FldEffFlash",None) {
                    self.native_script_fault("FLASH could not start original EventScript_FldEffFlash".into());
                }
                self.native_field_tasks.pool.destroy(id);
            }
            _=>{}
        }
    }

    pub(super) fn tick_flash_banner_sprite(&mut self) {
        let cry=self.flash_banner.as_mut().and_then(|banner|banner.sprite().then_some(banner.mon));
        if let Some(mon)=cry.and_then(|i|self.party.get(i)) {
            let species=mon.species.clone();
            self.sfx.cry(&species,firered_data::cries::CryMode::Normal,0);
        }
    }
    pub(super) fn draw_flash_banner(&self,fb:&mut FrameBuffer,cam_x:i32,cam_y:i32) {
        let Some(banner)=&self.flash_banner else{return;};
        let mut objects=Self::transparent_field_layer();
        self.draw_field_sprites_with_priorities(&mut objects,cam_x,cam_y,None);
        let mon=self.party.get(banner.mon).and_then(|mon|self.pokedex.preview_icons_ref().unwrap_or(&self.icons)
            .front_for(&mon.species,mon.personality));
        banner.draw(fb,&objects,&self.flash_screen,mon.as_deref());
    }
    pub(super) fn flash_move_debug_state(&self)->serde_json::Value {
        serde_json::json!({"menu":match &self.flash_menu {None=>None,Some(FlashMenu::Closing(_))=>Some("closing"),
            Some(FlashMenu::Dispatch(_))=>Some("dispatch"),Some(FlashMenu::Returning(_, _))=>Some("returning")},
            "pose":self.flash_player_pose,"banner":self.flash_banner.as_ref().map(|b|b.debug_state()),
            "tasks":self.native_field_tasks.pool.slots.iter().enumerate().filter(|(_,t)|t.active&&matches!(t.function,
                Function::FlashShowMon|Function::FieldMoveBanner|Function::FlashUpdate|Function::FlashWait))
                .map(|(id,t)|serde_json::json!({"id":id,"function":format!("{:?}",t.function),"data":t.data})).collect::<Vec<_>>()})
    }
}
