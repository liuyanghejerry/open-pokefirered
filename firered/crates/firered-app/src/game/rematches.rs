use super::*;

impl FireRedGame {
    /// CountBadges (overworld.c): count the eight native badge flags, not
    /// trainer defeats (Rocket Hideout's Giovanni does not give a badge).
    pub(super) fn badge_count(&self) -> usize {
        const BADGES: [&str; 8] = [
            "FLAG_BADGE01_GET", "FLAG_BADGE02_GET", "FLAG_BADGE03_GET",
            "FLAG_BADGE04_GET", "FLAG_BADGE05_GET", "FLAG_BADGE06_GET",
            "FLAG_BADGE07_GET", "FLAG_BADGE08_GET",
        ];
        BADGES
            .iter()
            .filter(|flag| self.flags.get(flag) == Some(true))
            .count()
    }

    /// IsMapTypeOutdoors (overworld.c:1228): ROUTE/TOWN/UNDERWATER/CITY/
    /// OCEAN_ROUTE only — caves (UNDERGROUND) and buildings (INDOOR) are
    /// not outdoor.
    pub(super) fn map_type_is_outdoor(map_type: &str) -> bool {
        matches!(
            map_type,
            "MAP_TYPE_ROUTE"
                | "MAP_TYPE_TOWN"
                | "MAP_TYPE_UNDERWATER"
                | "MAP_TYPE_CITY"
                | "MAP_TYPE_OCEAN_ROUTE"
        )
    }

    /// Strip the rematch stage suffix: YOUNGSTER_BEN_3 -> YOUNGSTER_BEN.
    pub(super) fn base_trainer_id(tid: &str) -> String {
        if let Some(pos) = tid.rfind('_') {
            let suffix = &tid[pos + 1..];
            if suffix == "2" || suffix == "3" || suffix == "4" {
                return tid[..pos].to_string();
            }
        }
        tid.to_string()
    }

    /// vs_seeker.c GetRematchTrainerId: individual defeated trainer flags and
    /// the original six slots determine the party, rather than win counters.
    pub(super) fn native_rematch_opponent(&self, base: &str) -> Option<String> {
        if self.has_studio_rematch_override(base) {
            let wins = self.rematch_wins.iter().find(|(id,_)|id==base).map_or(0,|(_,wins)|*wins);
            return self.rematch_table().next_stage(base,wins);
        }
        firered_data::rematches::NativeRematches::shared().opponent(
            base,
            |trainer| self.defeated_trainers.iter().any(|id| id == trainer),
            [
                self.has_flag("FLAG_GOT_VS_SEEKER"),
                self.has_flag("FLAG_WORLD_MAP_CELADON_CITY"),
                self.has_flag("FLAG_WORLD_MAP_FUCHSIA_CITY"),
                self.has_flag("FLAG_SYS_GAME_CLEAR"),
                self.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"),
            ],
        ).map(str::to_owned)
    }

    pub(super) fn rematch_local_id(&self, owner: Option<usize>) -> usize {
        owner.and_then(|i| self.npcs.get(i)).map(|n| n.local_id_num as usize)
            .unwrap_or(self.vars.get("VAR_LAST_TALKED") as usize)
    }

    pub(super) fn trainer_ready_for_rematch(&self, trainer: &str, local_id: usize) -> bool {
        if self.has_studio_rematch_override(trainer) {
            return self.rematch_table().is_rematchable(trainer)
                && (self.trainer_rematches.get(local_id)!=0 || self.rematch_ready.iter().any(|id|id==trainer));
        }
        firered_data::rematches::NativeRematches::shared().row_containing(trainer).is_some()
            && self.trainer_rematches.get(local_id) != 0
    }

    pub(super) fn has_studio_rematch_override(&self, trainer: &str) -> bool {
        self.studio.scene_draft.as_ref().is_some_and(|draft|draft.rematch_overrides.contains(trainer))
    }

    pub(super) fn rematch_response_index(&self, trainer: &str) -> u8 {
        if self.has_studio_rematch_override(trainer) {
            return u8::from(self.native_rematch_opponent(trainer).is_some());
        }
        firered_data::rematches::NativeRematches::shared().next_index(trainer,
            |id|self.defeated_trainers.iter().any(|defeated|defeated==id))
    }

    pub(super) fn record_rematch_win(&mut self, trainer: &str, rematch_base: Option<&str>) {
        let base = rematch_base.filter(|base|self.has_studio_rematch_override(base)).map(str::to_owned)
            .or_else(||firered_data::rematches::NativeRematches::shared().row_containing(trainer)
                .and_then(|row|row.slots[0].map(str::to_owned)))
            .or_else(||self.has_studio_rematch_override(trainer).then(||trainer.to_owned()));
        if let Some(base) = base {
            let advance = trainer != base || rematch_base.is_some();
            if let Some((_,wins)) = self.rematch_wins.iter_mut().find(|(id,_)|id==&base) {
                if advance {*wins=wins.saturating_add(1);}
            } else {self.rematch_wins.push((base.clone(),u32::from(advance)));}
            self.rematch_ready.retain(|id|id!=&base);
        }
    }

    /// HandleEndTurn_FinishBattle clears matching template slots for every
    /// trainer outcome before exit fade. It does not clear an arbitrary
    /// stale LastTalked slot; that is the rematch-only saved callback's job.
    pub(super) fn clear_rematch_states_by_trainer(&mut self, trainer: &str) {
        let table = firered_data::rematches::NativeRematches::shared();
        let Some(target) = table.row_containing(trainer) else { return; };
        for template in self.object_templates.slots().iter().take(self.events.objects.len()).copied().collect::<Vec<_>>() {
            let raw = template.bytes();
            if !matches!(u16::from_le_bytes([raw[12], raw[13]]), 1 | 3) { continue; }
            let Some(id) = firered_data::rematches::trainer_for_native_script(template.script()) else { continue; };
            if !table.row_containing(id).is_some_and(|row| std::ptr::eq(row, target)) { continue; }
            // Original GetRandomFaceDirectionMovementType is called even
            // though its result is discarded and even if no object is live.
            self.rng.next(4);
            self.trainer_rematches.set(template.local_id() as usize, 0);
            if let Some(i) = self.npcs.iter().position(|n| n.active && n.object_map == self.map.name()
                && n.local_id_num == u16::from(template.local_id())) {
                let facing_type = match self.npcs[i].facing {
                    Direction::Up => "MOVEMENT_TYPE_FACE_UP", Direction::Left => "MOVEMENT_TYPE_FACE_LEFT",
                    Direction::Right => "MOVEMENT_TYPE_FACE_RIGHT", _ => "MOVEMENT_TYPE_FACE_DOWN",
                };
                self.object_templates.set_movement_type(template.local_id(),
                    firered_data::object_templates::movement_type_number(facing_type).unwrap());
                let selected = self.object_slot_for(ObjectSlotOwner::Npc(i)) == Some(self.selected_object_slot);
                let direction=if selected {self.npcs[i].facing} else {Direction::Down};
                self.set_rematch_cardinal_movement(i,direction,true);
                // The original unchecked inactive-object fallback remains pending.
            }
        }
    }

    pub(super) fn reset_trainer_rematches(&mut self) {
        self.clear_flag("FLAG_SYS_VS_SEEKER_CHARGING");
        self.vs_seeker_ready_steps = 0;
        self.trainer_rematches.clear();
    }

    pub(super) fn update_vs_seeker_step_counter(&mut self) -> bool {
        if self.bag.count("VS_SEEKER") > 0 && self.vs_seeker_steps < 100 {
            self.vs_seeker_steps += 1;
        }
        if self.has_flag("FLAG_SYS_VS_SEEKER_CHARGING") {
            if self.vs_seeker_ready_steps < 100 { self.vs_seeker_ready_steps += 1; }
            if self.vs_seeker_ready_steps == 100 {
                self.reset_trainer_rematches(); self.vs_seeker_reset_pending=true; return true;
            }
        }
        false
    }

    pub(super) fn random_rematch_face(&mut self) -> Direction {
        match self.rng.next(4) {0=>Direction::Up,1=>Direction::Down,2=>Direction::Left,_=>Direction::Right}
    }

    pub(super) fn reset_rematch_live_movements_on_map_change(&mut self) {
        // Native scans physical ObjectEvents, not every map template.
        let owners:Vec<_>=self.object_slots.iter().filter_map(|owner|match owner {
            Some(ObjectSlotOwner::Npc(i)) if matches!(self.npcs[*i].movement,NpcMovement::RaiseHand(_))=>Some(*i),
            _=>None,
        }).collect();
        for i in owners {
            let direction=self.random_rematch_face();
            if self.npcs[i].active {self.set_rematch_cardinal_movement(i,direction,true);}
        }
    }

    pub(super) fn tick_vs_seeker_reset(&mut self) {
        if !self.vs_seeker_reset_pending || self.actor.is_moving() {return;}
        // Task_ResetObjectsRematchWantedState freezes in ObjectEvent order,
        // retaining earlier freezes while it waits for a later airborne object.
        let owners:Vec<_>=self.object_slots.iter().flatten().copied().collect();
        for owner in owners {
            match owner {
                ObjectSlotOwner::Npc(i) if self.npcs[i].active=>{
                    if self.npcs[i].trainer_idle.is_some_and(|idle|idle.single_active)
                        || self.npcs[i].walking_to.is_some() {return;}
                    self.freeze_npc(i);
                }
                ObjectSlotOwner::Camera(i) if self.camera_events[i].active=>self.freeze_camera_event(i),
                _=>{},
            }
        }
        // The subsequent reset special consumes one Random()%4 per raised
        // normal/buried template, including templates without a live object.
        let templates:Vec<_>=self.object_templates.slots().iter().take(self.events.objects.len()).copied().collect();
        for template in templates {
            let raw=template.bytes();
            if !matches!(u16::from_le_bytes([raw[12],raw[13]]),1|3)
                || !matches!(raw[9],0x4d|0x4e|0x4f) {continue;}
            let direction=self.random_rematch_face();
            let movement=match direction {Direction::Up=>"MOVEMENT_TYPE_FACE_UP",Direction::Down=>"MOVEMENT_TYPE_FACE_DOWN",
                Direction::Left=>"MOVEMENT_TYPE_FACE_LEFT",Direction::Right=>"MOVEMENT_TYPE_FACE_RIGHT"};
            self.object_templates.set_movement_type(template.local_id(),
                firered_data::object_templates::movement_type_number(movement).unwrap());
            if let Some(i)=self.npcs.iter().position(|n|n.active && n.object_map==self.map.name()
                && n.local_id_num==u16::from(template.local_id())) {
                self.set_rematch_cardinal_movement(i,direction,false);
            }
        }
        self.vs_seeker_reset_pending=false;
        self.clear_held_owner(ObjectSlotOwner::Player);
        self.unfreeze_npcs();
    }

    pub(super) fn vs_seeker_visible_trainers(&self) -> Vec<(usize, usize, String)> {
        let (px, py) = self.saved_player_position();
        // GatherNearbyTrainerInfo reads the current save templates in their
        // original order. A script replacement must not use cached NPC IDs.
        self.object_templates.slots().iter().take(self.events.objects.len()).filter_map(|template| {
            let raw = template.bytes();
            if !matches!(u16::from_le_bytes([raw[12], raw[13]]), 1 | 3) { return None; }
            let trainer = firered_data::rematches::trainer_for_native_script(template.script())?;
            let local = template.local_id();
            let (i, npc) = self.npcs.iter().enumerate().find(|(_, npc)| npc.active
                && npc.object_map == self.map.name() && npc.local_id_num == u16::from(local))?;
            if local as usize > self.events.objects.len() { return None; }
            let slot = self.object_slot_for(ObjectSlotOwner::Npc(i))?;
            if !self.object_slot_active(self.object_slots[slot]) { return None; }
            let (x, y) = self.object_movement_coords[slot].map(|(current, _)| current)
                .or(npc.walking_to).unwrap_or_else(|| npc.tile());
            ((x - px).abs() <= 7 && (y - py).abs() <= 5)
                .then(|| (i, local as usize, trainer.to_owned()))
        }).collect()
    }

    pub(super) fn start_player_held_movement(&mut self, instruction: firered_data::movement::Instruction) {
        let Some(slot) = self.object_slot_for(ObjectSlotOwner::Player) else { return; };
        let mut movement = MovementTask::new(None, vec![instruction]);
        movement.object_slot = Some((slot, self.object_slot_generation[slot], self.object_pool_epoch));
        self.object_held[slot] = Some(HeldMovement::Running);
        self.movements.push(movement);
    }

    pub(super) fn resolve_vs_seeker_responses(&mut self, task: &mut VsSeekerTask) {
        use firered_data::movement::{Instruction, Dir, Speed, Emote};
        let mut responses: Vec<(String, bool)> = Vec::new();
        let mut unfought = false;
        for (npc, local_id, trainer) in &task.visible {
            let movement = if !self.defeated_trainers.contains(trainer) {
                unfought = true;
                vec![Instruction::Emote(Emote::Exclamation), Instruction::StepEnd]
            } else {
                let index = self.rematch_response_index(trainer);
                let yes = if index == 0 { false } else {
                    let roll = self.rng.next(100);
                    responses.iter().find(|(id, _)| id == trainer)
                        .map(|(_, yes)| *yes).unwrap_or(roll >= 30)
                };
                responses.push((trainer.clone(), yes));
                if yes {
                    self.trainer_rematches.set(*local_id, index);
                    if self.has_studio_rematch_override(trainer) && !self.rematch_ready.contains(trainer) {
                        self.rematch_ready.push(trainer.clone());
                    }
                    let graphics = task.gathered.iter().find(|(local, _, _)| local==local_id).map(|(_,_,gfx)|*gfx).unwrap_or(0);
                    task.accepted.push((trainer.clone(), index, firered_data::trainer_idle::Kind::for_graphics(graphics)));
                    vec![Instruction::WalkInPlace { dir: Dir::Down, speed: Speed::Faster },
                        Instruction::Emote(Emote::DoubleExclamation), Instruction::StepEnd]
                } else { vec![Instruction::Emote(Emote::X), Instruction::StepEnd] }
            };
            self.queue_script_movement(MovementTask::new(Some(*npc), movement));
        }
        task.response = if !task.accepted.is_empty() { 2 } else if unfought { 1 } else { 0 };
        if task.response == 2 {
            self.sfx.play(firered_data::sfx::SE_PIN);
            self.set_flag("FLAG_SYS_VS_SEEKER_CHARGING");
            self.vs_seeker_ready_steps = 0;
        }
        let wait = MovementTask::new(None, vec![Instruction::Delay(16), Instruction::Delay(16),
            Instruction::Delay(16), Instruction::StepEnd]);
        if self.queue_script_movement(wait) {
            task.wait_slot = self.object_slot_for(ObjectSlotOwner::Player)
                .and_then(|slot|self.native_movement_channel(slot));
        }
    }

    pub(super) fn finish_vs_seeker_task(&mut self, task: &VsSeekerTask) {
        // Original loops accepted respondents outermost. Duplicate trainer
        // graphics may differ; the last accepted kind wins for all instances.
        for (trainer, index, kind) in &task.accepted {
            for (local_id, id, _) in &task.gathered {
                if id != trainer { continue; }
                self.trainer_rematches.set(*local_id, *index);
                let movement=kind.movement_type();
                if let Some(value)=firered_data::object_templates::movement_type_number(movement) {
                    self.object_templates.set_movement_type(*local_id as u8,value);
                }
                if let Some(i)=self.npcs.iter().position(|n|n.active && n.object_map==self.map.name()
                    && n.local_id_num as usize==*local_id) {
                    if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Npc(i)) {self.object_copyable_movements[slot]=0;}
                    let n=&mut self.npcs[i];
                    n.movement=NpcMovement::RaiseHand(*kind); n.movement_type=movement.into(); n.route_idx=0;
                    let mut idle=n.trainer_idle.unwrap_or_else(||firered_data::trainer_idle::Idle::new(*kind));
                    idle.kind=*kind; idle.movement_step=0; idle.x2=n.sprite_x2; idle.y2=n.jump_z as i16;
                    n.trainer_idle=Some(idle); n.trainer_face_pending=None;
                }
            }
        }
        self.clear_held_owner(ObjectSlotOwner::Player);
        self.release_script_movements();
        self.unfreeze_npcs();
    }

}
