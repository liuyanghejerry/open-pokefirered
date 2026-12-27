//! Actual Game-owned Task50 / object-held bridge. UNREGISTERED candidate.
//! Canonical task records live in FireRedGame.native_field_tasks.pool. The
//! immutable program store and sixteen EWRAM pointers survive ResetTasks.
use super::*;
use crate::field_tasks::Function;
use firered_data::movement_native::{Action, Terminal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cursor { program: usize, offset: usize }
pub(super) struct Programs {
    actions_buf: Vec<Action>,
    spans: Vec<(u16, u16)>,
    pub pointers: [Option<Cursor>; 16],
    // Explicit legacy Cutscene queue wait reference, never native VM state.
    pub cutscene_wait: Option<(String,u16)>,
    #[cfg(test)] pub named:std::collections::HashMap<(String,String),Vec<Action>>,
}
impl Default for Programs {
    fn default() -> Self {
        Self {
            #[cfg(target_os = "none")]
            actions_buf: Vec::new(),
            #[cfg(not(target_os = "none"))]
            actions_buf: Vec::with_capacity(256),
            #[cfg(target_os = "none")]
            spans: Vec::new(),
            #[cfg(not(target_os = "none"))]
            spans: Vec::with_capacity(48),
            pointers: [None; 16],
            cutscene_wait: None,
            #[cfg(test)]
            named: Default::default(),
        }
    }
}
impl Programs {
    fn intern(&mut self, actions: Vec<Action>) -> Cursor {
        let program = self
            .spans
            .iter()
            .position(|&(start, len)| {
                let s = usize::from(start);
                let e = s + usize::from(len);
                &self.actions_buf[s..e] == actions.as_slice()
            })
            .unwrap_or_else(|| {
                let start = self.actions_buf.len() as u16;
                let len = actions.len() as u16;
                self.actions_buf.extend_from_slice(&actions);
                self.spans.push((start, len));
                self.spans.len() - 1
            });
        Cursor { program, offset: 0 }
    }
    fn action(&self, cursor: Cursor) -> Result<Action, String> {
        let &(start, len) = self
            .spans
            .get(cursor.program)
            .ok_or_else(|| format!("invalid native movement pointer {cursor:?}"))?;
        if cursor.offset >= usize::from(len) {
            return Err(format!("invalid native movement pointer {cursor:?}"));
        }
        self.actions_buf
            .get(usize::from(start) + cursor.offset)
            .copied()
            .ok_or_else(|| format!("invalid native movement pointer {cursor:?}"))
    }
}

/// One actual ObjectEvent held action, without a second script pointer. The
/// underlying pixel/animation executor receives exactly one instruction. Its
/// completion does not dequeue the held action or fetch a movement-script byte.
pub(super) struct HeldAction {
    action: Action,
    executor: Option<Box<MovementTask>>,
    object_epoch: u64,
    object_generation: u64,
}

/// Actual player ObjectEvent movement image for CB1. A legacy single-motion
/// component without a raw action is an unavailable owner, never held-active.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct PlayerActionSnapshot {
    pub single_active:bool,pub held_active:bool,pub held_finished:bool,
    pub action:u8,pub movement_direction:u8,pub facing_direction:u8,
}
impl FireRedGame {
    pub(super) fn native_player_action_snapshot(&self)->Result<PlayerActionSnapshot,String> {
        let slot=self.object_slot_for(ObjectSlotOwner::Player)
            .ok_or_else(||"native Avatar has no live player ObjectEvent".to_string())?;
        let held=self.object_held[slot];
        let action=if held.is_some() {
            let action=self.native_held_actions[slot].as_ref()
                .ok_or_else(||"player held flag has no raw HeldAction owner".to_string())?;
            if action.object_epoch!=self.object_pool_epoch || action.object_generation!=self.object_slot_generation[slot] {
                return Err("player HeldAction belongs to a retired ObjectEvent generation".into());
            }
            action.action.id
        }else {
            // Original MovementType_Player's ordinary NoMovement2 callback
            // issues no single action. An old parallel actor is not that leaf.
            if self.actor.is_moving() || self.player_in_place.is_some()
                || self.movements.iter().any(|m|m.target.is_none()&&!m.camera&&!m.scripted) {
                return Err("unmigrated player single-motion component lacks native raw action".into());
            }
            255
        };
        Ok(PlayerActionSnapshot{single_active:false,held_active:held.is_some(),
            held_finished:held==Some(HeldMovement::Finished),action,
            movement_direction:Self::saved_direction(self.actor.movement_direction())+1,
            facing_direction:Self::saved_direction(self.actor.facing())+1})
    }
    /// Read-only view for the existing renderer/save/player gates. There is no
    /// duplicate action state: these are the same single-action executors run
    /// by the object's real SpriteId callback.
    pub(super) fn native_held_executors(&self)->impl Iterator<Item=&MovementTask> {
        self.native_held_actions.iter().enumerate().filter_map(|(slot,held)| {
            let held=held.as_ref()?;
            (self.object_held[slot].is_some()
                && self.object_slot_active(self.object_slots[slot])
                && held.object_epoch==self.object_pool_epoch
                && held.object_generation==self.object_slot_generation[slot])
                .then_some(held.executor.as_deref()).flatten()
        })
    }
    /// A connection retains the live ObjectEvents and their Sprite callbacks.
    /// Shift the actual held-action interpolation with those events so its next
    /// callback continues in the new map's coordinate basis at the same phase.
    pub(super) fn native_rebase_held_executors(&mut self, delta:(i32,i32)) {
        for slot in 0..16 {
            if self.object_held[slot].is_none()
                || !self.object_slot_active(self.object_slots[slot]) {continue;}
            let Some(held)=self.native_held_actions[slot].as_mut() else {continue;};
            if held.object_epoch!=self.object_pool_epoch
                || held.object_generation!=self.object_slot_generation[slot] {continue;}
            if let Some((x0,y0,x1,y1,_,_))=held.executor.as_mut().and_then(|task|task.lerp.as_mut()) {
                *x0+=(delta.0*MT) as f32; *x1+=(delta.0*MT) as f32;
                *y0+=(delta.1*MT) as f32; *y1+=(delta.1*MT) as f32;
            }
        }
    }
    fn native_movement_task_id(&self) -> Option<u8> {
        self.native_field_tasks.pool.slots.iter().position(|task|
            task.active && task.function == Function::ScriptMovement).map(|i|i as u8)
    }
    fn native_movement_object(&self, task: u8, index: usize) -> u8 {
        let data = &self.native_field_tasks.pool.slots[usize::from(task)].data;
        ((data[1 + index / 2] as u16) >> ((index % 2) * 8)) as u8
    }
    fn native_movement_set_object(&mut self, task: u8, index: usize, object: u8) {
        let data = &mut self.native_field_tasks.pool.slots[usize::from(task)].data;
        let shift = (index % 2) * 8;
        data[1 + index / 2] = (((data[1 + index / 2] as u16) & !(0xff << shift))
            | (u16::from(object) << shift)) as i16;
    }
    fn native_movement_find(&self, task: u8, object: u8) -> Option<usize> {
        (0..16).find(|&i|self.native_movement_object(task,i)==object)
    }
    fn native_movement_finished_bit(&self, task: u8, index: usize) -> bool {
        self.native_field_tasks.pool.slots[usize::from(task)].data[0] as u16 & (1 << index) != 0
    }
    fn native_movement_set_finished(&mut self, task:u8,index:usize,finished:bool) {
        let mask=1u16 << index;
        let data=&mut self.native_field_tasks.pool.slots[usize::from(task)].data;
        data[0]=if finished {(data[0] as u16 | mask) as i16}
            else {(data[0] as u16 & !mask) as i16};
    }
    /// Native TRUE rejects, FALSE accepts. A failed local/map lookup never
    /// creates a task. Preserve CreateTask's full-pool alias0 legal writes.
    pub(super) fn native_start_movement_slot(&mut self,object:Option<usize>,actions:Vec<Action>)
        -> Result<bool,String>
    {
        let Some(object)=object else {return Ok(true);};
        if object>=16 {return Err("invalid original object slot".into());}
        if self.native_movement_task_id().is_none() {
            let returned=self.native_field_tasks.pool.create(Function::ScriptMovement,50);
            for value in &mut self.native_field_tasks.pool.slots[usize::from(returned)].data[1..] {
                *value=-1;
            }
        }
        // On a full pool the original next read uses task255 (out of bounds).
        // Report that domain boundary AFTER the defined alias0 writes above;
        // do not invent a task, a free channel or successful completion.
        let task=self.native_movement_task_id()
            .ok_or_else(||"ScriptMovement missing task255 after full-pool alias0 writes".to_string())?;
        let index=if let Some(index)=self.native_movement_find(task,object as u8) {
            if !self.native_movement_finished_bit(task,index) {return Ok(true);} index
        } else if let Some(index)=self.native_movement_find(task,0xff) {index}
        else {return Ok(true);};
        let cursor=self.native_movement_programs.intern(actions);
        self.native_movement_set_finished(task,index,false);
        self.native_movement_programs.pointers[index]=Some(cursor);
        self.native_movement_set_object(task,index,object as u8);
        self.native_refresh_movement_test_view();
        Ok(false)
    }
    pub(super) fn native_start_movement_label(&mut self,object:Option<usize>,map:&str,label:&str)
        -> Result<bool,String>
    {
        if object.is_none() {return Ok(true);} // original failed lookup does not dereference script
        #[cfg(test)] if let Some(actions)=self.native_movement_programs.named.get(&(map.to_string(),label.to_string())).cloned() {
            return self.native_start_movement_slot(object,actions);
        }
        let actions=firered_data::movement_native::sequence(map,label)?
            .ok_or_else(||format!("unknown original movement program {map}/{label}"))?;
        self.native_start_movement_slot(object,actions)
    }
    pub(super) fn native_movement_channel(&self,object:usize)->Option<usize> {
        self.native_movement_task_id().and_then(|task|self.native_movement_find(task,object as u8))
    }
    pub(super) fn native_movement_channel_finished(&self,index:usize)->bool {
        self.native_movement_task_id().is_some_and(|task|self.native_movement_finished_bit(task,index))
    }
    pub(super) fn native_movement_registered_finished(&self,object:Option<usize>)->Option<bool> {
        let task=self.native_movement_task_id()?;
        self.native_movement_find(task,object? as u8).map(|i|self.native_movement_finished_bit(task,i))
    }
    /// Runtime engine callers use the same canonical task and held slots;
    /// compiled labels use native_start_movement_label to preserve raw bytes.
    pub(super) fn native_start_typed_movement(&mut self,mut task:MovementTask)->Result<bool,String> {
        // Engine-created camera requests may leave logical identity implicit.
        // Resolve the live current-map camera exactly as queue_script_movement
        // did before the Task50 migration; an explicit inactive identity never
        // silently retargets to another camera or to logical camera zero.
        if task.camera {
            let Some(i)=task.camera_event.or_else(||self.camera_on_map(self.map.name())) else {return Ok(true);};
            if !self.camera_events.get(i).is_some_and(|c|c.active) {return Ok(true);}
            task.camera_event=Some(i);
        }
        let object=self.object_slot_for(task.owner())
            .filter(|&slot|self.object_slot_active(self.object_slots[slot]));
        if object.is_none() {return Ok(true);} // failed native lookup does not read a program
        let actions=firered_data::movement_native::compile_instructions(&task.seq)?;
        self.native_start_movement_slot(object,actions)
    }
    pub(super) fn native_object_movement_finished(&self,object:Option<usize>)->Result<bool,String> {
        let Some(object)=object else {return Ok(true);};
        let task=self.native_movement_task_id()
            .ok_or_else(||"ScriptMovement_IsFinished original task255 read".to_string())?;
        Ok(self.native_movement_find(task,object as u8)
            .is_none_or(|i|self.native_movement_finished_bit(task,i)))
    }
    /// Exact Task50 callback. No action timer, pixel move, sprite callback or
    /// animation is advanced here, including zero-duration Face/flag actions.
    pub(super) fn native_run_movement_task(&mut self,task:u8)->Result<(),String> {
        for index in 0..16 {
            let object=self.native_movement_object(task,index);
            if object==0xff || self.native_movement_finished_bit(task,index) {continue;}
            let slot=usize::from(object);
            if slot>=16 {return Err(format!("invalid object byte in Task50: {object}"));}
            if self.object_held[slot].is_some() {
                match self.object_held[slot] {
                    Some(HeldMovement::Running)=>continue,
                    Some(HeldMovement::Finished)=>self.clear_object_held_slot(slot),
                    None=>{},
                }
            }
            let cursor=self.native_movement_programs.pointers[index]
                .ok_or_else(||format!("null EWRAM movement pointer {index}"))?;
            let action=self.native_movement_programs.action(cursor)?;
            if action.id==0xfe {
                self.native_movement_set_finished(task,index,true);
                self.native_freeze_movement_slot(slot);
            } else if !self.native_set_held_action(slot,action) {
                self.native_movement_programs.pointers[index]=Some(Cursor{
                    offset:cursor.offset.wrapping_add(1),..cursor});
            }
        }
        self.native_refresh_movement_test_view();
        Ok(())
    }
    pub(super) fn native_release_script_movements(&mut self) {
        if let Some(task)=self.native_movement_task_id() {
            for index in 0..16 {
                let object=self.native_movement_object(task,index);
                if object!=0xff {self.native_unfreeze_movement_slot(usize::from(object));}
            }
            self.native_field_tasks.pool.destroy(task);
        }
        // Neither ResetTasks nor release erases EWRAM movement pointers or an
        // already-issued ObjectEvent held action.
        self.native_refresh_movement_test_view();
    }
    fn native_freeze_movement_slot(&mut self,slot:usize) {
        if let Some(owner)=self.object_slots[slot].filter(|owner|self.object_slot_active(Some(*owner))) {
            self.freeze_object_animation(owner);
        } else if self.object_held[slot].is_none() {
            // Removed event RAM still has a frozen bit, but no active sprite
            // callback. SpawnObjectEvent resets this retained inactive record.
            self.native_inactive_object_frozen[slot]=true;
        }
    }
    fn native_unfreeze_movement_slot(&mut self,slot:usize) {
        if let Some(owner)=self.object_slots[slot] {
            self.unfreeze_object_animation(owner);
        }
        // Native UnfreezeObjectEvent requires active; an inactive frozen bit
        // is intentionally retained until SpawnObjectEvent clears the record.
    }
    pub(super) fn native_movement_overridden(&self,slot:usize)->bool {
        if self.object_held[slot].is_some() {return true;}
        (match self.object_slots[slot] {
            Some(ObjectSlotOwner::Player)=>self.actor.is_moving() || self.player_in_place.is_some(),
            Some(ObjectSlotOwner::Npc(i))=>self.npcs.get(i).is_some_and(|n|
                n.walking_to.is_some() || (n.walk_in_place && n.cooldown>0)),
            _=>false,
        }) || self.movements.iter().any(|t| !t.scripted && self.object_slot_for(t.owner())==Some(slot))
    }
    /// Native TRUE refuses. SetHeld writes active/action now; begin/first sprite
    /// pixel waits for this object's actual callback later in AnimateSprites.
    pub(super) fn native_set_held_action(&mut self,slot:usize,action:Action)->bool {
        if self.quest_log_state()==2 {self.clear_object_held_slot(slot);}
        else if self.native_movement_overridden(slot) {return true;}
        self.native_unfreeze_movement_slot(slot);
        let executor=self.object_slots[slot].map(|owner| {
            let mut task=match owner {
                ObjectSlotOwner::Player=>MovementTask::new(None,vec![action.execution_instruction()]),
                ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),vec![action.execution_instruction()]),
                ObjectSlotOwner::Camera(i)=>{
                    let mut task=MovementTask::camera(vec![action.execution_instruction()]);
                    task.camera_event=Some(i);task
                }
            };
            task.scripted=true;
            task.object_slot=Some((slot,self.object_slot_generation[slot],self.object_pool_epoch));
            Box::new(task)
        });
        self.object_held[slot]=Some(HeldMovement::Running);
        self.native_held_actions[slot]=Some(HeldAction {action,executor,
            object_epoch:self.object_pool_epoch,object_generation:self.object_slot_generation[slot]});
        false
    }
    #[cfg(test)]
    pub(super) fn native_held_action_id(&self,slot:usize)->Option<u8> {
        self.native_held_actions[slot].as_ref().map(|h|h.action.id)
    }
    /// Called ONLY from the live ascending SpriteId pass for this object's slot.
    /// The execution record never reads or advances a movement script pointer.
    pub(super) fn native_tick_held_sprite(&mut self,slot:usize) {
        let Some(mut held)=self.native_held_actions[slot].take() else {return;};
        if !self.object_slot_active(self.object_slots[slot]) {self.native_held_actions[slot]=Some(held);return;}
        let Some(owner)=self.object_slots[slot] else {return;};
        if held.object_epoch!=self.object_pool_epoch || held.object_generation!=self.object_slot_generation[slot]
            || self.object_held[slot].is_none() {return;}
        if self.object_held[slot]==Some(HeldMovement::Finished) {
            if held.action.terminal==Terminal::PauseSpriteAnim {self.set_object_sprite_anim_paused(owner,true);}
        } else if held.action.id==0x67 {
            // Original RevealTrainer Step0 has no sprite writes for ordinary
            // trainers. None of FireRed's map templates uses disguise/buried.
            let disguised=matches!(owner,ObjectSlotOwner::Npc(i) if matches!(self.npcs[i].movement_type.as_str(),
                "MOVEMENT_TYPE_BURIED"|"MOVEMENT_TYPE_TREE_DISGUISE"|"MOVEMENT_TYPE_MOUNTAIN_DISGUISE"));
            if disguised {self.note_script_gap("reveal_trainer: unmigrated disguise/buried callback");}
            else {self.object_held[slot]=Some(HeldMovement::Finished);}
        } else if (4..=7).contains(&held.action.id) {
            // FaceDirectionFast does not select/restart an animation.
            let direction=match held.action.id {4=>Direction::Down,5=>Direction::Up,
                6=>Direction::Left,_=>Direction::Right};
            match owner {
                ObjectSlotOwner::Player=>self.set_player_facing(direction),
                ObjectSlotOwner::Npc(i)=>self.npcs[i].set_facing(direction),
                ObjectSlotOwner::Camera(i)=>self.set_camera_event_facing(i,direction),
            }
            self.object_coordinates[slot].still();
            match owner {
                ObjectSlotOwner::Player=>{let current=self.saved_player_position();if let Some(e)=&mut self.player_elevation{e.previous_coords=current;}},
                ObjectSlotOwner::Npc(i)=>{let current=self.npcs[i].tile();if let Some(e)=&mut self.npcs[i].elevation{e.previous_coords=current;}},
                ObjectSlotOwner::Camera(i)=>{let current=self.camera_events[i].current;if let Some(e)=&mut self.camera_events[i].elevation{e.previous_coords=current;}},
            }
            self.set_object_sprite_anim_paused(owner,false);
            self.object_held[slot]=Some(HeldMovement::Finished);
        } else if let Some(executor)=&mut held.executor {
            executor.advance(self);
        }
        // An on-arrive/map callback may reset/reuse the real event slot while
        // the pixel service is borrowed. This Rust reborrow guard never changes
        // Task50's persistent object-byte registration or program pointer.
        if held.object_epoch==self.object_pool_epoch && held.object_generation==self.object_slot_generation[slot]
            && self.object_held[slot].is_some() && self.native_held_actions[slot].is_none() {
            self.native_held_actions[slot]=Some(held);
        }
    }
    /// Read-only legacy test observation, never queried by production behavior.
    fn native_refresh_movement_test_view(&mut self) {
        #[cfg(test)] {
            self.script_movement_slots=std::array::from_fn(|index| {
                let task=self.native_movement_task_id()?;
                let object=self.native_movement_object(task,index);
                (object!=0xff).then(||ScriptMovementRegistration{object_slot:usize::from(object),
                    finished:self.native_movement_finished_bit(task,index)})
            });
        }
    }
}

#[cfg(test)]
impl FireRedGame {
    /// Observe the actual persistent Task50 pointer and the actual held leaf.
    /// No clock or movement state is synthesized by this read-only probe.
    pub(super) fn native_movement_delay_probe(&self,object:usize)->serde_json::Value {
        let channel=self.native_movement_channel(object).expect("actual Task50 registration");
        let cursor=self.native_movement_programs.pointers[channel].expect("actual program pointer");
        let action=self.native_held_actions[object].as_ref();
        serde_json::json!({"held":u8::from(self.object_held[object].is_some()),
            "done":u8::from(self.object_held[object]==Some(HeldMovement::Finished)),
            "action":action.map_or(255,|held|held.action.id),
            "counter":action.and_then(|held|held.executor.as_ref()).map_or(0,|executor|executor.timer),
            "offset":cursor.offset,"finished":u8::from(self.native_movement_channel_finished(channel))})
    }
}
