//! Recorded FieldInput dispatch, in ProcessPlayerFieldInput's original order.
//! No key-driven player_step is run: QL_UpdateObject's recorded movements own
//! walking. Scene RAM counters/scripts are temporary until actual slot reload.
use super::*;

impl FireRedGame {
    pub(super) fn process_quest_log_field_input(&mut self, raw: [u8; 4]) -> bool {
        self.text_color = None;
        self.selected_object_slot = 0;
        self.vars.set("VAR_TEXT_COLOR",255);
        self.msg_signpost = false;
        if let Some((npc,tid,remaining))=self.check_sight_trainer() {
            self.select_object_event(npc);
            self.sight_anim=Some(SightAnim {npc,tid,phase:0,frame:0,remaining});
            self.raise_emote(Some(npc),firered_data::emotes::Emote::Exclamation);
            return true;
        }
        self.try_run_on_frame_map_script();
        if self.script_run.is_some() {return true;}
        let facing=self.actor.facing();
        let direction=match raw[2] {1=>Some(Direction::Down),2=>Some(Direction::Up),
            3=>Some(Direction::Left),4=>Some(Direction::Right),_=>None};
        let (x,y)=self.actor.tile();
        let behavior=self.map.behavior_at(x,y);
        if raw[0]&0x40!=0 {
            self.total_steps=self.total_steps.saturating_add(1);
            self.game_stats.increment("GAME_STAT_STEPS");
            // IncrementRenewableHiddenItemStepCounter never samples or draws
            // RNG. Regeneration belongs to the subsequent map-load owner.
            self.increment_renewable_item_step_counter();
            let cooldown=self.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER");
            if cooldown<500 {self.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER",cooldown+1);}
            self.tick_selphy_request_steps();
            if self.map.name()=="BirthIsland_Exterior" {
                let n=self.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER")+1;
                self.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER",if n>99 {0}else{n});
            }
            // TryStartStepBasedScript: coord, current-tile warp, dummy misc,
            // step-count owner, then repel. QL_STATE_PLAYBACK makes the native
            // TryStartStepCountScript return before friendship/poison/daycare.
            let coords:Vec<_>=self.events.coord_events.iter().filter(|c|c.x==x&&c.y==y
                && self.coord_elevation_matches(c.elevation)&&Self::coord_armed(c,&self.vars)).cloned().collect();
            for ce in coords {
                if let Some(script)=ce.script {
                    if self.run_coord_script(&script) {return true;}
                }
            }
            if self.quest_log_step_warp(behavior) {return true;}
            let forced_avatar=self.current_push.is_some();
            let forced_tile=matches!(behavior,0x40..=0x48|0x50..=0x53|0x13|0x23|0x54..=0x57);
            if !forced_avatar&&!forced_tile&&self.repel_steps>0 {
                self.repel_steps-=1;
                if self.repel_steps==0 {
                    self.start_script_at("EventScript_RepelWoreOff","EventScript_RepelWoreOff",None);
                    return true;
                }
            }
        }
        if raw[0]&2!=0 {
            if (direction.is_none()||direction==Some(facing))&&self.quest_log_walk_into_sign() {return true;}
            // TryStartQuestLogPlayback disabled wild encounters. The native
            // CheckStandardWildEncounter leaf returns before rolling RNG.
        }
        if raw[0]&0x10!=0&&direction==Some(facing) {
            if self.quest_log_arrow_warp(facing) {return true;}
            if self.quest_log_walk_into_sign() {return true;}
        }
        if raw[0]&1!=0 {
            let a=InputState::from_explicit_channels(GbButton::A.bit_mask(),0,GbButton::A.bit_mask());
            if self.process_a_field_interaction(&a) {return true;}
        }
        if raw[0]&0x20!=0&&direction==Some(facing)&&facing==Direction::Up {
            let (fx,fy)=(x,y-1);
            if self.map.behavior_at(fx,fy)==MB_WARP_DOOR {
                if let Some(warp)=self.quest_log_warp_at(fx,fy) {
                    if let Some(dest)=self.resolve_warp_dest(&warp) {
                        self.play_door_sound(fx,fy);
                        self.warp_anim=Some(WarpAnim {kind:WarpKind::Door,stage:0,frame:0,door:(fx,fy),dest,
                            dest_warp_id:warp.dest_warp_id as u8 as i8,offset:(0,0),forest:None,weather_fade:None});
                        return true;
                    }
                }
            }
        }
        // QL_RecordFieldInput masks START/SELECT out (0x00ff00f3). They are
        // not reconstructed as live user keys; actual A/B are skip controls.
        false
    }

    fn quest_log_step_warp(&mut self, behavior:u16)->bool {
        if !matches!(behavior,0x60|0x61|0x66|0x67|0x69|0x6a|0x6b|0x71) {return false;}
        let (x,y)=self.actor.tile();
        let Some(warp)=self.quest_log_warp_at(x,y) else {return false;};
        match behavior {
            MB_UP_ESCALATOR|MB_DOWN_ESCALATOR=>self.start_escalator_warp(&warp,behavior==MB_UP_ESCALATOR),
            MB_FALL_WARP=>{
                // The actual original script owns the invisible/fall timing.
                self.start_script_at("EventScript_DoFallWarp","EventScript_DoFallWarp",None);
                return true;
            }
            _=>self.start_fade_warp(&warp),
        }
        self.warp_anim.is_some()
    }

    fn quest_log_arrow_warp(&mut self, facing:Direction)->bool {
        let (x,y)=self.actor.tile();let behavior=self.map.behavior_at(x,y);
        let Some(warp)=self.quest_log_warp_at(x,y) else {return false;};
        if arrow_warp_direction(behavior)==Some(facing) {
            self.start_fade_warp(&warp);
            return self.warp_anim.is_some();
        }
        let stairs=matches!((behavior,facing),
            (MB_UP_RIGHT_STAIR_WARP|MB_DOWN_RIGHT_STAIR_WARP,Direction::Right)
            |(MB_UP_LEFT_STAIR_WARP|MB_DOWN_LEFT_STAIR_WARP,Direction::Left));
        if stairs {self.start_stair_warp(&warp,behavior);return self.warp_anim.is_some();}
        false
    }

    fn quest_log_warp_at(&self,x:i32,y:i32)->Option<WarpEvent> {
        let elevation=self.player_elevation.as_ref().map_or(0,|e|e.current);
        self.events.warps.iter().find(|w|w.x==x&&w.y==y&&(w.elevation==0||w.elevation==elevation)).cloned()
    }

    fn quest_log_walk_into_sign(&mut self)->bool {
        let facing=self.actor.facing();
        if matches!(facing,Direction::Left|Direction::Right) {return false;}
        let (x,y)=self.actor.tile();let fy=if facing==Direction::Up {y-1}else{y+1};
        let behavior=self.map.behavior_at(x,fy);
        let label=match behavior {
            0x87 if facing==Direction::Up=>Some("EventScript_PokecenterSign".to_string()),
            0x88 if facing==Direction::Up=>Some("EventScript_PokemartSign".to_string()),
            0x91=>Some("EventScript_Indigo_UltimateGoal".to_string()),
            0x92=>Some("EventScript_Indigo_HighestAuthority".to_string()),
            0x84=>self.events.bg_events.iter().find(|b|b.x==x&&b.y==fy)
                .map(|b|if matches!(b.script.as_str(),""|"0"|"NULL") {
                    "EventScript_TestSignpostMsg".into()
                } else {b.script.clone()}),
            _=>None,
        };
        let Some(label)=label else {return false;};
        if !self.start_script(&label,None) {return false;}
        self.vars.set("VAR_FACING",if facing==Direction::Up {2}else{1});
        self.msg_signpost=true;self.walkaway_inhibit=6;self.msgbox_cancelable=true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn field(map:&str,x:i32,y:i32,direction:Direction)->FireRedGame {
        let mut g=FireRedGame::new(map).unwrap();
        g.script_run=None;g.script_lock=false;g.script_lock_all=false;g.dialogue=None;
        g.actor.place(x,y,direction);
        g.player_elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(x,y)));
        g
    }
    #[test]
    fn quest_log_recorded_step_caps_native_renewable_counter_without_sampling_or_rng() {
        for counter in [0,1498,1499,1500,u16::MAX] {
            let mut g=field("PalletTown_PlayersHouse_1F",7,5,Direction::Right);
            g.total_steps=1499;
            g.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",counter);
            let rng=(g.rng.state(),g.rng.calls());
            let flags=g.flags.saved_names();
            assert!(!g.process_quest_log_field_input([0x40,0,4,0]));
            assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),if counter<1500 {counter+1}else{counter});
            assert_eq!((g.rng.state(),g.rng.calls()),rng);
            assert_eq!(g.flags.saved_names(),flags);
            assert_eq!(g.total_steps,1500);
        }
    }
    #[test]
    fn quest_log_recorded_took_step_alone_dispatches_native_oak_coord_without_walking() {
        // Controlled field-input leaf, using the actual source coord event:
        // Pallet(12,1), elevation3, VAR_MAP_SCENE_PALLET_TOWN_OAK=0.
        let mut g=field("PalletTown",12,1,Direction::Up);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_OAK",0);
        assert!(!g.process_quest_log_field_input([0,0,2,0]));
        assert!(g.script_run.is_none());
        assert!(g.process_quest_log_field_input([0x40,0,2,0]));
        assert!(g.script_run.is_some());assert_eq!(g.actor.tile(),(12,1));
    }
    #[test]
    fn quest_log_coord_elevation_mismatch_does_not_start_story_script() {
        let mut g=field("PalletTown",12,1,Direction::Up);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_OAK",0);
        g.player_elevation.as_mut().unwrap().previous=2;
        assert!(!g.process_quest_log_field_input([0x40,0,2,0]));
        assert!(g.script_run.is_none());assert_eq!(g.actor.tile(),(12,1));
    }
    #[test]
    fn quest_log_house_arrow_uses_held_direction_not_door_or_generic_step_bit() {
        let mut g=field("PalletTown_PlayersHouse_1F",4,8,Direction::Down);
        assert_eq!(g.map.behavior_at(4,8),MB_SOUTH_ARROW_WARP);
        assert!(!g.process_quest_log_field_input([0x20,0,1,0]));
        assert!(g.warp_anim.is_none());
        assert!(!g.process_quest_log_field_input([0x40,0,1,0]));
        assert!(g.warp_anim.is_none());
        assert!(!g.process_quest_log_field_input([0x10,0,2,0]));
        assert!(g.process_quest_log_field_input([0x10,0,1,0]));
        assert!(g.warp_anim.is_some());assert_eq!(g.actor.tile(),(4,8));
    }
    #[test]
    fn quest_log_door_input_requires_north_and_matching_facing() {
        let mut g=field("PalletTown",6,8,Direction::Down);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_OAK",1);
        assert_eq!(g.map.behavior_at(6,7),MB_WARP_DOOR);
        assert!(!g.process_quest_log_field_input([0x20,0,2,0]));
        g.actor.place(6,8,Direction::Up);
        assert!(g.process_quest_log_field_input([0x20,0,2,0]));
        assert!(matches!(g.warp_anim.as_ref().map(|w|&w.kind),Some(WarpKind::Door)));
        assert_eq!(g.actor.tile(),(6,8));
    }
    #[test]
    fn quest_log_nonzero_unhandled_flags_are_false_and_start_select_are_not_replayed() {
        let mut g=field("PalletTown_PlayersHouse_1F",7,5,Direction::Right);
        for raw in [[0x0c,0,4,0],[0x10,0,3,0],[0x82,0,0,0]] {
            assert!(!g.process_quest_log_field_input(raw),"raw{raw:?} has no successful native handler");
            assert_eq!(g.actor.tile(),(7,5));
            assert!(g.menu.is_none());assert!(g.warp_anim.is_none());assert!(g.script_run.is_none());
        }
    }
}
