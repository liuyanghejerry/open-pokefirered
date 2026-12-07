//! Continue's Quest Log field owner. The recorded world is temporary RAM;
//! the final scene reloads the ordinary persistent slot through storage.
use super::*;
use crate::quest_log_playback::{Effect, Phase, QuestLogPlayback};
use crate::quest_log_playback_render::QuestLogGraphics;
use crate::fade::{FadeColor, PaletteFade};

#[derive(Clone, Copy, Debug)]
enum Load { Scene(u8, u8), Saved }

pub(super) struct PlaybackField {
    pending: Option<Load>,
    pub(crate) graphics: QuestLogGraphics,
    fade: Option<PaletteFade>,
    pub(super) visible_fade: u8,
    pub(super) visible_obj_fade: u8,
    pub(super) weather_darken: bool,
    pub(super) tint: u8,
    pub(super) tone: u8,
    pub music_disabled: bool,
    pub(super) disable_stairs: bool,
    pub(super) wild_disabled: bool,
    physical: InputState,
    raw_input: [u8; 4],
    tasks_ran: bool,
    sprite_ran: bool,
    avatar: crate::quest_log_avatar::QuestLogAvatar,
    pub(super) player_graphics: Option<u8>,
    pub(super) sprite_offset: (i16,i16),
    vs_effect: Option<u8>,
    auto_scroll_timer: u8,
    pub(super) aborted_display: bool,
    error: Option<String>,
    reads: u32,
    loads: u32,
}
impl Default for PlaybackField {
    fn default() -> Self {
        Self { pending: None, graphics: QuestLogGraphics::new(), fade: None,
            visible_fade: 0, visible_obj_fade: 0, weather_darken: false, tint: 0, tone: 0, music_disabled: false, disable_stairs: false,
            wild_disabled: false, physical: InputState::new(), raw_input: [0;4],
            tasks_ran: false, sprite_ran: false, avatar: crate::quest_log_avatar::QuestLogAvatar::new(),
            player_graphics: None, sprite_offset:(0,0), vs_effect:None, auto_scroll_timer:0, aborted_display: false, error: None, reads: 0, loads: 0 }
    }
}

impl FireRedGame {
    pub(crate) fn start_continue_playback_or_warp(&mut self, save: &SaveState) -> bool {
        // TryStartQuestLogPlayback runs before CB2_ContinueSavedGame. Do not
        // execute the saved map's scripts/roamer/one-use warp before a replay.
        let start_types = save.quest_log.as_ref().map_or([0; 4], |s| s.start_types());
        let Some(owner) = QuestLogPlayback::new(start_types) else {
            if save.continue_game_warp_status && save.continue_game_warp.and_then(|w| w.map()).is_some() {
                self.load_save(save);
                return true;
            }
            return false;
        };
        self.restore_save_components(save);
        self.quest_log_field = Default::default();
        self.quest_log_playback = Some(Box::new(owner));
        self.apply_quest_log_effects();
        true
    }

    pub(crate) fn start_continue_playback_or_warp_owned(
        &mut self,
        save: Box<SaveState>,
    ) -> Result<(), Box<SaveState>> {
        let start_types = save.quest_log.as_ref().map_or([0; 4], |s| s.start_types());
        let Some(owner) = QuestLogPlayback::new(start_types) else {
            if save.continue_game_warp_status
                && save.continue_game_warp.and_then(|w| w.map()).is_some()
            {
                self.load_save(&save);
                return Ok(());
            }
            return Err(save);
        };
        self.restore_save_components(&save);
        drop(save);
        self.quest_log_field = Default::default();
        self.quest_log_playback = Some(Box::new(owner));
        self.apply_quest_log_effects();
        Ok(())
    }

    /// CB2_ContinueSavedGame, followed by ReturnToFieldLocal states 0–3.
    /// Rebuilding the objects takes three VBlanks and InitViewGraphics four.
    pub(crate) const LOCAL_CONTINUE_VBLANKS: u8 = 1 + 3 + 1 + 4 + 1;

    pub(crate) fn finish_local_continue(&mut self, save: &SaveState) {
        self.load_save(save);
        if let Some(popup) = self.native_field_tasks.map_name_popup.as_mut() {
            popup.wait_for_resume_tiles();
        }
        self.start_saved_field_warp_exit(true, true);
    }

    /// CommitQuestLogWindow1 puts only the bottom bar's tilemap back after
    /// clearing field window0; the existing Quest Log resource owns publication.
    pub(super) fn native_commit_quest_log_window1(&mut self) {
        self.quest_log_field.graphics.apply(&crate::quest_log_playback::GraphicsEvent::CommitBottomBar);
    }
    pub(super) fn quest_log_state(&self) -> u8 {
        self.quest_log_playback.as_ref().map_or_else(
            || self.quest_log_recording.as_ref().map_or(0, |r| r.state()), |q| q.quest_state())
    }

    pub(super) fn quest_log_playback_vblank(&mut self) {
        if self.quest_log_playback.is_some() {
            self.quest_log_field.graphics.vblank();
            if let Some(fade) = &self.quest_log_field.fade {
                self.quest_log_field.visible_fade = fade.bg_coeff();
                self.quest_log_field.visible_obj_fade = fade.obj_coeff();
            } else if let Some(WarpAnim {kind:WarpKind::DefaultExit{fade,..},..})=&self.warp_anim {
                self.quest_log_field.visible_fade=fade.bg_coeff();
                self.quest_log_field.visible_obj_fade=fade.obj_coeff();
            } else {
                self.quest_log_field.visible_fade=0;
                self.quest_log_field.visible_obj_fade=0;
            }
        }
    }

    pub(super) fn quest_log_palette_active(&self) -> bool {
        if let Some(fade)=&self.quest_log_field.fade {return fade.active();}
        self.screen_fade.is_some() || self.warp_anim.is_some()
    }

    #[inline(never)]
    pub(super) fn quest_log_loader_callback(&mut self) -> bool {
        if self.quest_log_playback.is_none() { return false; }
        if self.quest_log_field.error.is_some() { return true; }
        let Some(load) = self.quest_log_field.pending.take() else { return false; };
        self.quest_log_field.loads += 1;
        let result = match load {
            Load::Scene(index, start_type) => self.load_quest_log_scene(index, start_type),
            Load::Saved => self.load_saved_quest_log_field(),
        };
        if let Err(error) = result { self.quest_log_field.error = Some(error); }
        self.apply_quest_log_effects();
        true
    }

    #[inline(never)]
    fn load_saved_quest_log_field(&mut self) -> Result<(), String> {
        // Read the platform's fixed slot again. No scene-mutated RAM
        // copy may substitute for a lost or unreadable persistent slot.
        self.quest_log_field.reads += 1;
        #[cfg(target_os = "none")]
        {
            self.quest_log_field.graphics.release_heap();
            self.quest_log.clear_heap();
            self.registry.prune_except(&[]);
            if self.map.can_suspend_during_battle() {
                self.map.release_heap_buffers();
            }
            self.events.objects = Vec::new();
            self.events.warps = Vec::new();
            self.events.coord_events = Vec::new();
            self.events.bg_events = Vec::new();
            self.events.connections = Vec::new();
            self.events.mart = Vec::new();
            self.events.marts = Default::default();
            self.npcs = Vec::new();
            self.native_free_field_message_windows();
        }
        let state = self
            .save_slot
            .read_state_boxed()
            .ok_or_else(|| "Quest Log: saved slot is unavailable".to_string())??;
        self.restore_quest_log_saved_field(&state);
        Ok(())
    }

    #[inline(never)]
    fn restore_quest_log_saved_field(&mut self, state: &SaveState) {
        let owner = self.quest_log_playback.take();
        let field = Box::new(std::mem::take(&mut self.quest_log_field));
        let policy = Box::new(std::mem::take(&mut self.quest_log_event_policy));
        self.load_save(state);
        self.quest_log_event_policy = *policy;
        self.quest_log_playback = owner;
        self.quest_log_field = *field;
        self.quest_log_field.avatar=Default::default();self.quest_log_field.player_graphics=None;
        self.quest_log_field.vs_effect=None;self.quest_log_field.sprite_offset=(0,0);
        self.quest_log_field.tint = 2;
        self.quest_log_field.tone = 16;
        self.start_quest_log_warp_exit(true);
        self.help.enabled = 0;
        self.reset_map_name_popup();
        let context = self.quest_log_text_context();
        let text = firered_data::quest_log::text::saved_game_at_location(
            firered_data::quest_log::native_map_section(self.map.name()).unwrap_or(0), &context);
        if let Some(q) = &mut self.quest_log_playback {
            match text {
                Ok(text) => q.set_saved_location_text(text.bytes),
                Err(error) => { self.quest_log_field.error = Some(format!("{error:?}")); return; }
            }
            q.saved_field_started();
        }
    }

    #[inline(never)]
    fn load_quest_log_scene(&mut self, index: u8, start_type: u8) -> Result<(),String> {
        use firered_data::quest_log_objects::{ObjectFlag as F, RestoreTemplate};
        use firered_data::field_objects::{FieldObjectSnapshot, FieldElevationSnapshot,
            FieldBehaviorSnapshot, AuxiliaryObjectSnapshot, CameraObjectSnapshot};
        let scene = Box::new(
            self.quest_log
                .scenes()
                .get(usize::from(index))
                .ok_or("Quest Log scene index out of bounds")?
                .clone(),
        );
        let snapshot = Box::new(scene.snapshot());
        let numeric = (u16::from(snapshot.map_group)<<8) | u16::from(snapshot.map_num);
        let name = firered_data::rom_maps::ROM_MAPS.iter().find(|r|r.2==numeric)
            .map(|r|r.0).ok_or_else(||format!("Quest Log unknown map {numeric:04x}"))?;
        self.quest_log_field.avatar=Default::default();self.quest_log_field.player_graphics=None;
        self.quest_log_field.vs_effect=None;self.quest_log_field.sprite_offset=(0,0);
        self.quest_log_field.aborted_display=false;
        self.script_run = None; self.script_overlay = None; self.dialogue = None;
        // Both CB2_SetUpOverworldForQLPlayback variants call ScriptContext_Init.
        // Its global context is reset independently of the EWRAM command scratch.
        self.native_script.primary = Default::default();
        self.native_script.status = native_script_game::Status::Shutdown;
        self.native_script.error = None;
        self.menu = None; self.pc_menu = None; self.multichoice = None;
        // LoadMap_QLPlayback state0 initializes the actual field window/printer.
        self.native_init_field_message_box();
        self.movements.clear();
        self.script_lock = false; self.script_lock_all = false; self.script_lock_owner = None;
        self.warp_anim = None; self.screen_fade = None; self.cutscene = None;
        self.player_script_dir = None; self.player_in_place = None;
        self.reset_camera_events(); self.clear_grass_rustles();
        self.bag = Default::default(); self.pc_items = Default::default();
        #[cfg(target_os = "none")]
        let next_map = {
            if self.map.can_suspend_during_battle() {
                self.map.release_heap_buffers();
            }
            self.events.objects = Vec::new();
            self.events.warps = Vec::new();
            self.events.coord_events = Vec::new();
            self.events.bg_events = Vec::new();
            self.events.connections = Vec::new();
            self.events.mart = Vec::new();
            self.events.marts = Default::default();
            self.npcs = Vec::new();
            self.registry.prune_except(&[name]);
            let m = self.registry.take_or_load(name);
            self.registry.prune_except(&[]);
            m
        };
        #[cfg(not(target_os = "none"))]
        let next_map = self.registry.get(name).clone();
        let default_layout_id = next_map.layout_id();
        let mut rematches = *self.trainer_rematches.bytes();
        let layout = scene.restore_state(&mut self.flags, &mut self.vars,
            &mut rematches, default_layout_id);
        self.trainer_rematches = firered_data::rematches::TrainerRematches::from_bytes(rematches);
        // Derive readable mirrors from the restored native flags, rather than
        // letting future story flags make old scenes appear already completed.
        let flags = self.flags.saved_names();
        self.story_flags.clear(); self.defeated_trainers.clear(); self.picked_items.clear();
        for flag in flags { self.set_flag(&flag); }
        self.running_shoes = self.flags.get("FLAG_SYS_B_DASH")==Some(true);
        self.got_bike = self.flags.get("FLAG_GOT_BICYCLE")==Some(true);
        self.reset_quest_log_pokemon_counts();
        self.vars.reset_specials();
        self.map = next_map;
        // LoadMap_QLPlayback state0: only NORMAL restores VAR_QLBAK_MAP_LAYOUT.
        // WARP runs LoadMapFromWarp with the header default, then OnTransition.
        let warp_load=start_type==2; // original QL_START_WARP
        if !warp_load && !self.map.apply_layout(layout) {
            return Err(format!("Quest Log unknown layout {layout}"));
        }
        self.events = MapEvents::parse(self.map.events_json()).map_err(|e|e.to_string())?;
        #[cfg(target_os = "none")]
        self.prune_map_registry_working_set();
        self.object_templates.load_header(name);
        self.location_warp_id=snapshot.warp_id;
        self.field_weather=crate::field_weather::weather_code(GameMap::native_weather(name));
        self.saved_weather=Some(self.field_weather);
        if warp_load {
            // Original ClearTempFieldEventData and map-load preparation occur
            // after scene flags/vars are copied, before OnTransition.
            self.vars.clear_temp();
            self.clear_temp_flags();
            self.object_template_writes.clear();
            self.wild_encounter.reset();
            self.reset_trainer_rematches();
            self.saved_bgm=None;
            let entry=if snapshot.warp_id>=0 {
                self.events.warp_tile(snapshot.warp_id as usize)
                    .unwrap_or((i32::from(snapshot.x),i32::from(snapshot.y)))
            } else {(i32::from(snapshot.x),i32::from(snapshot.y))};
            let previous=self.transition_player_coords.replace(entry);
            self.run_map_script_now(name,"on_transition");
            self.transition_player_coords=previous;
            self.try_regenerate_renewable_items();
            self.field_weather=self.saved_weather.unwrap();
        }
        self.weather_gamma=crate::field_weather::GammaClock::settled(self.field_weather);
        // Native state1 QL_InitSceneObjectsAndActions overwrites the template
        // coordinates/movement/elevation and live objects AFTER state0 scripts.
        for (template, recorded) in self.object_templates.slots_mut().iter_mut().zip(snapshot.templates) {
            let mut bytes = template.bytes();
            let (x,y) = recorded.position();
            bytes[4..6].copy_from_slice(&x.to_le_bytes());
            bytes[6..8].copy_from_slice(&y.to_le_bytes());
            bytes[8] = recorded.elevation(); bytes[9] = recorded.movement_type();
            *template = firered_data::object_templates::Template::from_bytes(bytes);
        }
        let templates = std::array::from_fn::<_,64,_>(|i| {
            let t = self.object_templates.slots()[i]; let b=t.bytes(); let (x,y)=t.position();
            RestoreTemplate {local_id:t.local_id(),x,y,range_x:b[10]&15,range_y:b[10]>>4}
        });
        let restored: Vec<_> = scene.objects().map(|r|r.restore(&templates,|x,y|
            virtual_grid_behavior(&self.map,&self.events,&self.registry,i32::from(x)-7,i32::from(y)-7) as u8)).collect();
        let mut field_objects=Vec::new(); let mut auxiliary=AuxiliaryObjectSnapshot::default();
        let mut player_slot=None;
        for (slot,r) in restored.iter().enumerate() {
            let s=r.state; if !s.flag(F::Active) {continue;}
            let pos=(i32::from(s.x)-7,i32::from(s.y)-7);
            let initial=(i32::from(r.initial.0)-7,i32::from(r.initial.1)-7);
            let previous=(i32::from(r.previous.0)-7,i32::from(r.previous.1)-7);
            let elevation=FieldElevationSnapshot {current:s.current_elevation,previous:s.previous_elevation,
                previous_coords:previous,fixed_priority:s.fixed_priority,
                behaviors:Some(FieldBehaviorSnapshot {current:r.current_metatile_behavior,previous:s.previous_metatile_behavior})};
            let facing=s.facing_direction.saturating_sub(1);
            if s.local_id==255 {
                player_slot=Some(slot);
                self.actor.set_facing_locked(false); self.actor.place(pos.0,pos.1,Self::field_direction(facing));
                auxiliary.player_graphics_id=Some(s.graphics_id);
                auxiliary.player_facing_locked=s.flag(F::FacingDirectionLocked);
                auxiliary.player_inanimate=Some(s.flag(F::Inanimate));
                auxiliary.player_movement_direction=Some(facing);
                auxiliary.player_elevation=Some(elevation);
                auxiliary.player_invisible=s.flag(F::Invisible);
            } else if s.local_id==127 {
                let camera=CameraObjectSnapshot {object_slot:slot as u8,map:name.into(),initial,current:pos,facing,
                    facing_locked:s.flag(F::FacingDirectionLocked),inanimate:Some(s.flag(F::Inanimate)),elevation:Some(elevation)};
                if auxiliary.camera.is_none() {auxiliary.camera=Some(camera);} else {auxiliary.additional_cameras.push(camera);}
            } else {
                let object_map=(u16::from(s.map_group)<<8)|u16::from(s.map_num);
                let object_name=firered_data::rom_maps::ROM_MAPS.iter().find(|r|r.2==object_map)
                    .map(|r|r.0).ok_or("Quest Log unknown object map")?;
                field_objects.push(FieldObjectSnapshot {object_slot:Some(slot as u8),map:object_name.into(),local_id:u16::from(s.local_id),
                    sprite_name:String::new(),graphics_id:Some(s.graphics_id),elevation:Some(elevation),
                    movement_type:firered_data::object_templates::movement_type_name(s.movement_type).unwrap_or("MOVEMENT_TYPE_NONE").into(),
                    initial,current:pos,range:(i32::from(r.range.0),i32::from(r.range.1)),facing,
                    facing_locked:s.flag(F::FacingDirectionLocked),inanimate:Some(s.flag(F::Inanimate)),original_direction:facing,
                    invisible:false,sprite_invisible:Some(s.flag(F::Invisible)),
                    trainer_type:match s.trainer_type {1=>"TRAINER_TYPE_NORMAL",2=>"TRAINER_TYPE_SEE_ALL_DIRECTIONS",3=>"TRAINER_TYPE_BURIED",_=>"TRAINER_TYPE_NONE"}.into(),
                    trainer_range:s.trainer_range_berry_tree_id,direction_sequence_index:usize::from(s.direction_sequence_index)});
            }
        }
        if player_slot.is_none() {
            return Err("Quest Log scene has no active player object".into());
        }
        self.restore_field_objects(&field_objects); self.restore_auxiliary_objects(&auxiliary);
        // Rebuild the physical pool in its original 16-slot order, including a
        // player occupying a nonzero slot and retained inactive components.
        self.object_slots=[None;16];
        for (slot,r) in restored.iter().enumerate() {
            let s=r.state; self.quest_log_object_components[slot]=Some(s);
            if !s.flag(F::Active) {continue;}
            let owner=if s.local_id==255 {Some(ObjectSlotOwner::Player)} else if s.local_id==127 {
                self.camera_events.iter().position(|c|c.active && firered_data::rom_maps::map_numeric_of(&c.map)==Some((u16::from(s.map_group)<<8)|u16::from(s.map_num))).map(ObjectSlotOwner::Camera)
            } else {self.npcs.iter().position(|n|n.active && n.local_id_num==u16::from(s.local_id)
                && firered_data::rom_maps::map_numeric_of(&n.object_map)==Some((u16::from(s.map_group)<<8)|u16::from(s.map_num))).map(ObjectSlotOwner::Npc)};
            if let Some(owner)=owner { self.set_object_slot(slot,owner); }
            self.object_copyable_movements[slot]=s.anim_id;
            self.object_invisible[slot]=s.flag(F::Invisible);
            self.object_offscreen[slot]=s.flag(F::OffScreen);
            self.object_animation_pause_backups[slot]=firered_data::object_events::AnimationPause {
                anim:s.flag(F::SpriteAnimPausedBackup),affine:s.flag(F::SpriteAffineAnimPausedBackup)};
            self.object_jump_landing_disabled[slot]=s.flag(F::DisableJumpLandingGroundEffect);
            self.object_coordinates[slot].current=(s.x,s.y);
            self.object_coordinates[slot].previous=r.previous;
            self.object_coordinates[slot].initial=r.initial;
        }
        self.reset_map_name_popup(); self.camera_locked=false; self.center_camera(); self.camera.update(0.0);
        // State2 ResumeMap starts with ResetTasks, after recorded objects load.
        // Movement program pointers live outside the shared task pool and survive.
        self.native_field_tasks.reset();
        self.reset_field_sprites();
        let commands=firered_data::quest_log::decode_script(scene.script()).commands;
        self.quest_log_event_policy.update_last_departed_from_commands(&commands);
        if let Some(q)=&mut self.quest_log_playback {
            q.install_scene_commands(&commands).map_err(|e|format!("{e:?}"))?;
        }
        self.run_map_script_now(name,"on_load");
        self.run_map_script_now(name,"on_resume");
        self.recreate_field_object_sprites();
        self.run_map_script_now(name,"on_return_to_field");
        self.init_field_camera_helper(); self.seed_return_ground_effects();
        self.tileset_anim_counters.clear(); self.set_help_context_for_map();
        self.quest_log_field.tint=1; self.quest_log_field.tone=16;
        self.fade_level=0.0;
        self.start_quest_log_warp_exit(start_type!=2);
        if let Some(q)=&mut self.quest_log_playback { q.scene_started(); q.draw_header_if_playback(); }
        Ok(())
    }

    fn start_quest_log_warp_exit(&mut self, disable_stairs: bool) {
        self.start_saved_field_warp_exit(disable_stairs, false);
    }

    fn start_saved_field_warp_exit(&mut self, disable_stairs:bool, resume_from_black:bool) {
        self.quest_log_field.fade=None;
        self.quest_log_field.visible_fade=0;
        self.quest_log_field.disable_stairs=disable_stairs;
        let name=self.map.name().to_string(); let (x,y)=self.actor.tile();
        let mut warp=WarpAnim {kind:WarpKind::Fade,stage:0,frame:0,door:(x,y),
            dest:(name,x,y),dest_warp_id:self.location_warp_id,offset:(0,0),forest:None,weather_fade:None};
        let from_type = if resume_from_black { GameMap::map_type(self.map.name()) } else { "MAP_TYPE_ROUTE" };
        self.start_default_warp_exit(&mut warp,from_type);
        if resume_from_black {
            // ReturnToFieldLocal runs the field callback in state 3. Its
            // final loader callback installs VBlank and CB2_Overworld before
            // the regular field palette updates take over.
            warp.stage = 2;
        }
        self.quest_log_field.disable_stairs=false;
        self.warp_anim=Some(warp);
    }

    fn reset_quest_log_pokemon_counts(&mut self) {
        let placeholder=self.create_scripted_mon("RATTATA",1,None);
        let (party,boxes)=firered_data::quest_log::scene_pokemon_counts(&self.vars);
        let (party,boxes)=(usize::from(party).min(6),usize::from(boxes).min(420));
        if self.party.len()>party {
            let difference=self.party.len()-party;
            for i in 0..difference {let slot=5-i;if slot<self.party.len(){self.party.remove(slot);}}
        }
        else if self.party.len()<party {
            if let Some(b)=self.pc_boxes.first_mut() {for slot in 0..5 {b.remove_slot(slot);}}
            self.party.resize(party,placeholder.clone());
        }
        let mut count=self.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>();
        for b in &mut self.pc_boxes {for slot in 0..30 {
            if count>boxes && b.get_slot(slot).is_some() {b.remove_slot(slot);count-=1;}
            else if count<boxes && b.get_slot(slot).is_none() {let _=b.insert_slot(slot,placeholder.clone());count+=1;}
        }}
    }

    fn quest_log_text_context(&self) -> firered_data::quest_log::text::TextContext {
        let mut context=firered_data::quest_log::text::TextContext::from_names(&self.player_name,&self.rival_name,
            &std::array::from_fn(|i|self.pc_boxes.get(i).map(|b|b.name.clone()).unwrap_or_else(||format!("BOX{}",i+1))),
            std::array::from_fn(|i|self.has_flag(&format!("FLAG_BADGE0{}_GET",i+1))));
        context.celadon_department_store=self.map.name().starts_with("CeladonCity_DepartmentStore");
        context.female=self.player_female;
        context
    }

    #[inline(never)]
    pub(super) fn quest_log_cb1(&mut self, keys:&InputState) -> Option<InputState> {
        let Some(q)=self.quest_log_playback.as_ref() else {return None;};
        if matches!(q.phase(),Phase::LoadingScene|Phase::LoadingSavedField) {return Some(InputState::new());}
        self.quest_log_field.physical=keys.clone(); self.quest_log_field.tasks_ran=false;self.quest_log_field.sprite_ran=false;
        // CB1_Overworld selects recorded input only while actions run or the
        // state is QL_STATE_PLAYBACK. The final scene uses real field input:
        // its WaitFieldUnlock task may be waiting for an automatic map script
        // whose dialogue needs A/B. Keep physical task input fresh above.
        if q.action_state()!=crate::quest_log::PlaybackState::Running && q.quest_state()!=2 {
            return None;
        }
        let locked=self.field_controls_locked();
        self.quest_log_playback.as_mut().unwrap().actions_before_field_input(keys,locked);
        self.apply_quest_log_effects();
        let raw=self.quest_log_playback.as_ref().unwrap().field_input();
        self.quest_log_field.raw_input=raw;
        let processed=!locked && self.quest_log_state()==2
            && self.process_quest_log_field_input(raw);
        let context=self.quest_log_text_context();
        let active=self.quest_log_palette_active();
        if (!locked && !processed) || self.quest_log_playback.as_ref().unwrap().is_ending() {
            let mut formatter=|c:&firered_data::quest_log::Command,r:u8|
                firered_data::quest_log::text::format_event(c,r,&context).map(|t|t.bytes).map_err(|e|format!("{e:?}"));
            self.quest_log_playback.as_mut().unwrap().run_quest_log_callback(active,&mut formatter);
            self.apply_quest_log_effects();
        }
        self.quest_log_playback.as_mut().unwrap().clear_field_input();
        Some(InputState::new())
    }

    fn queue_quest_log_actions(&mut self) {
        let Some(q)=&mut self.quest_log_playback else {return;};
        if q.quest_state()!=2 || q.phase()!=Phase::Scene {return;}
        let actions:Vec<_>=(0..=255u8).filter_map(|local|q.take_movement(local).map(|m|(local,m))).collect();
        let graphics=q.take_graphics(0);
        for (local,action) in actions {
            let owner=if local==0 {Some(ObjectSlotOwner::Player)} else {
                self.npcs.iter().position(|n|n.active && n.local_id_num==u16::from(local)).map(ObjectSlotOwner::Npc)
            };
            let Some(owner)=owner else {continue;};
            let Some(slot)=self.object_slot_for(owner) else {continue;};
            // Native SetHeldMovement rejects a currently active held action.
            if self.object_held[slot]==Some(HeldMovement::Running) {continue;}
            static NAMES:std::sync::OnceLock<Vec<Option<String>>>=std::sync::OnceLock::new();
            let name=NAMES.get_or_init(||serde_json::from_str(include_str!("../../../assets/quest_log_playback/movement_actions.json")).unwrap())
                .get(usize::from(action)).and_then(Option::as_deref);
            let Some(instruction)=name.and_then(firered_data::movement::Instruction::parse) else {
                self.quest_log_field.error=Some(format!("Quest Log unsupported movement {action:02x}"));continue;
            };
            self.clear_held_owner(owner);
            let target=match owner {ObjectSlotOwner::Npc(i)=>Some(i),_=>None};
            let mut task=MovementTask::new(target,vec![instruction]);
            task.object_slot=Some((slot,self.object_slot_generation[slot],self.object_pool_epoch));
            self.object_held[slot]=Some(HeldMovement::Running); self.movements.push(task);
        }
        if let Some(graphics)=graphics {self.apply_quest_log_graphics(graphics);}
    }

    fn quest_log_avatar_inputs(&self) -> crate::quest_log_avatar::AvatarInputs {
        crate::quest_log_avatar::AvatarInputs {
            playback_state:self.quest_log_playback.as_ref().map_or(0,|q|q.action_state().native_code()),
            avatar_flags:if self.surfing {8}else if self.bike_riding {2}else{1},
            facing_direction:Self::saved_direction(self.actor.facing())+1,
            movement_direction:Self::saved_direction(self.actor.movement_direction())+1,
            vs_effect_active:self.quest_log_field.vs_effect.is_some(),
        }
    }

    fn apply_quest_log_graphics(&mut self, graphics:u8) {
        let input=self.quest_log_avatar_inputs();
        self.quest_log_field.avatar.transition(graphics,input);
        self.apply_quest_log_avatar_effects();
    }

    fn apply_quest_log_avatar_effects(&mut self) {
        use crate::quest_log_avatar::Effect as A;
        for effect in self.quest_log_field.avatar.take_effects() {
            match effect {
                A::SetGraphicsByState(state)=>{
                    let kind=match state {1=>"BIKE",2=>"SURF",4=>"FISH",_=>"NORMAL"};
                    let gender=if self.player_female {"GREEN"}else{"RED"};
                    self.quest_log_field.player_graphics=firered_data::object_graphics::ObjectGraphics::shared().num(&format!("OBJ_EVENT_GFX_{gender}_{kind}"));
                    self.player_animation_graphics=self.player_graphics_id();
                }
                A::TurnToMovementDirection=>{self.actor.set_facing(self.actor.movement_direction());self.face_player_animation();},
                A::SetAvatarStateMask(mask)=>{self.bike_riding=mask&2!=0;self.surfing=mask&8!=0;self.player_riding=self.surfing;},
                A::BikeClearState=>self.bike_state=BikeState::Normal,
                A::LockFieldControls=>self.script_lock=true,
                A::UnlockFieldControls=>self.script_lock=false,
                A::SetPreventStep(_)=>{}, // No pad-driven step is dispatched during playback.
                A::ClearHeldMovement=>self.clear_held_owner(ObjectSlotOwner::Player),
                A::EnableAnimation=>{self.player_animation.paused=false;self.player_inanimate=false;},
                A::StartSpriteAnimation(number)=>{self.player_animation.start(number);self.player_animation.paused=false;},
                A::ResetSpriteOffsets=>self.quest_log_field.sprite_offset=(0,0),
                A::StartSurfBlob|A::BobPlayerAndMon=>{self.surfing=true;self.update_surfing();},
                A::StartVsSeekerFieldEffect=>{
                    self.quest_log_field.vs_effect=Some(0);
                    self.freeze_rope_field();
                }
                A::UnfreezeObjects=>self.unfreeze_npcs(),
                A::CreateStopSurfingNoMusic{direction}=>self.create_stop_surf(Self::field_direction(direction.saturating_sub(1))),
            }
        }
    }

    fn quest_log_align_fishing(&mut self) -> bool {
        let db=firered_data::object_animation::ObjectAnimations::shared();
        let result=db.program(db.table_for_graphics(self.player_graphics_id(),&self.vars),self.player_animation.number);
        let Ok(program)=result else {self.player_animation_error=result.err();return false;};
        if let Err(error)=self.player_animation.advance(program,false) {self.player_animation_error=Some(error);return false;}
        self.quest_log_field.sprite_offset=(0,0);
        let mut index=usize::from(self.player_animation.command);
        if program.get(index).is_some_and(|p|p[0]==-1) {index=index.saturating_sub(1);}
        else {self.player_animation.delay=self.player_animation.delay.wrapping_add(1)&63;}
        let image=program.get(index).map_or(0,|p|p[0]);
        if matches!(image,1..=3) {self.quest_log_field.sprite_offset.0=if self.actor.facing()==Direction::Left {-8}else{8};}
        if image==5 {self.quest_log_field.sprite_offset.1=-8;}
        if matches!(image,10|11) {self.quest_log_field.sprite_offset.1=8;}
        self.player_animation.ended
    }

    fn quest_log_avatar_task(&mut self, priority:u8) {
        let inputs=self.quest_log_avatar_inputs();
        let mut avatar=std::mem::take(&mut self.quest_log_field.avatar);
        avatar.run_task_priority(priority,inputs,&mut ||self.quest_log_align_fishing());
        self.quest_log_field.avatar=avatar;
        self.apply_quest_log_avatar_effects();
    }

    fn quest_log_vs_effect_task(&mut self) {
        use firered_data::movement::{Instruction,Dir};
        match self.quest_log_field.vs_effect {
            Some(0)=>{
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                if self.held_state(ObjectSlotOwner::Player).is_none() {
                    self.player_vs_seeker_graphics=Some(match (self.player_female,self.bike_riding) {
                        (false,false)=>5,(false,true)=>6,(true,false)=>12,(true,true)=>13});
                    self.quest_log_field.player_graphics=None;
                    self.player_animation_graphics=self.player_graphics_id();self.player_animation=Default::default();
                    self.start_player_held_movement(Instruction::StartAnimInDirection);
                    self.quest_log_field.vs_effect=Some(1);
                }
            }
            Some(1) if self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished)=>{
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.player_vs_seeker_graphics=None;self.reset_player_animation();
                let dir=match self.actor.facing(){Direction::Down=>Dir::Down,Direction::Up=>Dir::Up,Direction::Left=>Dir::Left,Direction::Right=>Dir::Right};
                self.start_player_held_movement(Instruction::Face(dir));self.quest_log_field.vs_effect=Some(2);
            }
            Some(2) if self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished)=>{
                self.clear_finished_held_owner(ObjectSlotOwner::Player);self.quest_log_field.vs_effect=None;
            }
            _=>{}
        }
    }

    pub(super) fn quest_log_sprite_pass(&mut self) {
        if self.quest_log_playback.is_none() || self.quest_log_field.sprite_ran {return;}
        self.quest_log_field.sprite_ran=true;
        self.queue_quest_log_actions();
        // OverworldBasic still runs the live object's SpriteId callback while
        // Quest Log owns CB1. Task50-held movement is not in `movements`.
        if !self.movements.is_empty()
            || self.native_held_actions.iter().any(Option::is_some)
            || !self.dust.is_empty()
            || self.object_priority_ground_pending.iter().any(|p| *p)
            || self.camera_events.iter().any(|c| c.active && c.ground_spawn_pending)
        {
            let running=std::mem::take(&mut self.movements);
            self.movements=self.tick_movement_sprite_pass(running);
        }
    }

    /// True only when this callback returned from no-arrow RENDER_STATE_WAIT.
    /// The later Dialogue printer pass must not also consume its next glyph.
    pub(super) fn quest_log_auto_scroll(&mut self) -> bool {
        if self.quest_log_state()!=2 {return false;}
        let waiting=self.dialogue.as_ref().is_some_and(|d|d.box_landed()
            && (d.printer_waits_with_arrow() || d.wait_press));
        if !waiting {self.quest_log_field.auto_scroll_timer=0;return false;}
        if self.quest_log_field.auto_scroll_timer==50 {
            let mut returned_no_arrow_wait=false;
            if let Some(d)=&mut self.dialogue {
                returned_no_arrow_wait=d.wait_press;
                d.advance();
            }
            self.quest_log_field.auto_scroll_timer=0;
            returned_no_arrow_wait
        }else{self.quest_log_field.auto_scroll_timer+=1;false}
    }

    pub(super) fn quest_log_avoid_display(&mut self) -> bool {
        if self.quest_log_state()==1 {self.cut_quest_log_recording();return false;}
        let avoid=self.quest_log_playback.as_mut().is_some_and(|q|q.avoid_display(true));
        if avoid {self.quest_log_field.aborted_display=true;self.apply_quest_log_effects();}
        avoid
    }

    pub(super) fn quest_log_run_tasks(&mut self) {
        if self.quest_log_playback.is_none() || self.quest_log_field.tasks_ran {return;}
        self.quest_log_field.tasks_ran=true;
        self.quest_log_avatar_task(0);
        self.quest_log_vs_effect_task();
        for priority in [80,255] {
            let active=self.quest_log_palette_active();let locked=self.field_controls_locked();
            let keys=self.quest_log_field.physical.clone();
            self.quest_log_playback.as_mut().unwrap().run_task_priority(priority,&keys,active,locked);
            self.apply_quest_log_effects();
            if priority==255 {self.quest_log_avatar_task(255);}
        }
    }

    #[inline(never)]
    pub(super) fn finish_quest_log_frame(&mut self) {
        self.quest_log_run_tasks();
        self.quest_log_sprite_pass();
        if self.quest_log_playback.as_deref().is_some_and(QuestLogPlayback::is_done) {
            self.quest_log_playback = None;
            #[cfg(target_os = "none")]
            self.quest_log_field.graphics.release_heap();
        }
    }

    pub(super) fn quest_log_tick_palette(&mut self) {
        if let Some(fade)=&mut self.quest_log_field.fade {fade.tick();}
    }

    pub(super) fn apply_quest_log_effects(&mut self) {
        let Some(q)=&mut self.quest_log_playback else {return;};
        for effect in q.take_effects() {
            match effect {
                Effect::SetHelpEnabled(value)=>self.help.enabled=u8::from(value),
                Effect::SetWildEncountersDisabled(value)=>self.quest_log_field.wild_disabled=value,
                Effect::SetMapMusicChangesDisabled(value)=>self.quest_log_field.music_disabled=value,
                Effect::LoadScene{index,start_type}=>self.quest_log_field.pending=Some(Load::Scene(index,start_type)),
                Effect::LoadSavedField=>self.quest_log_field.pending=Some(Load::Saved),
                Effect::ReadSkippedScene{index}=>{
                    let commands=firered_data::quest_log::decode_script(self.quest_log.scenes()[usize::from(index)].script()).commands;
                    self.quest_log_event_policy.update_last_departed_from_commands(&commands);
                },
                Effect::FadeToBlack{delay}=>{
                    self.quest_log_field.fade=Some(PaletteFade::begin(i32::from(delay),0,16,FadeColor::Black,false));
                }
                Effect::BeginNormalFadeToBlack=>{
                    self.quest_log_field.fade=Some(PaletteFade::begin(0,0,16,FadeColor::Black,false));
                }
                Effect::LockFieldControls=>self.script_lock=true,
                Effect::UnlockFieldControls=>self.script_lock=false,
                Effect::FreezeObjects=>{for owner in self.object_slots.into_iter().flatten(){self.freeze_object_animation(owner);}},
                Effect::StopPlayerAndEnforceLookDirection=>{
                    self.clear_held_owner(ObjectSlotOwner::Player);self.face_player_animation();self.walk_moving=false;
                }
                Effect::ClearPlayerHeldMovementAndUnfreezeObjects=>{
                    self.clear_held_owner(ObjectSlotOwner::Player);self.unfreeze_npcs();
                }
                Effect::RestoreMapMusic=>{self.quest_log_field.music_disabled=false;self.play_special_map_music();},
                Effect::ShowMapNamePopup=>self.show_map_name_popup(),
                Effect::SetTintMode(value)=>self.quest_log_field.tint=value,
                Effect::Graphics(event)=>self.quest_log_field.graphics.apply(&event),
                Effect::RestorePaletteTint{tone}=>self.quest_log_field.tone=tone,
                Effect::RestoreUnfadedPaletteBackup=>{self.quest_log_field.tone=0;self.quest_log_field.weather_darken=false;},
                Effect::SlightlyDarkenSomePals=>self.quest_log_field.weather_darken=true,
                Effect::SetAutoScroll(enabled)=>self.native_set_text_auto_scroll(enabled),
                Effect::DestroyAbortedDisplay=>{self.abort_field_picture_display();self.quest_log_field.aborted_display=false;self.script_run=None;self.script_lock=false;self.unfreeze_npcs();},
                Effect::UnreadableEvent{reason,..}=>self.note_script_gap(&format!("quest_log_event_{reason}")),
            }
        }
    }

    fn quest_log_tint_color(color:Rgba,tone:u8) -> Rgba {
        if tone==0 {return color;}
        let values=[i32::from(color.r>>3),i32::from(color.g>>3),i32::from(color.b>>3)];
        let gray=(76*values[0]+151*values[1]+29*values[2])>>8;
        let channel=|value:i32| {let value=value+((i32::from(tone)*(gray-value))>>4);((value<<3)|(value>>2)) as u8};
        Rgba::new(channel(values[0]),channel(values[1]),channel(values[2]),color.a)
    }

    pub(super) fn quest_log_palette_color(&self, mut color:Rgba, index:usize) -> Rgba {
        if self.quest_log_playback.is_none() {return color;}
        let bank=index/16;
        if self.quest_log_field.weather_darken && matches!(self.field_weather,3|4|5|11|13)
            && (bank<13 || matches!(bank,17|22..=25|27..=31)) {
            color=crate::fade::blend_rgb(color,FadeColor::Black,3);
        }
        if self.quest_log_field.tint!=0 && ((1..224).contains(&index)||index>=256) {
            color=Self::quest_log_tint_color(color,self.quest_log_field.tone);
        }
        color
    }

    pub(super) fn quest_log_gamma_color(&self,color:Rgba,kind:crate::field_weather::GammaType,gamma:u8) -> Rgba {
        if self.quest_log_field.tint==2 {color} else {crate::field_weather::colour(color,kind,gamma)}
    }

    pub(super) fn quest_log_fade_coeffs(&self) -> Option<(u8,u8)> {
        self.quest_log_playback.as_ref()?;
        Some((self.quest_log_field.visible_fade,self.quest_log_field.visible_obj_fade))
    }

    pub(super) fn quest_log_fade_color(&self,color:Rgba,is_obj:bool) -> Option<Rgba> {
        let (bg,obj)=self.quest_log_fade_coeffs()?;
        Some(crate::fade::blend_rgb(color,FadeColor::Black,if is_obj {obj}else{bg}))
    }

    #[cfg(test)]
    fn quest_log_tint_world(&self, fb:&mut FrameBuffer) {
        if self.quest_log_playback.is_none() || self.quest_log_field.tint==0 {return;}
        for pixel in fb.data.chunks_exact_mut(4) {
            let color=Self::quest_log_tint_color(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]),self.quest_log_field.tone);
            pixel.copy_from_slice(&[color.r,color.g,color.b,color.a]);
        }
    }

    pub(super) fn draw_quest_log_playback(&self, fb:&mut FrameBuffer) {
        if self.quest_log_playback.is_none() {return;}
        if self.quest_log_field.pending.is_some() || self.quest_log_field.error.is_some() {fb.clear(Rgba::BLACK);return;}
        let mut palette=[0u16;512];
        for (target,source) in palette[240..256].iter_mut().zip(crate::quest_log_playback_render::palette()) {
            let color=expand_5bit(source);
            let faded=self.quest_log_fade_color(color,false).unwrap_or(color);
            *target=u16::from(faded.r>>3)|(u16::from(faded.g>>3)<<5)|(u16::from(faded.b>>3)<<10);
        }
        self.quest_log_field.graphics.draw(fb,&palette);
    }

    pub(super) fn debug_quest_log_playback(&self) -> serde_json::Value {
        serde_json::json!({"controller":self.quest_log_playback.as_ref().map(|q|q.debug_state()),
            "pending":self.quest_log_field.pending.map(|p|format!("{p:?}")),
            "error":self.quest_log_field.error,"slot_reads":self.quest_log_field.reads,
            "loads":self.quest_log_field.loads,"music_disabled":self.quest_log_field.music_disabled,
            "wild_disabled":self.quest_log_field.wild_disabled,"tint":self.quest_log_field.tint,
            "tone":self.quest_log_field.tone,"fade":self.quest_log_field.visible_fade,
            "obj_fade":self.quest_log_field.visible_obj_fade,"avatar":self.quest_log_field.avatar.debug_state()})
    }
}

#[cfg(test)]
#[path = "quest_log_game/continue_input_tests.rs"]
mod continue_input_tests;

#[cfg(test)]
#[path = "quest_log_game/persistence_tests.rs"]
mod persistence_tests;

#[cfg(test)]
#[path = "quest_log_game/palette_tests.rs"]
mod palette_tests;

#[cfg(test)]
#[path = "quest_log_game/bank_color_tests.rs"]
mod bank_color_tests;

#[cfg(test)]
#[path = "quest_log_game/movement_timing_tests.rs"]
mod movement_timing_tests;

#[cfg(test)]
#[path = "quest_log_game/renewable_owner_tests.rs"]
mod renewable_owner_tests;

#[cfg(test)]
#[path = "quest_log_game/scene_reset_tests.rs"]
mod scene_reset_tests;
