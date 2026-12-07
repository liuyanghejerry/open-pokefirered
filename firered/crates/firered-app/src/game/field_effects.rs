use super::*;

impl FireRedGame {
    pub(super) fn run_field_effect(&mut self, effect: &str) -> bool {
        if effect == "FLDEFF_PHOTO_FLASH" {
            self.start_photo_flash();
            return true;
        }
        if effect == "FLDEFF_USE_WATERFALL" {return self.start_waterfall_climb();}
        if effect == "FLDEFF_USE_SURF" {
            self.start_surf_music();
            self.start_surf_effect();
            // Direct script entry has no party-menu fade/black hold.
            if let Some(e)=self.surf_effect.as_mut() {e.hold=0;e.fade=16;}
            return true;
        }
        if effect=="FLDEFF_SWEET_SCENT" {
            self.start_show_mon(Some(ShowMonAfter::SweetScent));
            return true;
        }
        if effect == "FLDEFF_DESTROY_DEOXYS_ROCK" {
            if let Some(npc) = self.npcs.iter().position(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle" && !n.hidden) {
                self.deoxys_rock_burst = Some(DeoxysRockBurst { npc, frame: 0,
                    center: (self.npcs[npc].px as i32 + 8, self.npcs[npc].py as i32 - 4) });
            }
            return true;
        }
        if effect == "FLDEFF_POKECENTER_HEAL" || effect == "FLDEFF_HALL_OF_FAME_RECORD" {
            // `FldEff_PokecenterHeal` (:756-769) and
            // `FldEff_HallOfFameRecord` (:809-820): `CalculatePlayerPartyCount`
            // balls, then the animation owns the field until its own end. The
            // record's three own constants are the kind (`HealEffect`).
            let kind = if effect == "FLDEFF_HALL_OF_FAME_RECORD" {
                HealEffect::HallOfFame
            } else {
                HealEffect::Pokecenter
            };
            let Some(effect) = PokeHeal::new(kind, self.party.len()) else {
                self.note_script_gap("healing_effect_requires_one_to_six_party_members");
                return false;
            };
            self.poke_heal = Some(effect);
            return true;
        }
        // The field moves' own "show mon" beat (M814): every `FldEff_Use*`
        // starts with `CreateFieldEffectShowMon` (src/fldeff_cut.c:171,
        // fldeff_rocksmash.c:108, fldeff_strength.c:29, fldeff_flash.c:177,
        // fldeff_teleport.c:35, fldeff_dig.c:31, fldeff_sweetscent.c:46), and
        // two of them count the use while they are at it.
        if let Some(stat) = match effect {
            "FLDEFF_USE_CUT_ON_TREE" | "FLDEFF_USE_CUT_ON_GRASS" => Some("GAME_STAT_USED_CUT"),
            "FLDEFF_USE_ROCK_SMASH" => Some("GAME_STAT_USED_ROCK_SMASH"),
            _ => None,
        } {
            self.game_stats.increment(stat);
        }
        if effect=="FLDEFF_USE_TELEPORT" || effect=="FLDEFF_USE_DIG" {
            self.bike_riding=false;self.surfing=false;self.player_riding=false;self.surf_blob=None;
            self.player_jump_z=0;self.reset_player_animation();
            self.start_show_mon(Some(if effect=="FLDEFF_USE_DIG" {ShowMonAfter::Dig}else{ShowMonAfter::Teleport}));
            return true;
        }
        if matches!(
            effect,
            // The three obstacle effects whose *own* scripts do the visible
            // work in the port too (`EventScript_CutTree` / `_StrengthBoulder`
            // follow up with `applymovement` + `removeobject`, which the port
            // plays). The rest (SURF / WATERFALL / DIVE / FLASH / …) drive
            // field state the port only has on its button paths, so they stop
            // the run here instead of silently doing nothing.
            "FLDEFF_USE_CUT_ON_TREE"
                | "FLDEFF_USE_ROCK_SMASH"
                | "FLDEFF_USE_STRENGTH"
                // (FLDEFF_POKECENTER_HEAL is started below, not accepted as
                // a no-op: it is the balls-on-the-machine animation.)
        ) {
            if effect == "FLDEFF_USE_STRENGTH" {
                // FldEff_UseStrength copies the selected party nickname into
                // gStringVar1 before its show-mon task (fldeff_strength.c).
                let slot = self.field_effect_args.get(&0).copied().unwrap_or(0) as usize;
                self.script_strings[0] = self.party.get(slot)
                    .map(|mon| mon.display_name().to_string()).unwrap_or_default();
            }
            self.start_show_mon(None);
            return true;
        }
        self.start_icon_effect(effect)
    }

    /// `CreateFieldEffectShowMon` (src/fldeff_rocksmash.c:39-43): the party
    /// member the script named (`setfieldeffectargument 0, VAR_RESULT`, or the
    /// page's own cursor for the party-menu entry) is the one that comes out.
    pub(super) fn start_show_mon(&mut self, after: Option<ShowMonAfter>) {
        let mon = self
            .field_effect_args
            .get(&0)
            .copied()
            .map(usize::from)
            .unwrap_or(0)
            .min(self.party.len().saturating_sub(1));
        // `FldEff_FieldMoveShowMon` (src/field_effect.c:2577-2586) picks the
        // task by the map type: outdoors the window opens from a dot, indoors
        // a banner slides through a fixed band.
        let indoor = !Self::map_type_is_outdoor(self.map.instance_map_type());
        let config=firered_data::field_animation::settings();
        self.show_mon = Some(ShowMonEffect {
            mon,
            toss: config.toss_frames as u32,
            step: 0,
            window: if indoor { (0, config.indoor_top, 0xF0, config.indoor_bottom) } else { (0xF0, config.outdoor_center, 0xF1, config.outdoor_center+1) },
            scroll: 0,
            mon_x: 0x140,
            mon_step: 0,
            hold: 0,
            open: false,
            indoor,
            banner: 0,
            after,
        });
        self.script_overlay = Some(ScriptOverlay::ShowMon);
    }

    /// One frame of the beat; `false` once it is over (the ROM's
    /// `FieldEffectActiveListRemove` + `ScriptContext_Enable`).
    pub(super) fn native_warp_data(map:&str,x:i32,y:i32,id:i8)->firered_data::heal_locations::LastHealWarp {
        let Some(n)=firered_data::rom_maps::map_numeric_of(map) else {
            return firered_data::heal_locations::LastHealWarp::DUMMY;
        };
        let x=(x as i16).to_le_bytes();let y=(y as i16).to_le_bytes();
        firered_data::heal_locations::LastHealWarp([(n>>8) as u8,n as u8,id as u8,0,x[0],x[1],y[0],y[1]])
    }

    pub(super) fn reset_state_after_escape(&mut self) {
        for flag in ["FLAG_SYS_ON_CYCLING_ROAD","FLAG_SYS_CRUISE_MODE","FLAG_SYS_SAFARI_MODE",
            "FLAG_SYS_USE_STRENGTH","FLAG_SYS_FLASH_ACTIVE","FLAG_SYS_QL_DEPARTED"] {self.clear_flag(flag);}
        for var in ["VAR_MAP_SCENE_ROUTE16","VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE","VAR_QL_ENTRANCE"] {self.vars.set(var,0);}
        self.flash_active=false;self.safari_active=false;
    }
    pub(super) fn reset_state_after_teleport(&mut self) {
        self.reset_state_after_escape();
        self.bike_riding=false;self.surfing=false;self.player_riding=false;self.surf_blob=None;
        self.player_jump_z=0;self.reset_player_animation();
    }

    pub(super) fn teleport_facing(&self)->u8 {
        match self.actor.facing() {Direction::Down=>1,Direction::Up=>2,Direction::Left=>3,Direction::Right=>4}
    }
    /// ObjectEventTurn changes direction and starts/seeks the face animation;
    /// it does not issue a held movement, ShiftStill coords or a copyable action.
    pub(super) fn teleport_turn(&mut self,direction:u8) {
        self.actor.set_facing(match direction {1=>Direction::Down,2=>Direction::Up,3=>Direction::Left,_=>Direction::Right});
        if self.player_inanimate {return;}
        let id=self.player_graphics_id();
        if self.player_animation_graphics!=id {self.reset_player_animation();}
        let number=self.player_animation_direction();
        self.player_animation.start(number);
        let tables=firered_data::object_animation::ObjectAnimations::shared();
        self.player_animation_error=tables.program(tables.table_for_graphics(id,&self.vars),number)
            .and_then(|p|self.player_animation.seek(p,0,false)).err();
    }
    pub(super) fn teleport_freeze_field(&mut self) {
        self.script_lock=true;self.script_lock_all=true;self.script_lock_owner=None;
        for owner in self.object_slots.into_iter().flatten() {
            match owner {ObjectSlotOwner::Npc(i)=>self.freeze_npc(i),
                ObjectSlotOwner::Camera(i)=>self.freeze_camera_event(i),_=>{}}
        }
        // CameraObjectReset2 follows Sprite y without producing camera deltas.
        self.camera_locked=true;self.camera_object=None;
    }
    pub(super) fn start_teleport_task(&mut self) {
        let y=self.object_visibility_bounds(ObjectSlotOwner::Player).position.1;
        let mut phase=firered_data::teleport_phase::PhaseState::departure(self.teleport_facing(),self.object_subsprite_mode(ObjectSlotOwner::Player),y);
        phase.priority=self.object_priority(ObjectSlotOwner::Player);
        phase.data=[0;16]; // CreateTask clears data; task1 captures facing on its first callback.
        self.teleport_task=Some(TeleportTask {stage:TeleportStage::Initialize,phase,initial_y:y});
    }
    pub(super) fn tick_teleport_task(&mut self) {
        let Some(mut t)=self.teleport_task.take() else {return;};
        match t.stage {
            TeleportStage::Initialize=> {
                self.teleport_freeze_field();
                let y=self.object_visibility_bounds(ObjectSlotOwner::Player).position.1;
                t.initial_y=y;
                t.phase=firered_data::teleport_phase::PhaseState::departure(self.teleport_facing(),self.object_subsprite_mode(ObjectSlotOwner::Player),y);
                t.phase.priority=self.object_priority(ObjectSlotOwner::Player);
                t.stage=TeleportStage::Departure;
            }
            TeleportStage::Departure=> {
                let old=t.phase.direction;
                t.phase.subsprite=self.object_subsprite_mode(ObjectSlotOwner::Player);
                let signals=t.phase.step_departure();
                if t.phase.direction!=old {self.teleport_turn(t.phase.direction);}
                self.player_sprite_y_offset=t.phase.y.wrapping_sub(t.initial_y);
                self.teleport_sprite_priority=Some(t.phase.priority);
                self.set_object_subsprite_mode(ObjectSlotOwner::Player,t.phase.subsprite);
                if signals.rise_sound {self.sfx.play(firered_data::sfx::SE_WARP_IN);}
                if signals.fade_out {
                    // Native task3 polls the old sWarpDestination, before task4
                    // copies lastHealLocation. Do not preselect the heal point.
                    if let Some(map)=self.warp_destination.map() {
                        let song=firered_data::sfx::id_of(GameMap::music(map));
                        if !self.has_flag("FLAG_DONT_TRANSITION_MUSIC") && song!=self.sfx.current_bgm() {
                            let speed=if matches!(GameMap::map_type(map),"MAP_TYPE_INDOOR"|"MAP_TYPE_SECRET_BASE") {2}else{4};
                            self.sfx.fade_out_map_music(speed);
                        }
                    }
                    // Natural party TELEPORT leaves an outdoor current warp;
                    // outdoor-to-outdoor MapTransitionIsEnter returns FALSE.
                    self.start_screen_fade("FADE_TO_BLACK",0);
                    t.stage=TeleportStage::WaitForWarp;
                }
            }
            TeleportStage::WaitForWarp=> {
                if self.screen_fade.is_none() && self.sfx.map_music_stopped() {
                    let Some((map,x,y))=self.last_heal_teleport_destination() else {
                        self.teleport_task=Some(t);return;
                    };
                    let destination=self.last_heal_warp;
                    // ResetInitialPlayerAvatarState selects SOUTH for the ordinary heal tiles.
                    self.actor.set_facing(Direction::Down);
                    self.camera_locked=false;self.enter_map_at_warp(&map,x,y,destination.warp_id());
                    self.warp_destination=destination;
                    self.play_special_map_music();
                    self.start_screen_fade("FADE_FROM_BLACK",0);
                    self.teleport_weather_palette_state=1;
                    self.teleport_freeze_field();
                    self.set_object_invisible(ObjectSlotOwner::Player,true);
                    let y=self.object_visibility_bounds(ObjectSlotOwner::Player).position.1;
                    t.initial_y=y;
                    t.phase=firered_data::teleport_phase::PhaseState::arrival_waiting(self.teleport_facing(),self.object_subsprite_mode(ObjectSlotOwner::Player),y,0);
                    t.stage=TeleportStage::ArrivalWeather;
                }
            }
            TeleportStage::ArrivalWeather=> {
                let bounds=self.object_visibility_bounds(ObjectSlotOwner::Player);
                t.phase.subsprite=self.object_subsprite_mode(ObjectSlotOwner::Player);
                let signals=t.phase.step_arrival_initialization(self.teleport_weather_palette_state,
                    bounds.corner.1,bounds.camera_offset.map_or(0,|c|c.1));
                if signals.show_player {
                    self.set_object_invisible(ObjectSlotOwner::Player,false);
                    self.player_jump_z=i32::from(t.phase.y2);
                    self.sfx.play(firered_data::sfx::SE_WARP_IN);
                    t.stage=TeleportStage::Arrival;
                }
            }
            TeleportStage::Arrival=> {
                let old=t.phase.direction;t.phase.subsprite=self.object_subsprite_mode(ObjectSlotOwner::Player);let signals=t.phase.step_arrival();
                if t.phase.direction!=old {self.teleport_turn(t.phase.direction);}
                self.player_jump_z=i32::from(t.phase.y2);
                self.teleport_sprite_priority=Some(t.phase.priority);
                self.set_object_subsprite_mode(ObjectSlotOwner::Player,t.phase.subsprite);
                if signals.restored_ground {
                    let (current,previous)=self.object_ground_coords(ObjectSlotOwner::Player);
                    self.spawn_grass_rustle(current.0,current.1,previous,RustleOwner::Player,false);
                    if !self.player_elevation.as_ref().is_some_and(|e|e.fixed_priority) {
                        self.teleport_sprite_priority=None;
                        t.phase.priority=self.object_priority(ObjectSlotOwner::Player);
                    }
                }
                if signals.finish {
                    self.script_lock=false;self.script_lock_all=false;
                    self.camera_locked=false;self.camera_object=None;
                    self.unfreeze_npcs();self.center_camera();self.camera.update(0.0);
                    self.player_sprite_y_offset=0;self.player_jump_z=0;self.teleport_sprite_priority=None;
                    return;
                }
            }
        }
        self.teleport_task=Some(t);
    }

    pub(super) fn rope_motion_state(&self)->firered_data::rope_motion::RopeMotion {
        let py=firered_data::platform::round_f32_i32(self.actor.py());
        firered_data::rope_motion::RopeMotion {data:[0;16],y2:self.player_jump_z as i16,
            priority:self.object_priority(ObjectSlotOwner::Player),
            subpriority:self.object_subpriority(ObjectSlotOwner::Player,py,firered_data::platform::round_f32_i32(self.camera.position.y)) as u8,
            subsprite:self.object_subsprite_mode(ObjectSlotOwner::Player),fixed_priority:self.player_elevation.as_ref().is_some_and(|e|e.fixed_priority)}
    }
    pub(super) fn freeze_rope_field(&mut self) {
        self.script_lock=true;self.script_lock_all=true;self.script_lock_owner=None;
        for owner in self.object_slots.into_iter().flatten() {
            match owner {ObjectSlotOwner::Npc(i)=>self.freeze_npc(i),
                ObjectSlotOwner::Camera(i)=>self.freeze_camera_event(i),_=>{}}
        }
    }
    pub(super) fn start_rope_task(&mut self) {
        self.freeze_rope_field();
        self.rope_task=Some(RopeTask {stage:RopeStage::Initialize,data:[0;16],motion:self.rope_motion_state()});
    }
    pub(super) fn spin_rope_player(&mut self,data:&mut [i16;16],delay:usize,turns:usize)->u8 {
        let held=self.held_state(ObjectSlotOwner::Player);
        let mut spin=firered_data::rope_spin::Spin {delay:data[delay],turns:data[turns]};
        let decision=spin.step(self.teleport_facing(),self.actor.is_moving(),held.is_some(),held==Some(HeldMovement::Finished));
        data[delay]=spin.delay;data[turns]=spin.turns;
        if decision.clear_finished {self.clear_finished_held_owner(ObjectSlotOwner::Player);}
        if decision.accepted {
            if let Some(dir)=decision.face {
                if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {
                    let selected=self.selected_object_slot;self.selected_object_slot=slot;
                    self.face_selected_object(match dir {1=>Direction::Down,2=>Direction::Up,3=>Direction::Left,_=>Direction::Right});
                    self.selected_object_slot=selected;
                }
            }
        }
        decision.direction
    }
    pub(super) fn apply_rope_motion(&mut self,t:&RopeTask,signals:firered_data::rope_motion::Signals) {
        self.player_jump_z=i32::from(t.motion.y2);
        self.rope_sprite_state=Some((t.motion.priority,t.motion.subpriority,t.motion.subsprite));
        self.set_object_subsprite_mode(ObjectSlotOwner::Player,t.motion.subsprite);
        if t.motion.fixed_priority {
            self.set_object_fixed_priority(ObjectSlotOwner::Player,true,Some(t.motion.subpriority));
        }
        if signals.camera_reset_2 {self.camera_locked=true;self.camera_object=None;}
        if signals.camera_reset_1 {self.camera_locked=false;self.camera_object=None;self.center_camera();self.camera.update(0.0);}
        if signals.click_sound {self.sfx.play(30); // SE_CLICK
}
    }
    pub(super) fn rope_fade_old_music(&mut self) {
        // Native polls the previous destination before copying escapeWarp.
        if let Some(map)=self.warp_destination.map() {
            let song=firered_data::sfx::id_of(GameMap::music(map));
            if !self.has_flag("FLAG_DONT_TRANSITION_MUSIC") && song!=self.sfx.current_bgm() {
                let speed=if matches!(GameMap::map_type(map),"MAP_TYPE_INDOOR"|"MAP_TYPE_SECRET_BASE") {2}else{4};
                self.sfx.fade_out_map_music(speed);
            }
        }
    }
    pub(super) fn tick_rope_task(&mut self) {
        let Some(mut t)=self.rope_task.take() else {return;};
        match t.stage {
            RopeStage::Initialize=>{
                t.data[0]=1;t.data[13]=64;t.data[14]=i16::from(self.teleport_facing());t.data[15]=0;
                t.stage=RopeStage::Departure;
            }
            RopeStage::Departure|RopeStage::WaitForWarp=>{
                self.spin_rope_player(&mut t.data,1,2);
                if t.data[3]<60 {
                    t.data[3]+=1;if t.data[3]==20 {self.sfx.play(firered_data::sfx::SE_WARP_IN);}
                } else if t.data[4]==0 {
                    t.motion.data[0]=t.data[5];t.motion.data[1]=t.data[6];
                    t.motion.subsprite=self.object_subsprite_mode(ObjectSlotOwner::Player);
                    let signals=t.motion.step_out();
                    t.data[5]=t.motion.data[0];t.data[6]=t.motion.data[1];
                    self.apply_rope_motion(&t,signals);
                    if !signals.moving {
                        self.rope_fade_old_music();self.start_screen_fade("FADE_TO_BLACK",0);
                        t.data[4]=1;t.stage=RopeStage::WaitForWarp;
                    }
                }
                if t.data[4]!=0 && self.screen_fade.is_none() && self.sfx.map_music_stopped() {
                    if let Some((map,x,y))=self.escape_destination() {
                        let raw=self.escape_warp_data;
                        // Ordinary ResetInitialPlayerAvatarState after load faces south.
                        self.bike_riding=false;self.surfing=false;self.player_riding=false;self.surf_blob=None;
                        self.actor.set_facing(Direction::Down);self.camera_locked=false;
                        self.enter_map_at_warp(&map,x,y,raw.warp_id());
                        // LoadMap recreates the player Sprite with zero y2.
                        self.player_jump_z=0;
                        self.warp_destination=firered_data::heal_locations::LastHealWarp(raw.0);
                        self.play_special_map_music();self.start_screen_fade("FADE_FROM_BLACK",0);
                        self.teleport_weather_palette_state=1;self.freeze_rope_field();
                        self.set_object_invisible(ObjectSlotOwner::Player,true);
                        t.data=[0;16];t.motion=self.rope_motion_state();t.stage=RopeStage::ArrivalWeather;
                    }
                }
            }
            RopeStage::ArrivalWeather=>{
                if self.teleport_weather_palette_state!=1 {
                    self.sfx.play(firered_data::sfx::SE_WARP_OUT);
                    t.data[15]=i16::from(self.teleport_facing());t.data[0]=1;t.stage=RopeStage::Arrival;
                }
            }
            RopeStage::Arrival=>{
                t.motion.data[0]=t.data[1];t.motion.data[1]=t.data[2];
                t.motion.data[2..5].copy_from_slice(&t.data[3..6]);
                t.motion.subsprite=self.object_subsprite_mode(ObjectSlotOwner::Player);
                let signals=t.motion.step_in();
                t.data[1]=t.motion.data[0];t.data[2]=t.motion.data[1];t.data[3..6].copy_from_slice(&t.motion.data[2..5]);
                self.apply_rope_motion(&t,signals);
                self.set_object_invisible(ObjectSlotOwner::Player,false);
                if t.data[6]<8 {t.data[6]+=1;}
                else if t.data[7]==0 {
                    t.data[6]=t.data[6].wrapping_add(1);
                    t.data[8]=i16::from(self.spin_rope_player(&mut t.data,9,10));
                    if t.data[6]>=50 && t.data[8]==t.data[15] {t.data[7]=1;}
                }
                if !signals.moving && t.data[8]==t.data[15] && self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished) {
                    self.set_object_invisible(ObjectSlotOwner::Player,false);
                    self.set_object_fixed_priority(ObjectSlotOwner::Player,false,None);
                    self.rope_sprite_state=None;self.script_lock=false;self.script_lock_all=false;
                    self.unfreeze_npcs();return;
                }
            }
        }
        self.rope_task=Some(t);
    }

    pub(super) fn tick_show_mon(&mut self) -> bool {
        let Some(mut e) = self.show_mon.take() else {
            return false;
        };
        // `Task_FieldEffectShowMon_WaitPlayerAnim`: nothing else starts until
        // the player's toss is through.
        if e.toss > 0 {
            e.toss -= 1;
            self.show_mon = Some(e);
            return true;
        }
        let config = firered_data::field_animation::settings();
        match e.step {
            // `ShowMonEffect_Outdoors_1`: the window starts as a 2x2 dot in the
            // middle of the screen. (`…_Indoors_1` only stores the BG0 scroll
            // and the vblank callback — its band is the window from the start.)
            0 => {
                if !e.indoor {
                    e.window = (0xF0, config.outdoor_center, 0xF1, config.outdoor_center+1);
                }
                e.step = 1;
            }
            // `…_2`: the streaks go into BG0 — the port's assets are loaded,
            // so this is the one frame the ROM spends copying them.
            1 => {
                e.step = 2;
            }
            // Outdoors `…_3`: the window opens 16px a frame to the left and
            // 2px up and down, to the (0,0x28)-(0xF1,0x78) band — the streaks
            // sweep with it. Indoors the band is the window from the start and
            // the *banner* slides in instead (`SlideIndoorBannerOnscreen`: two
            // pixels of its own 32-pixel width a frame).
            2 => {
                e.scroll -= config.scroll_speed;
                if e.indoor {
                    e.banner = (e.banner + config.banner_speed).min(32);
                    if e.banner >= 32 {
                        e.open = true;
                        e.step = 3;
                    }
                } else {
                    let (l, t, r, b) = e.window;
                    let l = (l - config.open_x_speed).max(0);
                    let t = (t - config.open_y_speed).max(config.outdoor_top);
                    let b = (b + config.open_y_speed).min(config.outdoor_bottom);
                    e.window = (l, t, r, b);
                    if l == 0 && t == config.outdoor_top && b == config.outdoor_bottom {
                        e.open = true;
                        e.step = 3;
                    }
                }
            }
            // `…_4` + `SpriteCB_FieldMoveMonSlideOnscreen/WaitAfterCry/
            // SlideOffscreen`: in 20px a frame to x = 0x78, hold 30 frames with
            // the cry, then out to past -0x40.
            3 => match e.mon_step {
                0 => {
                    e.mon_x -= config.mon_speed;
                    e.scroll -= config.scroll_speed; // `…_4` scrolls BG0 while the mon slides
                    if e.mon_x <= config.mon_stop_x {
                        e.mon_x = config.mon_stop_x;
                        e.mon_step = 1;
                        e.hold = config.hold_frames as u32;
                        if let Some(mon) = self.party.get(e.mon) {
                            let species = mon.species.clone();
                            // EggHatch_3 calls PlayCry_Normal unconditionally.
                            self.sfx.cry(&species, firered_data::cries::CryMode::Normal, 0);
                        }
                    }
                }
                1 => {
                    e.scroll -= config.scroll_speed;
                    if e.hold > 0 {
                        e.hold -= 1;
                    } else {
                        e.mon_step = 2;
                    }
                }
                2 => {
                    e.mon_x -= config.mon_speed;
                    e.scroll -= config.scroll_speed;
                    if e.mon_x < -0x40 {
                        e.mon_step = 3;
                        e.open = false;
                        e.step = 4;
                    }
                }
                _ => {}
            },
            // Outdoors `…_5`: the window closes back to the 0x50 slit, 6px a
            // frame. Indoors the banner slides back out (`SlideIndoorBanner
            // Offscreen`) and the window is switched off outright (`WIN1H/V`
            // = 0xFFFF).
            4 => {
                e.scroll -= config.scroll_speed; // the sweep keeps going while it closes
                if e.indoor {
                    e.banner = (e.banner - config.banner_speed).max(0);
                    if e.banner == 0 {
                        e.open = false;
                        e.step = 5;
                    }
                } else {
                    let (l, t, r, b) = e.window;
                    let t = (t + config.close_y_speed).min(config.outdoor_center);
                    let b = (b - config.close_y_speed).max(config.outdoor_center+1);
                    e.window = (l, t, r, b);
                    if t == config.outdoor_center && b == config.outdoor_center+1 {
                        e.step = 5;
                    }
                }
            }
            // `…_6` / `…_7`: BG0 cleared, the window restored, the sprite
            // freed — the beat is over.
            _ => {
                // `StartTeleportFieldEffect` / `StartDigFieldEffect`: the warp
                // is the beat's own last act, not a separate step.
                if let Some(after) = e.after.take() {
                    match after {
                        ShowMonAfter::Teleport => self.start_teleport_task(),
                        ShowMonAfter::Dig => self.start_rope_task(),
                        ShowMonAfter::OpenDottedHole => self.open_dotted_hole(),
                        ShowMonAfter::CutGrass => self.cut_grass_around_player(),
                        ShowMonAfter::SweetScent => {
                            self.sfx.play(firered_data::sfx::SE_M_SWEET_SCENT);
                            self.sweet_scent=Some(crate::sweet_scent::Effect::new());
                            self.script_overlay=Some(ScriptOverlay::SweetScent);
                        }
                    }
                }
                self.show_mon = None;
                return false;
            }
        }
        self.show_mon = Some(e);
        true
    }

    /// Disposable Studio scene using the same draw/tick path as field moves.
    #[cfg(feature = "studio-preview")]
    pub fn studio_field_preview(indoor: bool, species: &str) -> Option<Self> {
        let mut game = Self::new(if indoor { "CeruleanCave_B1F" } else { "PalletTown" }).ok()?;
        game.story_flags.extend(["pika_intro_seen".into(), "starter_chosen".into()]);
        game.teleport(if indoor { 36 } else { 8 }, if indoor { 1 } else { 9 });
        game.party = vec![Mon::new(Pokedex::shared(), species, 25, &["TACKLE"])];
        game.start_show_mon(None);
        Some(game)
    }

    #[cfg(feature = "studio-preview")]
    pub fn studio_field_tick(&mut self) { self.tick_script_overlay(&InputState::new()); }

    #[cfg(feature = "studio-preview")]
    pub fn studio_field_running(&self) -> bool { self.show_mon.is_some() }

    pub(super) fn field_effect_identity(&self, who: Option<usize>) -> Option<(u8, u16)> {
        match who {
            None => Some((255, 0)),
            Some(i) => self.npcs.get(i).and_then(|n| {
                firered_data::rom_maps::map_numeric_of(&n.object_map)
                    .map(|map| (n.local_id_num as u8, map))
            }),
        }
    }

    pub(super) fn field_effect_owner(&self, identity: (u8, u16)) -> Option<Option<usize>> {
        if identity.0 == 255 {
            return Some(None); // LOCALID_PLAYER ignores map arguments in the original.
        }
        self.npcs.iter().position(|n| n.active && n.local_id_num as u8 == identity.0
            && firered_data::rom_maps::map_numeric_of(&n.object_map) == Some(identity.1))
            .map(Some)
    }

    pub(super) fn raise_emote(&mut self, who: Option<usize>, emote: firered_data::emotes::Emote) {
        if self.vs_seeker_task.is_some() {
            if let Some(identity) = self.field_effect_identity(who) {
                self.vs_seeker_emotes.push((identity, emote, 0));
            }
            return;
        }
        self.emote_object = self.field_effect_identity(who);
        self.npc_emote = Some((who, emote, 0));
    }

    pub(super) fn tick_emote(&mut self) {
        self.vs_seeker_emotes.retain_mut(|(_, _, t)| {
            *t += 1; *t < firered_data::emotes::Emote::LIFETIME
        });
        if let Some((who, emote, t)) = self.npc_emote.take() {
            let identity = self.emote_object.or_else(|| self.field_effect_identity(who));
            if t + 1 < firered_data::emotes::Emote::LIFETIME {
                if let Some(owner) = identity.and_then(|id| self.field_effect_owner(id)) {
                    self.emote_object = identity;
                    self.npc_emote = Some((owner, emote, t + 1));
                    return;
                }
            }
        }
        self.emote_object = None;
    }

    /// Field-effect arguments are local ID, map number, map group (u8 each).
    pub(super) fn start_icon_effect(&mut self, effect: &str) -> bool {
        let emote = match effect {
            "FLDEFF_SMILEY_FACE_ICON" => firered_data::emotes::Emote::Smile,
            "FLDEFF_X_ICON" => firered_data::emotes::Emote::X,
            "FLDEFF_EXCLAMATION_MARK_ICON" => firered_data::emotes::Emote::Exclamation,
            "FLDEFF_QUESTION_MARK_ICON" => firered_data::emotes::Emote::Question,
            _ => return false,
        };
        let arg = |i| self.field_effect_args.get(&i).copied().unwrap_or(0) as u8;
        let identity = (arg(0), (u16::from(arg(2)) << 8) | u16::from(arg(1)));
        self.emote_object = Some(identity);
        self.npc_emote = self.field_effect_owner(identity).map(|who| (who, emote, 0));
        true
    }

}

/// What the beat runs once it is over: the ROM's TELEPORT and DIG start the
/// effect first and warp from its own callback (`StartTeleportFieldEffect`,
/// src/fldeff_teleport.c:47-52 / `StartDigFieldEffect`, fldeff_dig.c:43-49).
#[derive(Debug, Clone)]
pub(super) enum ShowMonAfter {
    Teleport,
    Dig,
    OpenDottedHole,
    CutGrass,
    SweetScent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TeleportStage { Initialize, Departure, WaitForWarp, ArrivalWeather, Arrival }

pub(super) struct TeleportTask {
    pub(super) stage: TeleportStage,
    pub(super) phase: firered_data::teleport_phase::PhaseState,
    pub(super) initial_y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RopeStage { Initialize, Departure, WaitForWarp, ArrivalWeather, Arrival }

pub(super) struct RopeTask {
    pub(super) stage: RopeStage,
    pub(super) data: [i16;16],
    pub(super) motion: firered_data::rope_motion::RopeMotion,
}

/// The field move's "show mon" beat (`Task_ShowMon_Outdoors`,
/// src/field_effect.c:2601-2730, plus `Task_FieldEffectShowMon_*`,
/// src/fldeff_rocksmash.c:39-96): the player's own toss pose first, then a
/// streak wipe that opens from a dot in the middle of the screen, the party mon
/// sliding in from the right edge, crying and sliding back out, and the wipe
/// closing again. `waitstate` waits for the whole thing.
#[derive(Debug, Clone)]
pub(super) struct ShowMonEffect {
    /// The member whose front picture slides in (`gFieldEffectArguments[0]`).
    pub(super) mon: usize,
    /// Frames of the player's toss pose still to play
    /// (`MOVEMENT_ACTION_START_ANIM_IN_DIRECTION`, `sAnim_FieldMove`:
    /// 4+4+4+4+8 = 24).
    pub(super) toss: u32,
    /// Which of the ROM's seven `ShowMonEffect_Outdoors_*` steps is running.
    pub(super) step: u8,
    /// The window rectangle (left, top, right, bottom) in screen pixels — the
    /// ROM's WIN0, which opens from a 2x2 dot at (0xF0,0x50) to the
    /// (0,0x28)-(0xF1,0x78) band and closes back to a slit at 0x50.
    pub(super) window: (i32, i32, i32, i32),
    /// BG0's x scroll (`VBlankCB_ShowMonEffect_Outdoors` writes it from
    /// `task->data[5]`, which the opening step takes 16px a frame).
    pub(super) scroll: i32,
    /// The mon sprite's screen x (`sprite->x`: 0x140 → 0x78 → past -0x40).
    pub(super) mon_x: i32,
    /// `SpriteCB_FieldMoveMon*`'s own state: 0 sliding in, 1 holding after the
    /// cry, 2 sliding off, 3 gone.
    pub(super) mon_step: u8,
    /// The 30 frames the mon holds once it lands (`sprite->data[1] = 30`).
    pub(super) hold: u32,
    /// The window is fully open (the streaks are showing).
    pub(super) open: bool,
    /// The map is indoors (`IsMapTypeOutdoors` false): the ROM's own
    /// `Task_ShowMon_Indoors` (src/field_effect.c:2750-2850) — the window is the
    /// fixed (0,0x28)-(0xF0,0x78) band and the streaks slide *in* as a banner
    /// instead of the window opening from a dot.
    pub(super) indoor: bool,
    /// How far the banner has slid on (pixels; `task->data[4]` counts 0..32 in
    /// twos, so sixteen frames).
    pub(super) banner: i32,
    /// What the last step runs (the TELEPORT / DIG warp).
    pub(super) after: Option<ShowMonAfter>,
}

/// `METATILE_SeaCottage_Teleporter_*` (include/constants/metatile_labels.h:
/// 176-185). The values are the ROM's own — the port's map data carries the
/// same metatile ids (the Sea Cottage's two machines sit at 0x28A/0x296 today,
/// which is exactly the settled pair the animation ends on).
pub(super) const METATILE_TELEPORTER_CABLE_TOP: u16 = 0x285;

pub(super) const METATILE_TELEPORTER_CABLE_BOTTOM: u16 = 0x2B4;

pub(super) const METATILE_TELEPORTER_CABLEBALL_TOP: u16 = 0x2B9;

pub(super) const METATILE_TELEPORTER_CABLEBALL_BOTTOM: u16 = 0x2BA;

pub(super) const METATILE_TELEPORTER_DOOR: u16 = 0x296;

pub(super) const METATILE_TELEPORTER_DOOR_FULL_GLOWING: u16 = 0x2B8;

pub(super) const METATILE_TELEPORTER_DOOR_HALF_GLOWING: u16 = 0x2B7;

pub(super) const METATILE_TELEPORTER_LIGHT_GREEN: u16 = 0x28A;

pub(super) const METATILE_TELEPORTER_LIGHT_RED: u16 = 0x2B6;

pub(super) const METATILE_TELEPORTER_LIGHT_YELLOW: u16 = 0x2B5;

/// The Sea Cottage's teleporter task (`Task_DrawTeleporterHousing` /
/// `Task_DrawTeleporterCable`, src/special_field_anim.c:243-345): a 16-frame
/// state machine over two tiles — the housing alternates its light and door
/// for 13 states and settles green, the cable walks its ball four tiles left
/// and ends. `special` starts it and the script runs on (the writes are the
/// task's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeleporterAnim {
    /// The tile the task draws at (`tX`, `tY` in the reference).
    pub x: i32,
    pub y: i32,
    /// Frames spent in this state (`tTimer`, 0..16).
    pub timer: u8,
    /// States drawn so far (`tState`).
    pub state: u8,
    /// `AnimateTeleporterCable` instead of the housing.
    pub cable: bool,
}

/// A door animation with **no warp** behind it: `opendoor` / `closedoor` /
/// `waitdooranim` (src/scrcmd.c:2119-2160) run the same `field_door.c` frame
/// table the door warps use, and the credits scene opens the League door
/// twice (the rival, then Oak) while the player stays outside.
pub(super) struct SceneDoor {
    pub(super) x: i32,
    pub(super) y: i32,
    /// Opening (closed → img2) or closing (img2 → closed).
    pub(super) opening: bool,
    /// Frames into the 16-frame stage: four 4-frame quarters.
    pub(super) frame: u32,
    /// Keep the final frame once the animation ends (the script's own
    /// `opendoor`/`closedoor`, M578: the ROM leaves the door's metatile set);
    /// the credits scene's doors are one-shot and let it clear.
    pub(super) hold: bool,
}

/// The image the scene's door shows this instant: `field_door.c`'s
/// `sDoorAnimFrames_Open` walks closed → img0 → img1 → img2 over the four
/// quarters, `…_CloseSmall` walks img2 → img1 → img0 → closed.
pub(super) fn scene_door_frame(d: &SceneDoor) -> Option<(i32, i32, usize)> {
    let quarter = d.frame as usize / 4;
    match (d.opening, quarter) {
        // Open: closed, then img0, img1, img2.
        (true, 1..=3) => Some((d.x, d.y, quarter - 1)),
        (true, 4..) if d.hold => Some((d.x, d.y, 2)),
        // Close: img2, img1, img0, then closed.
        (false, 0..=2) => Some((d.x, d.y, 2 - quarter)),
        _ => None,
    }
}

/// `waitdooranim`'s own clock: `Task_AnimateDoor` runs 16 frames
/// (src/field_door.c `sDoorAnimFrames_*` per 4-frame quarter).
pub(super) const SCENE_DOOR_FRAMES: u32 = 16;
