//! FRLG trainer_see.c's priority80 task on the live shared field task pool.
//! Task data[0]/[3]/[5] are the original function/range/camera-step counters;
//! the C ObjectEvent pointer is represented by its physical object slot.
use super::*;
use crate::field_tasks::Function;
use firered_data::{movement::{Instruction,Dir,Speed},movement_native::Action};

impl FireRedGame {
    pub(super) fn trainer_sight_path_clear(&self,npc:usize,distance:u8)->bool {
        // trainer_see.c CheckPathBetweenTrainerAndPlayer ignores the range
        // bit, checks the trainer's current tile through the penultimate tile,
        // then requires COLLISION_OBJECT_EVENT on PlayerGetDestCoords.
        let n=&self.npcs[npc];let objects=self.object_collision_samples();
        let (x,y)=objects.iter().flatten().find(|o|o.owner==ObjectSlotOwner::Npc(npc))
            .map_or_else(||n.tile(),|o|o.current);
        let (dx,dy)=match n.facing {Direction::Down=>(0,1),Direction::Up=>(0,-1),
            Direction::Left=>(-1,0),Direction::Right=>(1,0)};
        let here=virtual_grid_behavior(&self.map,&self.events,&self.registry,x,y);
        let elevation=n.elevation.as_ref().map(|e|e.current);
        let collision=|tx,ty| {
            let raw=virtual_grid_block(&self.map,&self.events,&self.registry,tx,ty);
            let there=virtual_grid_behavior(&self.map,&self.events,&self.registry,tx,ty);
            let blocked=match n.facing {Direction::Down=>blocks_south(here)||blocks_north(there),
                Direction::Up=>blocks_north(here)||blocks_south(there),
                Direction::Left=>blocks_west(here)||blocks_east(there),
                Direction::Right=>blocks_east(here)||blocks_west(there)};
            if raw==firered_data::map_view::UNDEFINED||GameMap::block_collision(raw)!=0||blocked {return 2;}
            let dest=GameMap::block_elevation(raw);
            if elevation.is_some_and(|h|h!=0&&dest!=0&&dest!=15&&h!=dest) {return 3;}
            if objects.iter().flatten().any(|o|o.blocks(ObjectSlotOwner::Npc(npc),elevation,(tx,ty))) {4}else{0}
        };
        distance!=0 && (0..i32::from(distance)).all(|k|collision(x+dx*k,y+dy*k)==0)
            && collision(x+dx*i32::from(distance),y+dy*i32::from(distance))==4
    }
    pub(super) fn begin_trainer_sight(&mut self,npc:usize,tid:String,remaining:u32)->bool {
        let root=self.npcs[npc].script.clone();
        self.select_object_event(npc);
        if firered_data::object_scripts::is_authored(&root)
            || self.studio_scene_draft.as_ref().is_some_and(|d|d.branches.contains_key(&root)) {
            // Owned Studio scripts keep their existing entry contract. Retail
            // bytecode never falls back to this hand-written authored ritual.
            self.sight_anim=Some(SightAnim {npc,tid,phase:0,frame:0,remaining,task:None,camera:None});
            self.raise_emote(Some(npc),firered_data::emotes::Emote::Exclamation);
            return true;
        }
        if !self.setup_trainer_approach_script(npc) {
            self.note_script_gap(&format!("trainer sight has no original first trainerbattle opcode: {root}"));
            return false;
        }
        let Some(slot)=self.object_slot_for(ObjectSlotOwner::Npc(npc)) else {return false;};
        let id=self.native_field_tasks.pool.create(Function::TrainerApproach,80);
        let data=&mut self.native_field_tasks.pool.slots[usize::from(id)].data;
        data[1]=0;data[2]=slot as i16;data[3]=remaining as i16;
        self.sight_anim=Some(SightAnim {npc,tid,phase:0,frame:0,remaining,task:Some(id),camera:None});
        true
    }
    pub(super) fn start_native_trainer_approach(&mut self) {
        let Some(id)=self.sight_anim.as_ref().and_then(|s|s.task) else {
            self.note_script_gap("EndTrainerApproach without its original task");return;
        };
        self.native_field_tasks.pool.slots[usize::from(id)].data[0]=1;
        // EndTrainerApproach calls the task synchronously, before RunTasks.
        self.run_native_trainer_approach(id);
    }
    fn approach_slot_ready(&mut self,slot:usize)->bool {
        if !self.native_movement_overridden(slot) {return true;}
        if self.object_held[slot]==Some(HeldMovement::Finished) {
            self.clear_object_held_slot(slot);true
        } else {false}
    }
    fn approach_action(&mut self,slot:usize,instruction:Instruction) {
        match Action::from_instruction(instruction) {
            Ok(action)=>{self.native_set_held_action(slot,action);},
            Err(e)=>self.note_script_gap(&e),
        }
    }
    fn approach_emote_active(&self)->bool {
        self.npc_emote.is_some_and(|(_,e,_)|e==firered_data::emotes::Emote::Exclamation)
            || self.vs_seeker_emotes.iter().any(|(_,e,_)|*e==firered_data::emotes::Emote::Exclamation)
    }
    pub(super) fn run_native_trainer_approach(&mut self,id:u8) {
        let slot=self.native_field_tasks.pool.slots[usize::from(id)].data[2] as u16 as usize;
        let npc=match self.object_slots.get(slot).copied().flatten() {
            Some(ObjectSlotOwner::Npc(i)) if self.npcs[i].active=>i,
            _=>{self.native_field_tasks.pool.slots[usize::from(id)].function=Function::DestroyTrainerApproach;return;},
        };
        loop {
            let data=self.native_field_tasks.pool.slots[usize::from(id)].data;
            let facing=self.npcs[npc].facing;
            let dir=match facing {Direction::Down=>Dir::Down,Direction::Up=>Dir::Up,
                Direction::Left=>Dir::Left,Direction::Right=>Dir::Right};
            match data[0] {
                0=>return, // Dummy: the original script has not called EndTrainerApproach
                1=>{
                    if facing==Direction::Down && data[3]>2 {
                        self.native_field_tasks.pool.slots[usize::from(id)].data[0]=12;
                    } else {
                        self.raise_emote(Some(npc),firered_data::emotes::Emote::Exclamation);
                        self.approach_action(slot,Instruction::Face(dir));
                        self.native_field_tasks.pool.slots[usize::from(id)].data[0]=2;
                    }
                    // TRUE: immediately run the next state.
                },
                2=>{
                    if self.approach_emote_active() {return;}
                    if matches!(self.npcs[npc].movement_type.as_str(),"MOVEMENT_TYPE_TREE_DISGUISE"|
                        "MOVEMENT_TYPE_MOUNTAIN_DISGUISE"|"MOVEMENT_TYPE_BURIED") {
                        self.note_script_gap("trainer approach disguise/ash callbacks are outside the FRLG retail corpus");return;
                    }
                    self.native_field_tasks.pool.slots[usize::from(id)].data[0]=3;
                },
                3=>{
                    if self.approach_slot_ready(slot) {
                        if data[3]!=0 {
                            self.approach_action(slot,Instruction::Walk {dir,speed:Speed::Normal});
                            self.native_field_tasks.pool.slots[usize::from(id)].data[3]=data[3].wrapping_sub(1);
                        } else {
                            self.approach_action(slot,Instruction::FacePlayer);
                            self.native_field_tasks.pool.slots[usize::from(id)].data[0]=4;
                        }
                    }
                    return;
                },
                4=>{
                    if !self.approach_slot_ready(slot) {return;}
                    let movement=match self.npcs[npc].facing {
                        Direction::Down=>"MOVEMENT_TYPE_FACE_DOWN",Direction::Up=>"MOVEMENT_TYPE_FACE_UP",
                        Direction::Left=>"MOVEMENT_TYPE_FACE_LEFT",Direction::Right=>"MOVEMENT_TYPE_FACE_RIGHT"};
                    self.npcs[npc].movement=NpcMovement::Fixed;
                    self.npcs[npc].movement_type=movement.into();
                    self.npcs[npc].route_idx=0;self.npcs[npc].trainer_idle=None;
                    self.npcs[npc].trainer_face_pending=None;self.object_copyable_movements[slot]=0;
                    if self.npcs[npc].object_map==self.map.name() {
                        let local=self.npcs[npc].local_id_num as u8;let (x,y)=self.npcs[npc].tile();
                        self.write_native_object_template(local,&ObjectTemplateWrite::Movement(movement.into()));
                        self.write_native_object_template(local,&ObjectTemplateWrite::Position(x,y));
                    }
                    if let Some(player)=self.object_slot_for(ObjectSlotOwner::Player) {
                        if !self.approach_slot_ready(player) {return;}
                    }
                    self.end_forced_movement(); // FRLG deliberately does not turn the player
                    self.native_field_tasks.pool.slots[usize::from(id)].data[0]=5;return;
                },
                5=>{
                    if self.object_slot_for(ObjectSlotOwner::Player).is_none_or(|p|self.approach_slot_ready(p)) {
                        // SwitchTaskToFollowupFunc never calls the followup inline.
                        self.native_field_tasks.pool.slots[usize::from(id)].function=Function::DestroyTrainerApproach;
                    }
                    return;
                },
                12=>{
                    self.native_field_tasks.pool.slots[usize::from(id)].data[5]=0;
                    self.spawn_camera_object();
                    if let Some(camera)=self.camera_event {
                        // trainer_see uses movement7 (FACE_UP); the general
                        // SpawnCameraObject special uses movement8 (FACE_DOWN).
                        self.camera_events[camera].facing=Direction::Up;
                        self.set_object_invisible(ObjectSlotOwner::Camera(camera),true);
                        self.sight_anim.as_mut().unwrap().camera=Some(camera);
                    } else {self.note_script_gap("trainer offscreen camera has no free ObjectEvent slot");return;}
                    self.native_field_tasks.pool.slots[usize::from(id)].data[0]=13;return;
                },
                13|14=>{
                    if data[0]==14 && self.approach_emote_active() {return;}
                    let Some(camera)=self.sight_anim.as_ref().and_then(|s|s.camera)
                        .and_then(|i|self.object_slot_for(ObjectSlotOwner::Camera(i))) else {
                        self.note_script_gap("trainer approach lost LOCALID_CAMERA");return;
                    };
                    if !self.approach_slot_ready(camera) {return;}
                    if data[5]!=data[3]-1 {
                        let direction=if data[0]==13{Dir::Up}else{Dir::Down};
                        self.approach_action(camera,Instruction::Walk {dir:direction,speed:Speed::Fast});
                        self.native_field_tasks.pool.slots[usize::from(id)].data[5]=data[5].wrapping_add(1);
                    } else {
                        if data[0]==13 {
                            self.raise_emote(Some(npc),firered_data::emotes::Emote::Exclamation);
                            self.native_field_tasks.pool.slots[usize::from(id)].data[0]=14;
                        } else {
                            self.remove_camera_object();
                            self.sight_anim.as_mut().unwrap().camera=None;
                            self.native_field_tasks.pool.slots[usize::from(id)].data[0]=2;
                        }
                        self.native_field_tasks.pool.slots[usize::from(id)].data[5]=0;
                    }
                    return;
                },
                _=>{self.note_script_gap("invalid retail trainer approach state");return;},
            }
        }
    }
    pub(super) fn destroy_native_trainer_approach(&mut self,id:u8) {
        self.native_field_tasks.pool.destroy(id);
        self.sight_anim=None;
        // Explicit ScriptContext_Enable owner, not a successful predicate poll.
        self.script_lock=true;
        if let Some(run)=&mut self.script_run {
            if run.wait==ScriptWait::TrainerApproach {run.wait=ScriptWait::None;}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::{game_on,field029_text_step};
    fn idle(g:&mut FireRedGame){g.update(&InputState::new());}
    #[test]
    fn retail_sight_configures_common_script_then_waits_for_real_approach_and_intro_ack() {
        init_keys();let mut g=game_on("Route3",24,10);g.set_player_facing(Direction::Down);
        let (npc,_,distance)=g.check_sight_trainer().expect("retail sight fixture");
        let root=g.npcs[npc].script.clone();
        let intro=g.native_script_source(&root).unwrap().stmts[root.as_str()][0].args[1];
        let home=g.npcs[npc].home;
        g.msg_signpost=true;g.vars.set("VAR_TEXT_COLOR",0);
        idle(&mut g);
        assert!(!g.msg_signpost);assert_eq!(g.vars.get("VAR_TEXT_COLOR"),255);
        let id=g.sight_anim.as_ref().unwrap().task.expect("original real Task80");
        let t=&g.native_field_tasks.pool.slots[usize::from(id)];
        assert_eq!((t.priority,t.data[0],t.data[3]),(80,0,distance as i16));
        assert_eq!(g.script_run.as_ref().unwrap().frames[0].0,"EventScript_DoTrainerBattleFromApproach");
        idle(&mut g);idle(&mut g);
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::TrainerApproach);
        assert!(g.approach_emote_active());
        let mut saw_followup=false;
        for _ in 0..500 {
            assert!(g.battle.is_none()&&g.trainer_intro.is_none(),"sight cannot bypass original intro");
            assert_eq!(g.actor.facing(),Direction::Down,"FRLG does not turn the player");
            if let Some(s)=&g.sight_anim {let t=&g.native_field_tasks.pool.slots[usize::from(s.task.unwrap())];
                saw_followup|=t.function==Function::DestroyTrainerApproach;
            }
            if g.native_field_message.debug()["source"]==intro {break;}
            idle(&mut g);
        }
        assert!(saw_followup,"destroy followup is a separate callback");
        assert!(g.sight_anim.is_none());assert_eq!(g.npcs[npc].home,home);
        let (nx,ny)=g.npcs[npc].tile();assert_eq!((nx-24).abs()+(ny-10).abs(),1);
        assert_eq!(g.native_field_message.debug()["source"],intro);
        for _ in 0..2400 {
            if g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button){break;}
            field029_text_step(&mut g);
        }
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::Button);
        for _ in 0..20 {idle(&mut g);assert!(g.battle.is_none());}
        let mut key=InputState::new();key.press(GbButton::A);g.update(&key);
        assert!(g.battle.is_none());idle(&mut g);
        assert!(g.battle.is_some()&&g.trainer_intro.is_some());
    }
    #[test]
    fn offscreen_south_trainer_uses_camera_up_exclamation_down_before_approach() {
        init_keys();let mut g=game_on("Route3",24,10);
        let (npc,_,_)=g.check_sight_trainer().unwrap();let root=g.npcs[npc].script.clone();
        // Synthetic pose/terrain fixture isolates the real FRLG camera path.
        let floor=g.map.block_at(24,10);for y in 6..10 {g.map.set_block(24,y,floor);}
        g.place_npc(&root,24,6,Direction::Down);g.npcs[npc].sight=6;
        g.npcs[npc].movement=NpcMovement::Fixed;g.npcs[npc].movement_type="MOVEMENT_TYPE_FACE_DOWN".into();
        idle(&mut g);
        let id=g.sight_anim.as_ref().unwrap().task.unwrap();
        let mut phases=Vec::new();let mut camera_positions=Vec::new();
        for _ in 0..500 {
            if g.sight_anim.is_none(){break;}
            let phase=g.native_field_tasks.pool.slots[usize::from(id)].data[0];
            if phases.last()!=Some(&phase){phases.push(phase);}
            if let Some(c)=g.sight_anim.as_ref().unwrap().camera {
                camera_positions.push(g.camera_event_tile(c));
                assert!(g.object_invisible[g.object_slot_for(ObjectSlotOwner::Camera(c)).unwrap()]);
            }
            assert!(g.battle.is_none());idle(&mut g);
        }
        assert!(phases.windows(3).any(|p|p==[13,14,2]),"FRLG camera branch: {phases:?}");
        assert!(camera_positions.contains(&(24,8)),"camera went two tiles north");
        assert!(g.camera_event.is_none()&&!g.camera_locked);
        assert_eq!(g.npcs[npc].tile(),(24,9));
    }
    #[test]
    fn sight_lock_allows_the_players_inflight_step_to_finish() {
        init_keys();let mut g=game_on("Route3",23,10);
        let mut key=InputState::new();key.press(GbButton::Right);
        for _ in 0..32 {key.begin_frame();g.update(&key);if g.actor.is_moving(){break;}}
        assert!(g.actor.is_moving());
        idle(&mut g);assert!(g.sight_anim.as_ref().is_some_and(|s|s.task.is_some()));
        for _ in 0..32 {idle(&mut g);if !g.actor.is_moving(){break;}}
        assert!(!g.actor.is_moving(),"the task cannot orphan the player's half-step");
        assert_eq!(g.actor.tile(),(24,10));
        assert!(g.script_lock);assert!(g.battle.is_none());
    }
}

#[cfg(test)]
mod detection_tests {
    use super::*;
    use super::super::tests::game_on;
    #[test]
    fn all_four_retail_rays_reach_the_common_intro_without_turning_the_player() {
        for (x,y,facing) in [(24,8,Direction::Down),(24,12,Direction::Up),
            (26,10,Direction::Left),(22,10,Direction::Right)] {
            init_keys();let mut g=game_on("Route3",24,10);
            let (npc,_,_)=g.check_sight_trainer().unwrap();let root=g.npcs[npc].script.clone();
            let floor=g.map.block_at(24,10);
            for tx in 22..=26 {for ty in 8..=12 {g.map.set_block(tx,ty,floor);}}
            g.place_npc(&root,x,y,facing);g.npcs[npc].sight=6;
            g.npcs[npc].movement=NpcMovement::Fixed;
            g.set_player_facing(Direction::Down);
            assert_eq!(g.check_sight_trainer().unwrap().0,npc);
            for _ in 0..250 {
                g.update(&InputState::new());
                assert_eq!(g.actor.facing(),Direction::Down);
                assert!(g.battle.is_none());
                if g.native_field_message.debug()["source"].is_string(){break;}
            }
            assert!(g.sight_anim.is_none());
            assert!(g.native_field_message.debug()["source"].as_str().is_some_and(|s|s.starts_with("Route3_Text_")));
        }
    }
    #[test]
    fn sight_masks_only_range_then_checks_object_and_elevation_collisions() {
        init_keys();let mut g=game_on("Route3",24,10);
        let (npc,_,distance)=g.check_sight_trainer().unwrap();g.npcs[npc].range=(1,1);
        assert!(g.trainer_sight_path_clear(npc,distance as u8+1),"movement range flag is ignored");
        let blocker=g.npcs.iter().enumerate().find(|(i,n)|*i!=npc&&n.active).unwrap().0;
        let other=g.npcs[blocker].script.clone();g.place_npc(&other,26,10,Direction::Down);
        assert!(!g.trainer_sight_path_clear(npc,distance as u8+1),"another ObjectEvent blocks the ray");
        g.place_npc(&other,26,11,Direction::Down);
        assert!(g.trainer_sight_path_clear(npc,distance as u8+1));
        let e=g.npcs[npc].elevation.as_ref().unwrap().current;assert_ne!(e,0);
        let block=g.map.block_at(24,10);let other_height=if e==2{3}else{2};
        g.map.set_block(24,10,(block&0xfff)|(other_height<<12));
        assert!(!g.trainer_sight_path_clear(npc,distance as u8+1),"elevation refusal precedes player collision");
    }
}

#[cfg(test)]
mod moving_trainer_test {
    use super::*;
    use super::super::tests::game_on;
    #[test]
    fn sight_uses_the_trainers_reserved_destination_instead_of_interpolated_pixels() {
        let mut g=game_on("Route3",24,10);let (npc,_,before)=g.check_sight_trainer().unwrap();
        assert!(before>0);let (x,y)=g.npcs[npc].tile();assert_eq!(g.npcs[npc].facing,Direction::Left);
        g.npcs[npc].walking_to=Some((x-1,y));
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.object_movement_coords[slot]=Some(((x-1,y),(x,y)));
        let (seen,_,after)=g.check_sight_trainer().unwrap();assert_eq!(seen,npc);assert_eq!(after,before-1);
        assert_eq!(g.npcs[npc].tile(),(x,y),"the sprite has not reached its reserved tile");
    }
}
