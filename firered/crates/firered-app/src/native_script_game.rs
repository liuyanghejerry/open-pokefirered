//! Game-owned native script-call boundary for admitted field closures.
//! Decoded and saved RAM cursors share ScriptRun's primary return ownership.
//! Unconnected callbacks remain explicit errors; disappearance of an overlay
//! is never treated as ScriptContext_Enable.
use super::*;
use crate::field_tasks::Function;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Mode { Stopped, Bytecode, Native }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Status { Shutdown, Running, Waiting }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Predicate {
    Pause, Se, Fanfare, Cry, MapMusic, Movement, FreezePlayer, FreezeSelected,
    Palette, FieldMessage, Button, FieldEffect, Door, Picbox, Function(u32),
}
#[derive(Clone,Copy,Debug)]
pub(super) struct Context {pub mode:Mode,pub native:Option<Predicate>}
impl Default for Context {fn default()->Self {Self{mode:Mode::Stopped,native:None}}}
pub(super) struct NativeScript {
    pub primary:Context, pub immediate:Context, pub status:Status,
    pub pause:u16,pub moving_id:u16,pub moving_group:u16,pub moving_num:u16,
    pub field_effect:u16,pub button_immediate:bool,pub button_timer:u8,
    pub error:Option<String>,
    #[cfg(test)] pub fixture:Option<(&'static str,&'static firered_data::object_scripts::Script)>,
    #[cfg(test)] pub trace_object:Option<usize>,
    #[cfg(test)] pub observations:Vec<serde_json::Value>,
}
impl Default for NativeScript {
    fn default()->Self {Self{primary:Context::default(),immediate:Context::default(),
        status:Status::Shutdown,pause:0,moving_id:0,moving_group:0,moving_num:0,
        field_effect:0,button_immediate:false,button_timer:0,error:None,
        #[cfg(test)] fixture:None, #[cfg(test)] trace_object:None,
        #[cfg(test)] observations:Vec::new()}}
}
impl FireRedGame {
    pub(super) fn native_script_source(&self,label:&str)->Option<&'static firered_data::object_scripts::Script> {
        #[cfg(test)] if let Some((root,script))=self.native_script.fixture {
            if root==label {return Some(script);}
        }
        firered_data::object_scripts::get(label).or_else(||firered_data::object_scripts::get_trigger(label))
    }

    pub(super) fn native_trace_script_phase(&mut self,phase:&'static str) {
        #[cfg(test)] if let Some(object)=self.native_script.trace_object {
            let task=self.native_field_tasks.pool.slots.iter().find(|t|t.active&&t.function==Function::ScriptMovement);
            let object_px=match self.object_slots[object] {
                Some(ObjectSlotOwner::Npc(i))=>f64::from(self.npcs[i].px),
                Some(ObjectSlotOwner::Player)=>f64::from(self.actor.px()),
                Some(ObjectSlotOwner::Camera(i))=>f64::from(self.camera_events[i].position.0),None=>f64::NAN,
            };
            let mode=match self.native_script.primary.mode {Mode::Stopped=>0,Mode::Bytecode=>1,Mode::Native=>2};
            self.native_script.observations.push(serde_json::json!({"phase":phase,
                "locked":u8::from(self.script_lock),"scriptMode":mode,
                "scriptFinished":task.map_or(-1,|t|i32::from((t.data[0] as u16&1)!=0)),
                "playerHeld":u8::from(self.object_held[0].is_some()),
                "playerDone":u8::from(self.object_held[0]==Some(HeldMovement::Finished)),
                "boulderHeld":u8::from(self.object_held[object].is_some()),
                "boulderDone":u8::from(self.object_held[object]==Some(HeldMovement::Finished)),
                "object_px":object_px,"printed":self.vars.get("VAR_TEMP_4"),
                "error":self.native_script.error}));
        }
        #[cfg(not(test))] let _=phase;
    }
    fn native_script_context(&self)->Context {
        if self.immediate_script_context {self.native_script.immediate} else {self.native_script.primary}
    }
    fn native_script_context_mut(&mut self)->&mut Context {
        if self.immediate_script_context {&mut self.native_script.immediate} else {&mut self.native_script.primary}
    }
    pub(super) fn native_script_setup(&mut self) {
        *self.native_script_context_mut()=Context{mode:Mode::Bytecode,native:None};
        self.native_script.error=None;
        if !self.immediate_script_context {
            self.native_script.status=Status::Running;
            self.script_lock=true;
        }
    }
    fn native_script_setup_native(&mut self,predicate:Option<Predicate>) {
        let context=self.native_script_context_mut();context.mode=Mode::Native;context.native=predicate;
    }
    pub(super) fn native_script_stop(&mut self) {self.native_script.status=Status::Waiting;}
    /// Only real native return callbacks may call this. No Option/ready-to-draw
    /// heuristic or menu absence calls Enable in this bridge.
    pub(super) fn native_script_enable(&mut self) {
        self.native_script.status=Status::Running;self.script_lock=true;
    }
    pub(super) fn native_script_end(&mut self) {
        self.native_script_context_mut().mode=Mode::Stopped;
        if !self.immediate_script_context {
            self.native_script.status=Status::Shutdown;
            self.script_lock=false;self.script_lock_all=false;self.script_lock_owner=None;
        }
        // Stopping bytecode does not unfreeze ObjectEvents or destroy Task50.
    }
    pub(super) fn native_script_fault(&mut self,error:String) {
        self.note_script_gap(&error);self.native_script.error=Some(error);
        self.script_run=None;self.native_script_end();
    }
    /// Called before the existing decoded-command service takes ScriptRun.
    /// TRUE means this call may execute bytecode; a successful non-null native
    /// predicate only flips mode and always returns FALSE in this call.
    pub(super) fn native_script_begin_call(&mut self)->bool {
        if self.native_script.error.is_some() {return false;}
        if !self.immediate_script_context && self.native_script.status!=Status::Running {return false;}
        if !self.immediate_script_context {self.script_lock=true;}
        match self.native_script_context().mode {
            Mode::Stopped=>{self.script_run=None;self.native_script_end();false},
            Mode::Bytecode=>true,
            Mode::Native=>{
                let Some(predicate)=self.native_script_context().native else {
                    self.native_script_context_mut().mode=Mode::Bytecode;return true;
                };
                match self.native_script_poll(predicate) {
                    Ok(true)=>self.native_script_context_mut().mode=Mode::Bytecode,
                    Ok(false)=>{},
                    Err(error)=>self.native_script_fault(error),
                }
                false
            }
        }
    }
    fn native_script_poll(&mut self,predicate:Predicate)->Result<bool,String> {
        Ok(match predicate {
            Predicate::Pause=>{self.native_script.pause=self.native_script.pause.wrapping_sub(1);self.native_script.pause==0},
            Predicate::Se=>!self.sfx.native_se_playing(),
            Predicate::Fanfare=>!self.sfx.fanfare_task_active(),
            Predicate::Cry=>self.sfx.script_cry_finished(),
            Predicate::MapMusic=>return Err("unconnected IsBGMPausedOrStopped native BGM status (MapMusicMain.ready is a different predicate)".into()),
            Predicate::Movement=>{
                // Read the full shared globals at every poll; truncate only at
                // the original u8 object/map lookup API, not when arming.
                let group=self.native_script.moving_group as u8;
                let num=self.native_script.moving_num as u8;
                let map=firered_data::rom_maps::ROM_MAPS.iter()
                    .find(|(_,_,id)|*id==((u16::from(group)<<8)|u16::from(num))).map(|r|r.0);
                let slot=map.and_then(|map|self.movement_object_owner(map,self.native_script.moving_id))
                    .and_then(|owner|self.object_slot_for(owner));
                self.native_object_movement_finished(slot)?
            },
            Predicate::FreezePlayer|Predicate::FreezeSelected=>{
                self.native_freeze_finished(predicate==Predicate::FreezeSelected)
            },
            Predicate::Palette=>!self.move_deleter_return_palette_active().unwrap_or(self.screen_fade.is_some()),
            Predicate::Button=>{
                if self.native_field_message_keys().is_just_pressed(GbButton::A) || self.native_field_message_keys().is_just_pressed(GbButton::B) {true}
                else if self.quest_log_state()==2 {
                    if self.native_script.button_timer==120 {true}
                    else {self.native_script.button_timer=self.native_script.button_timer.wrapping_add(1);false}
                } else {false}
            },
            Predicate::FieldEffect=>match self.native_script.field_effect as u8 {
                25=>!self.poke_heal.is_some_and(|h|matches!(h.kind,HealEffect::Pokecenter) && h.effect_active()),
                62=>!self.poke_heal.is_some_and(|h|matches!(h.kind,HealEffect::HallOfFame) && h.effect_active()),
                68=>self.deoxys_rock_burst.is_none(),69=>self.photo_flash.is_none(),
                id=>return Err(format!("unconnected native FieldEffectActiveList owner {id}")),
            },
            Predicate::Door=>!self.scene_door.as_ref().is_some_and(|d|d.frame<SCENE_DOOR_FRAMES),
            Predicate::FieldMessage=>self.native_field_message.hidden(),
            Predicate::Picbox=>self.field_picture_task(field_picture_game::Kind::Mon).is_none(),
            Predicate::Function(pointer)=>return Err(format!("unsupported real gotonative function 0x{pointer:08x}")),
        })
    }
    /// Intercept only source-defined native setup / global Stop commands. Other
    /// commands retain the current decoded Game command implementation. Missing
    /// UI callback services remain explicit, not successful native no-ops.
    pub(super) fn native_script_command(&mut self,run:&mut ScriptRun,
        command:&str, arguments:&[&str])->Option<ScriptFlow>
    {
        let arg=|i:usize|arguments.get(i).copied().unwrap_or("");
        #[cfg(test)] if command=="__oracle_emit_message" {
            // Exact external EmitMessage leaf in original movement oracle:
            // writes a marker, StopScript, then TRUE. This is NOT ScrCmd_end
            // (original end returns FALSE and shuts primary down in this call).
            self.vars.set("VAR_TEMP_4",1);
            self.native_script_context_mut().mode=Mode::Stopped;
            run.frames.clear();return Some(ScriptFlow::Wait);
        }
        let predicate=match command {
            "animateflash"=>{
                let target=match native_halfword(arg(0)) {Ok(n) if (n as u8)<=4=>n as u8,
                    _=>{self.native_script_fault(format!("invalid animateflash level {}",arg(0)));return Some(ScriptFlow::Done);}};
                self.flash_screen.animate(&mut self.native_field_tasks.pool,target);
                self.script_lock=true;
                self.native_script_stop();run.wait=ScriptWait::None;return Some(ScriptFlow::Wait);
            },
            "setflashlevel"=>{let level=self.var_value(arg(0));self.flash_screen.set_level(level);return Some(ScriptFlow::Continue);},
            "delay"|"delayvar"=>{
                self.native_script.pause=if command=="delayvar" {self.var_value(arg(0))}
                    else {match native_halfword(arg(0)) {Ok(n)=>n,Err(e)=>{self.native_script_fault(e);return Some(ScriptFlow::Done);}}};
                Predicate::Pause
            },
            "waitse"=>Predicate::Se,"waitfanfare"=>Predicate::Fanfare,"waitmoncry"=>Predicate::Cry,
            "fadeoutbgm"=>{
                if self.quest_log_state()==2 {return Some(ScriptFlow::Continue);}
                let speed=match native_halfword(arg(0)) {Ok(n)=>n as u8,Err(e)=>{self.native_script_fault(e);return Some(ScriptFlow::Done);}};
                self.sfx.fade_music(speed.max(1).wrapping_mul(4),false);Predicate::MapMusic
            },
            "fadescreen"|"fadescreenspeed"=>{
                let speed=if command=="fadescreen" {0}else{native_halfword(arg(1)).unwrap_or(0) as u8};
                self.start_screen_fade(arg(0),speed);Predicate::Palette
            },
            "applymovement"|"applymovementat"=>{
                let id=self.local_id_number(&self.script_handle(arg(0),run.owner)).unwrap_or(0);
                let target=match self.native_movement_map_operand(&arguments,2,command=="applymovementat") {
                    Ok(target)=>target,Err(e)=>{self.native_script_fault(e);return Some(ScriptFlow::Done);}
                };
                let map=firered_data::rom_maps::ROM_MAPS.iter().find(|(_,_,n)|*n==target).map(|r|r.0);
                let slot=map.and_then(|map|self.movement_object_owner(map,id)).and_then(|o|self.object_slot_for(o));
                let source_map=self.map.name().to_string();
                let result=self.native_start_movement_label(slot,&source_map,arg(1));
                // Full halfword global write happens even when lookup rejects.
                self.native_script.moving_id=id;self.last_movement_local_id=id;
                if let Err(e)=result {self.native_script_fault(e);return Some(ScriptFlow::Done);}
                return Some(ScriptFlow::Continue);
            },
            "waitmovement"|"waitmovementat"=>{
                let id=self.local_id_number(&self.script_handle(arg(0),run.owner)).unwrap_or(0);
                if id!=0 {self.native_script.moving_id=id;}
                self.last_movement_local_id=self.native_script.moving_id;
                let map=match self.native_movement_map_operand(&arguments,1,command=="waitmovementat") {
                    Ok(map)=>map,Err(e)=>{self.native_script_fault(e);return Some(ScriptFlow::Done);}
                };
                self.native_script.moving_group=map>>8;self.native_script.moving_num=map&255;
                Predicate::Movement
            },
            "lock"|"lockall"=>{
                let selected=command=="lock" && self.selected_object_event().is_some();
                self.native_begin_freeze(selected);
                if selected {Predicate::FreezeSelected}else{Predicate::FreezePlayer}
            },
            "waitbuttonpress"=>{
                self.native_script.button_immediate=self.immediate_script_context;
                if self.quest_log_state()==2 {self.native_script.button_timer=0;}
                Predicate::Button
            },
            "waitmessage"=>Predicate::FieldMessage,
            "waitfieldeffect"=>{
                self.native_script.field_effect=self.native_effect_operand(arg(0));Predicate::FieldEffect
            },
            "waitdooranim"=>Predicate::Door,
            "hidemonpic"=>{
                if !self.hide_field_picture(field_picture_game::Kind::Mon) {return Some(ScriptFlow::Continue);}
                Predicate::Picbox
            },
            "gotonative"=>{
                let pointer=if let Some(hex)=arg(0).strip_prefix("0x").or_else(||arg(0).strip_prefix("0X")) {
                    u32::from_str_radix(hex,16).ok()
                } else {arg(0).parse::<u32>().ok()};
                let Some(pointer)=pointer else {self.native_script_fault(format!("unresolved gotonative symbol {}",arg(0)));return Some(ScriptFlow::Done);};
                self.native_script_setup_native((pointer!=0).then_some(Predicate::Function(pointer)));
                return Some(ScriptFlow::Wait);
            },
            "waitstate"=>{
                self.native_script_stop();run.wait=ScriptWait::None;
                return Some(ScriptFlow::Wait);
            },
            _=>return None,
        };
        run.wait=ScriptWait::None;run.delay=0;
        self.native_script_setup_native(Some(predicate));
        Some(ScriptFlow::Wait)
    }
    fn native_movement_map_operand(&self,args:&[&str],index:usize,split:bool)->Result<u16,String> {
        if args.len()<=index {
            return firered_data::rom_maps::map_numeric_of(self.map.name())
                .ok_or_else(||"missing native current-map identity".into());
        }
        if split && args.len()>index+1 {
            let group=native_halfword(args[index])? as u8;
            let num=native_halfword(args[index+1])? as u8;
            return Ok((u16::from(group)<<8)|u16::from(num));
        }
        GameMap::name_of_map_id(args[index]).and_then(firered_data::rom_maps::map_numeric_of)
            .ok_or_else(||format!("unresolved native movement map operand {}",args[index]))
    }
    fn native_effect_operand(&self,token:&str)->u16 {
        match token {
            "FLDEFF_POKECENTER_HEAL"=>25,"FLDEFF_HALL_OF_FAME_RECORD"=>62,
            "FLDEFF_DESTROY_DEOXYS_ROCK"=>68,"FLDEFF_PHOTO_FLASH"=>69,
            _=>firered_data::vars::Vars::shared().num(token).map_or_else(
                ||native_halfword(token).unwrap_or(u16::MAX),|_|self.vars.get(token)),
        }
    }
    pub(super) fn native_begin_freeze(&mut self,selected:bool) {
        for slot in 0..16 {
            if selected && slot==self.selected_object_slot {continue;}
            if let Some(owner)=self.object_slots[slot] {
                if !matches!(owner,ObjectSlotOwner::Player) {self.freeze_object_animation(owner);}
            }
        }
        let function=if selected {Function::FreezeSelected}else{Function::FreezePlayer};
        let task=self.native_field_tasks.pool.create(function,80);
        if selected && !self.native_selected_single_moving() {
            if let Some(owner)=self.selected_object_event() {self.freeze_object_animation(owner);}
            self.native_field_tasks.pool.slots[usize::from(task)].data[1]=1;
        }
    }
    pub(super) fn native_freeze_finished(&mut self, selected:bool)->bool {
        let function=if selected {Function::FreezeSelected}else{Function::FreezePlayer};
        if self.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==function) {false}
        else {self.native_stop_player_avatar();true}
    }
    fn native_player_standing(&self)->bool {
        !self.actor.is_moving() && self.object_slot_for(ObjectSlotOwner::Player)
            .is_none_or(|slot|self.object_movement_coords[slot].is_none())
    }
    fn native_selected_single_moving(&self)->bool {
        match self.selected_object_event() {
            Some(ObjectSlotOwner::Npc(i))=>self.npcs[i].walking_to.is_some()
                || (self.npcs[i].walk_in_place && self.npcs[i].cooldown>0),
            Some(ObjectSlotOwner::Player)=>self.actor.is_moving(),
            _=>false,
        }
    }
    pub(super) fn native_enforced_player_look(&mut self) {
        use firered_data::movement::{Instruction,Dir};
        let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) else {return;};
        let dir=match self.actor.facing() {Direction::Down=>Dir::Down,Direction::Up=>Dir::Up,
            Direction::Left=>Dir::Left,Direction::Right=>Dir::Right};
        self.clear_object_held_slot(slot);
        match firered_data::movement_native::Action::from_instruction(Instruction::Face(dir)) {
            Ok(action)=>{self.native_set_held_action(slot,action);},
            Err(error)=>self.native_script_fault(error),
        }
    }
    pub(super) fn native_run_freeze_task(&mut self,task:u8) {
        let selected=self.native_field_tasks.pool.slots[usize::from(task)].function==Function::FreezeSelected;
        if !selected {
            if self.native_player_standing() {self.native_enforced_player_look();self.native_field_tasks.pool.destroy(task);}
            return;
        }
        if self.native_field_tasks.pool.slots[usize::from(task)].data[0]==0 && self.native_player_standing() {
            self.native_enforced_player_look();self.native_field_tasks.pool.slots[usize::from(task)].data[0]=1;
        }
        if self.native_field_tasks.pool.slots[usize::from(task)].data[1]==0 && !self.native_selected_single_moving() {
            if let Some(owner)=self.selected_object_event() {self.freeze_object_animation(owner);}
            self.native_field_tasks.pool.slots[usize::from(task)].data[1]=1;
        }
        let data=&self.native_field_tasks.pool.slots[usize::from(task)].data;
        if data[0]!=0 && data[1]!=0 {self.native_field_tasks.pool.destroy(task);}
    }
    pub(super) fn native_stop_player_avatar(&mut self) {
        // npc_clear_strange_bits/SetObjectEventDirection's currently represented
        // actor fields. Bike bumpy-slope details remain a declared host leaf.
        self.player_script_dir=None;self.player_script_run=false;
        let facing=self.actor.facing();self.set_player_facing(facing);
    }
    pub(super) fn native_run_boulder_task(&mut self,id:u8) {
        use firered_data::movement::{Instruction,Dir,Speed};
        let data=self.native_field_tasks.pool.slots[usize::from(id)].data;
        if data[0]==0 {
            self.script_lock=true; // actual shared field-controls ownership
            self.native_field_tasks.pool.slots[usize::from(id)].data[0]=1;
            return;
        }
        let object=data[1] as u16 as usize;
        let Some(boulder)=self.object_slots.get(object).copied().flatten() else {
            self.native_script_fault(format!("Boulder invalid event pointer {object}"));return;
        };
        let Some(player)=self.object_slot_for(ObjectSlotOwner::Player) else {
            self.native_script_fault("Boulder missing player ObjectEvent".into());return;
        };
        match data[0] {
            1=>{
                if self.native_movement_overridden(player) || self.native_movement_overridden(object) {return;}
                let direction=match data[2] as u8 {
                    1=>Dir::Down,2=>Dir::Up,3=>Dir::Left,4=>Dir::Right,
                    invalid=>{self.native_script_fault(format!("Boulder movement direction table index {invalid}"));return;},
                };
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.clear_finished_held_owner(boulder);
                let player_action=firered_data::movement_native::Action::from_instruction(
                    Instruction::WalkInPlace{dir:direction,speed:Speed::Normal});
                let boulder_action=firered_data::movement_native::Action::from_instruction(
                    Instruction::Walk{dir:direction,speed:Speed::Slower});
                let (Ok(player_action),Ok(boulder_action))=(player_action,boulder_action) else {
                    self.native_script_fault("Boulder movement action table unavailable".into());return;
                };
                self.native_set_held_action(player,player_action);
                self.native_set_held_action(object,boulder_action);
                let (current,_)=self.object_ground_coords(boulder);
                let previous_elevation=match boulder {
                    ObjectSlotOwner::Npc(i)=>self.npcs[i].elevation.as_ref().map_or(3,|e|e.previous),
                    ObjectSlotOwner::Player=>self.player_elevation.as_ref().map_or(3,|e|e.previous),
                    ObjectSlotOwner::Camera(i)=>self.camera_events[i].elevation.as_ref().map_or(3,|e|e.previous),
                };
                self.spawn_dust_with_elevation(current.0,current.1,previous_elevation,self.object_priority(boulder));
                self.sfx.play(firered_data::sfx::SE_M_STRENGTH);
                self.native_field_tasks.pool.slots[usize::from(id)].data[0]=2;
                #[cfg(test)] if let Some(push)=&mut self.boulder_push {push.started=true;}
            },
            2=>{
                // Original status returns16 for inactive held ownership, which
                // is also TRUE. Read the preceding Sprite pass; never advance it.
                if self.object_held[player]==Some(HeldMovement::Running)
                    || self.object_held[object]==Some(HeldMovement::Running) {return;}
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.clear_finished_held_owner(boulder);
                // Existing logical fall/switch/save bookkeeping is an explicit
                // host service, separate from the canonical task/action phase.
                self.finish_boulder_push();
                self.script_lock=false;
                if let Some(task)=self.native_field_tasks.pool.slots.iter().position(|task|
                    task.active&&task.function==Function::BoulderPush) {
                    self.native_field_tasks.pool.destroy(task as u8);
                } else {self.native_script_fault("DoBoulderFinish original task255 DestroyTask boundary".into());}
            },
            stage=>self.native_script_fault(format!("Boulder native function table index {stage}")),
        }
    }
    pub(super) fn native_begin_boulder_task(&mut self,object:usize,dir:Direction) {
        let id=self.native_field_tasks.pool.create(Function::BoulderPush,255);
        let data=&mut self.native_field_tasks.pool.slots[usize::from(id)].data;
        data[1]=object as i16;data[2]=match dir {Direction::Down=>1,Direction::Up=>2,Direction::Left=>3,Direction::Right=>4};
        self.native_run_boulder_task(id); // original StartStrengthAnim direct Init
    }
}
fn native_halfword(token:&str)->Result<u16,String> {
    firered_data::vars::Vars::shared().num(token).or_else(|| {
        token.strip_prefix("0x").or_else(||token.strip_prefix("0X"))
            .and_then(|s|u16::from_str_radix(s,16).ok())
    }).or_else(||token.parse::<u16>().ok()).or_else(||token.parse::<i16>().ok().map(|v|v as u16))
        .ok_or_else(||format!("unresolved native halfword operand {token}"))
}
