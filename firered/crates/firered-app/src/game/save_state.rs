use super::*;

#[cfg(test)]
mod ereader_save_tests {
    use super::*;

    #[test]
    fn closed_trainer_house_door_does_not_activate_its_warp_on_held_up() {
        let mut g = FireRedGame::new("SevenIsland_House_Room1").unwrap();
        g.teleport(4, 2);
        assert!(g.map.is_blocked(4, 1));
        assert_eq!(g.map.behavior_at(4, 1), 0);
        assert!(g.events.warp_at(4, 1).is_some());
        let mut input = InputState::default();
        input.press(GbButton::Up);
        for _ in 0..240 {
            g.update(&input);
            input.begin_frame();
            assert_eq!(g.map.name(), "SevenIsland_House_Room1");
            assert_eq!(g.actor.tile(), (4, 2));
            assert!(g.warp_anim.is_none());
        }
    }

    #[test]
    fn original_house_transition_opens_only_for_a_valid_visiting_trainer() {
        use firered_data::ereader_trainer::EReaderTrainer;
        let map = "SevenIsland_House_Room1";
        let open = firered_data::map_layouts::id_of("LAYOUT_SEVEN_ISLAND_HOUSE_ROOM1_DOOR_OPEN").unwrap();
        for kind in 0..3 {
            let mut g = FireRedGame::new(map).unwrap();
            let closed = g.map.layout_id();
            assert_ne!(closed, open);
            let mut bytes = [0u8; 188];
            if kind != 0 {
                bytes[..4].copy_from_slice(&1u32.to_le_bytes());
                bytes[184..].copy_from_slice(&(if kind == 1 { 1u32 } else { 2u32 }).to_le_bytes());
            }
            g.ereader_trainer = Some(EReaderTrainer::from_bytes(bytes));
            assert!(g.run_map_script_now(map, "on_transition"), "original map callback admitted");
            assert_eq!(g.vars.get("VAR_RESULT"), u16::from(kind != 1));
            assert_eq!(g.vars.get("VAR_TEMP_1"), u16::from(kind == 1));
            assert_eq!(g.map.layout_id(), if kind == 1 { open } else { closed });
            if kind == 2 {
                assert_eq!(g.ereader_trainer, Some(EReaderTrainer::default()));
            }
            assert!(g.script_run.is_none());
            assert!(!g.script_lock && !g.script_lock_all);
        }
        assert!(firered_data::object_scripts::is_runnable("SevenIsland_House_Room1_EventScript_OldWoman"));
    }

    #[test]
    fn visiting_trainer_bytes_survive_continue_and_explicit_validation() {
        use firered_data::ereader_trainer::EReaderTrainer;
        let mut g = FireRedGame::new("PalletTown").unwrap();
        assert_eq!(g.value_special("ValidateEReaderTrainer"), Some(1));
        let mut bytes = [0u8; 188];
        bytes[..4].copy_from_slice(&1u32.to_le_bytes());
        bytes[184..].copy_from_slice(&1u32.to_le_bytes());
        g.ereader_trainer = Some(EReaderTrainer::from_bytes(bytes));
        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued = FireRedGame::new("PalletTown").unwrap();
        continued.load_save(&save);
        assert_eq!(continued.ereader_trainer.as_ref().unwrap().as_bytes(), &bytes);
        assert_eq!(continued.value_special("ValidateEReaderTrainer"), Some(0));
        bytes[42] ^= 1;
        g.ereader_trainer = Some(EReaderTrainer::from_bytes(bytes));
        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        continued.load_save(&save);
        assert_eq!(continued.ereader_trainer.as_ref().unwrap().as_bytes(), &bytes);
        assert_eq!(continued.value_special("ValidateEReaderTrainer"), Some(1));
        assert_eq!(continued.to_save().ereader_trainer, Some(EReaderTrainer::default()));
    }

    #[test]
    fn legacy_continue_keeps_absent_visiting_trainer_absent() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut save = g.to_save();
        save.ereader_trainer = None;
        let json = save.to_json();
        assert!(!json.contains("\"ereader_trainer\""));
        g.load_save(&SaveState::from_json(&json).unwrap());
        assert_eq!(g.value_special("ValidateEReaderTrainer"), Some(1));
        assert_eq!(g.to_save().ereader_trainer, None);
    }

    #[test]
    fn enigma_berry_save_roundtrip_special_and_evolution_learned_auto_advance() {
        use firered_data::enigma_berry::EnigmaBerry;
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let legacy_json = g.to_save().to_json();
        assert!(!legacy_json.contains("\"enigma_berry\""));

        let berry = EnigmaBerry::new_custom("NUTPEA", 29, 0);
        g.enigma_berry = Some(berry.clone());
        g.party = vec![firered_data::Mon::new(&g.pokedex, "METAPOD", 7, &["TACKLE", "HARDEN"])];
        g.party[0].held_item = Some("ENIGMA_BERRY".into());

        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued = FireRedGame::new("PalletTown").unwrap();
        continued.load_save(&save);
        assert_eq!(continued.enigma_berry, Some(berry));
        assert_eq!(continued.party[0].held_behavior(), Some("CHOICE_BAND"));
        assert_eq!(continued.value_special("DoesPartyHaveEnigmaBerry"), Some(1));
        assert_eq!(continued.script_strings[0], "NUTPEA");

        // Verify EvolutionLearnStage::And and Learned auto-advance without extra A/B presses.
        continued.pending_learns = vec![(0, "HARDEN".into())];
        let mut ev = EvolutionScene::new(0, "CATERPIE".into(), "METAPOD".into(), false, None, None);
        ev.phase = EVO_LEARN_MOVES;
        ev.t = 2;
        ev.learn_forgot = "STRING_SHOT".into();
        continued.begin_evolution_learn_page(&mut ev, EvolutionLearnStage::And);
        continued.evolution_scene = Some(Box::new(ev));

        let idle = InputState::new();
        let mut saw_learned = false;
        let mut saw_next = false;
        for _ in 0..400 {
            if let Some(scene) = continued.evolution_scene.as_ref() {
                saw_learned |= scene.learn_stage == EvolutionLearnStage::Learned;
                saw_next |= scene.learn_stage == EvolutionLearnStage::Next;
                if continued.pending_learns.is_empty() {
                    break;
                }
            } else {
                break;
            }
            continued.update(&idle);
        }
        assert!(saw_learned && saw_next, "And -> Learned -> Next advanced without button presses");
        assert!(continued.pending_learns.is_empty(), "64-frame wait drained the learned move");
    }
}

impl FireRedGame {
    const LEGACY_STATIC_MON_FLAGS: [(&'static str,&'static str,&'static str);7] = [
            ("woke_up_route12_snorlax","FLAG_WOKE_UP_ROUTE_12_SNORLAX","FLAG_HIDE_ROUTE_12_SNORLAX"),
            ("mewtwo_fought","FLAG_FOUGHT_MEWTWO","FLAG_HIDE_MEWTWO"),
            ("zapdos_fought","FLAG_FOUGHT_ZAPDOS","FLAG_HIDE_ZAPDOS"),
            ("articuno_fought","FLAG_FOUGHT_ARTICUNO","FLAG_HIDE_ARTICUNO"),
            ("moltres_fought","FLAG_FOUGHT_MOLTRES","FLAG_HIDE_MOLTRES"),
            ("electrode1_fought","FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1","FLAG_HIDE_POWER_PLANT_ELECTRODE_1"),
            ("electrode2_fought","FLAG_FOUGHT_POWER_PLANT_ELECTRODE_2","FLAG_HIDE_POWER_PLANT_ELECTRODE_2"),
        ];

    /// Snapshot the playable state for persistence.
    pub(super) fn snapshot_map_view(&self) -> firered_data::map_view::SavedMapView {
        self.snapshot_map_view_at(self.actor.tile())
    }

    pub(super) fn snapshot_map_view_at(&self, player: (i32, i32)) -> firered_data::map_view::SavedMapView {
        let mut view = firered_data::map_view::SavedMapView::default();
        view.capture(player, |x, y| {
            if let Some(raw) = self.map.backup_block_at(x, y) { return raw; }
            let (map, mx, my) = self.tile_source(x, y);
            map.backup_block_at(mx, my).unwrap_or(firered_data::map_view::UNDEFINED)
        });
        view
    }

    /// QL_StartRecordingAction's scene header, save vars and template backup.
    /// Native live object records and trainer-rematch bytes must come
    /// from the field owner; do not invent them from interpolated sprites or
    /// the port's trainer-name readiness list. This does not admit an event.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn capture_quest_log_scene_state(&mut self, start_type:u8,
        objects:&[firered_data::quest_log_objects::ObjectState;16]) -> Option<firered_data::quest_log::NativeScene> {
        use firered_data::quest_log::{NativeScene,SceneSnapshot,prepare_scene_vars};
        use firered_data::save::{TOTAL_PC_BOXES,PC_BOX_CAPACITY};
        if !matches!(start_type,1|2) || self.party.len()>6
            || self.pc_boxes.len()>TOTAL_PC_BOXES
            || self.pc_boxes.iter().any(|b|b.mons.len()>PC_BOX_CAPACITY) {return None;}
        let map=firered_data::rom_maps::map_numeric_of(self.map.name())?;
        let (x,y)=self.saved_player_position();
        let (x,y)=(i16::try_from(x).ok()?,i16::try_from(y).ok()?);
        // Vec entries are occupied Pokémon slots. Eggs and fainted mons are
        // included, as MON_DATA_SANITY_HAS_SPECIES requires; dex is unrelated.
        let party=self.party.len() as u16;
        let boxes=self.pc_boxes.iter().map(|b|b.mons.len() as u16).sum();
        prepare_scene_vars(&mut self.vars,party,boxes,self.trainer_rematches.bytes(),self.map.layout_id());
        let mut snapshot=SceneSnapshot {start_type,map_group:(map>>8) as u8,map_num:map as u8,
            warp_id:self.location_warp_id,x,y,objects:[[0;20];16],flags:[0;288],vars:[0;256],
            templates:self.object_templates.quest_log_templates()};
        snapshot.capture_objects(objects);
        snapshot.capture_state(&self.flags,&self.vars);
        Some(NativeScene::capture(&snapshot))
    }

    /// QL_RecordObjects reads physical slots, not templates or fractional
    /// sprite positions. Unknown identities deliberately block scene capture.
    pub(super) fn quest_log_object_component(&self, slot: usize) -> Option<firered_data::quest_log_objects::ObjectState> {
        use firered_data::quest_log_objects::{ObjectState, ObjectFlag as F};
        let owner = self.object_slots[slot];
        let active = self.object_slot_active(owner);
        let mut state = if active {
            let owner = owner?;
            let (map, graphics, movement, trainer, local, range, sequence, facing, locked, inanimate, elevation) = match owner {
                ObjectSlotOwner::Player => (self.map.name(), self.player_graphics_id(), 11, 0, 255, 0, 0,
                    self.actor.facing(), self.player_facing_locked, self.player_inanimate, self.player_elevation.as_ref()),
                ObjectSlotOwner::Npc(i) => {
                    let n = &self.npcs[i];
                    let trainer = match n.trainer_type.as_str() {
                        "TRAINER_TYPE_NONE" => 0, "TRAINER_TYPE_NORMAL" => 1,
                        "TRAINER_TYPE_SEE_ALL_DIRECTIONS" => 2, "TRAINER_TYPE_BURIED" => 3,
                        _ => return None,
                    };
                    let sequence = match n.movement {
                        NpcMovement::BackAndForth(initial) => usize::from(n.back_forth_leg.unwrap_or(initial) != initial),
                        _ => n.route_idx,
                    };
                    (n.object_map.as_str(), n.graphics_id?, firered_data::object_templates::movement_type_number(&n.movement_type)?,
                        trainer, u8::try_from(n.local_id_num).ok()?, u8::try_from(n.sight).ok()?, u8::try_from(sequence).ok()?,
                        n.facing, n.facing_locked, n.inanimate, n.elevation.as_ref())
                }
                ObjectSlotOwner::Camera(i) => {
                    let c = &self.camera_events[i];
                    // SpawnCameraObject: YOUNGSTER, movement 8, LOCALID_CAMERA.
                    (c.map.as_str(), 18, 8, 0, 127, 0, 0, c.facing, c.facing_locked, c.inanimate, c.elevation.as_ref())
                }
            };
            let map = firered_data::rom_maps::map_numeric_of(map)?;
            let elevation = elevation?;
            let mut state = ObjectState {graphics_id: graphics, movement_type: movement, trainer_type: trainer,
                local_id: local, map_group: (map >> 8) as u8, map_num: map as u8,
                trainer_range_berry_tree_id: range, direction_sequence_index: sequence,
                facing_direction: Self::saved_direction(facing) + 1,
                current_elevation: elevation.current, previous_elevation: elevation.previous, ..Default::default()};
            state.set_flag(F::Frozen, self.object_frozen(owner));
            state.set_flag(F::FacingDirectionLocked, locked);
            state.set_flag(F::Inanimate, inanimate);
            state.set_flag(F::TrackedByCamera, owner == ObjectSlotOwner::Player);
            state.set_flag(F::IsPlayer, owner == ObjectSlotOwner::Player);
            state.fixed_priority = self.fixed_sprite_priorities[slot].is_some();
            state
        } else {
            self.quest_log_object_components[slot]?
        };
        let ground = self.object_ground[slot];
        for (flag, value) in [
            (F::Active, active), (F::TriggerGroundEffectsOnStop, ground.on_stop),
            (F::DisableCoveringGroundEffects, ground.disable_cover), (F::LandingJump, ground.landing_jump),
            (F::DisableAnim, self.object_animation_control[slot].disable),
            (F::EnableAnim, self.object_animation_control[slot].enable),
            (F::Invisible, self.object_invisible[slot]), (F::OffScreen, self.object_offscreen[slot]),
            (F::SpriteAnimPausedBackup, self.object_animation_pause_backups[slot].anim),
            (F::SpriteAffineAnimPausedBackup, self.object_animation_pause_backups[slot].affine),
            (F::DisableJumpLandingGroundEffect, self.object_jump_landing_disabled[slot]),
        ] { state.set_flag(flag, value); }
        (state.x, state.y) = self.object_coordinates[slot].current;
        state.previous_metatile_behavior = ground.previous_behavior;
        state.anim_id = self.object_copyable_movements[slot];
        Some(state)
    }

    pub(super) fn snapshot_quest_log_objects(&self) -> Option<[firered_data::quest_log_objects::ObjectState;16]> {
        let mut objects = [Default::default();16];
        for (slot, object) in objects.iter_mut().enumerate() { *object = self.quest_log_object_component(slot)?; }
        Some(objects)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn capture_live_quest_log_scene_state(&mut self, start_type: u8) -> Option<firered_data::quest_log::NativeScene> {
        let objects = self.snapshot_quest_log_objects()?;
        self.capture_quest_log_scene_state(start_type, &objects)
    }

    pub(crate) fn debug_quest_log_objects(&self) -> serde_json::Value {
        serde_json::json!({"complete": self.snapshot_quest_log_objects().is_some(),
            "recording_state":self.quest_log_recording.as_ref().map_or(0,|r|r.state()),
            "next_scene":self.quest_log.next_scene(),
            "scenes":self.quest_log.scenes().iter().map(|s|serde_json::json!({
                "start_type":s.start_type(),"map":s.map(),"position":s.position(),"script":s.script()
            })).collect::<Vec<_>>(),
            "components": std::array::from_fn::<_,16,_>(|slot| self.quest_log_object_component(slot))})
    }

    pub(super) fn snapshot_field_objects(&self) -> Vec<firered_data::field_objects::FieldObjectSnapshot> {
        use firered_data::field_objects::FieldObjectSnapshot;
        self.npcs.iter().enumerate().filter(|(_, n)| n.active).map(|(i, n)| FieldObjectSnapshot {
            object_slot: self.object_slot_for(ObjectSlotOwner::Npc(i)).map(|slot| slot as u8),
            map: n.object_map.clone(), local_id: n.local_id_num,
            sprite_name: n.sprite_name.clone(), graphics_id: n.graphics_id,
            elevation: n.elevation.clone(),
            movement_type: n.movement_type.clone(),
            initial: n.home,
            // Native InitNpcForMovement sets currentCoords to the destination
            // before its sprite traverses the tile. Continue redraws there and
            // clears held movement, rather than saving a fractional sprite.
            current: self.object_slot_for(ObjectSlotOwner::Npc(i))
                .and_then(|slot| self.object_movement_coords[slot]).map(|(current, _)| current)
                .or_else(|| self.movements.iter().chain(self.native_held_executors()).filter(|t| t.target == Some(i) && !t.camera
                    && t.started && self.movement_target_active(t))
                    .find_map(|t| t.lerp.map(|(_, _, x, y, _, _)| (x as i32 / MT, y as i32 / MT))))
                .or(n.walking_to).unwrap_or_else(|| n.tile()), range: n.range,
            facing: Self::saved_direction(n.facing),
            facing_locked: n.facing_locked,
            inanimate: Some(n.inanimate),
            original_direction: Self::saved_direction(n.home_facing),
            invisible: n.hidden, sprite_invisible: Some(n.sprite_invisible), trainer_type: n.trainer_type.clone(),
            trainer_range: n.sight,
            direction_sequence_index: match n.movement {
                NpcMovement::BackAndForth(initial) => usize::from(n.back_forth_leg.unwrap_or(initial) != initial),
                _ => n.route_idx,
            },
        }).collect()
    }

    pub(super) fn cut_quest_log_recording(&mut self) {
        if let Some(mut recording) = self.quest_log_recording.take() { recording.cut(&mut self.quest_log); }
    }

    pub(super) fn switch_field_party_mons(&mut self, from: usize, to: usize) {
        if from == to || from >= self.party.len() || to >= self.party.len() {
            return;
        }
        // SetSwitchedPartyOrderQuestLogEvent reads MON_DATA_SPECIES_OR_EGG
        // at the destination first, then the grabbed source, before swapping.
        let species = |mon: &firered_data::Mon| self.pokedex.native_species_id(
            if mon.is_egg { "EGG" } else { &mon.species });
        if let (Some(destination), Some(source)) = (species(&self.party[to]), species(&self.party[from])) {
            let mut payload = [0; 4];
            payload[..2].copy_from_slice(&destination.to_le_bytes());
            payload[2..].copy_from_slice(&source.to_le_bytes());
            self.record_quest_log_event(3, &payload);
        }
        self.party.swap(from, to);
    }

    pub(crate) fn native_species_id(&self, species: &str) -> u16 {
        self.pokedex.native_species_id(species).unwrap_or(0)
    }

    pub(crate) fn record_quest_log_event(&mut self, id: u16, payload: &[u8]) {
        use crate::quest_log::{EventAdmission, EventContext, EventRequest, RecordingScene, RecordingState};
        let is_escape_rope = id == firered_data::quest_log::USED_ITEM_EVENT
            && payload.len() >= 2
            && u16::from_le_bytes([payload[0], payload[1]]) == 85;
        let disables_until_depart = is_escape_rope
            || (id == 36 && matches!(payload.get(2), Some(&7 | &8)));
        let req = EventRequest {
            id,
            departure_location: if id == firered_data::quest_log::DEPARTED_EVENT {
                let Some(&location) = payload.get(1) else { return; };
                location
            } else {
                0
            },
            ..Default::default()
        };
        let stopped = self.quest_log_recording.as_mut().is_none_or(|r|
            r.actions_mut().is_none_or(|a| a.state() == RecordingState::Stopped));
        let wild_present = self.quest_log_recording.as_ref().is_some_and(|r| r.has_wild_record());
        let game_clear = self.has_flag("FLAG_SYS_GAME_CLEAR");
        let can_link_with_rs = self.has_flag("FLAG_SYS_CAN_LINK_WITH_RS");
        let admission = self.quest_log_event_policy.admit(EventContext {
            map:self.map.name(),playback:self.quest_log_state() >= 2,actions_stopped:stopped,game_clear,can_link_with_rs,
            link_active:false,union_room:self.map.name()=="UnionRoom",wild_record_present:wild_present,
        }, req);
        match admission {
            EventAdmission::Start {start_type} => {
                let Some(scene) = self.capture_live_quest_log_scene_state(start_type) else {
                    self.note_script_gap("quest_log_scene_unknown_objects");return;
                };
                self.quest_log_recording = RecordingScene::begin_admitted(&mut self.quest_log, scene,
                    Self::saved_direction(self.actor.facing()), admission);
            }
            EventAdmission::Record => {},
            _ => {
                if disables_until_depart {
                    self.quest_log_event_policy.disable_until_depart();
                }
                return;
            }
        }
        let mut overflow = false;
        if let Some(recording) = self.quest_log_recording.as_mut() {
            if !recording.record_event(&mut self.quest_log,id,payload) {
                recording.finish(&mut self.quest_log);
                overflow = true;
            }
        }
        if overflow {
            self.quest_log_recording = None;
            let retry = self.quest_log_event_policy.admit(EventContext {
                map: self.map.name(), playback: self.quest_log_state() >= 2, actions_stopped: true,
                game_clear, can_link_with_rs, link_active: false, union_room: self.map.name() == "UnionRoom",
                wild_record_present: false,
            }, req);
            if let EventAdmission::Start { start_type } = retry {
                if let Some(scene) = self.capture_live_quest_log_scene_state(start_type) {
                    self.quest_log_recording = RecordingScene::begin_admitted(&mut self.quest_log, scene,
                        Self::saved_direction(self.actor.facing()), retry);
                    if let Some(recording) = self.quest_log_recording.as_mut() {
                        recording.record_event(&mut self.quest_log, id, payload);
                    }
                }
            }
        }
        if disables_until_depart {
            self.quest_log_event_policy.disable_until_depart();
        }
    }

    pub(crate) fn record_obtained_story_item_quest_log(&mut self, item: &str) {
        let is_story = match item {
            "TOWN_MAP" => self.map.name() == "PalletTown_RivalsHouse",
            "OAKS_PARCEL" | "POKE_FLUTE" | "SECRET_KEY" | "BIKE_VOUCHER" | "GOLD_TEETH"
            | "OLD_AMBER" | "CARD_KEY" | "LIFT_KEY" | "HELIX_FOSSIL" | "DOME_FOSSIL"
            | "SILPH_SCOPE" | "BICYCLE" | "VS_SEEKER" | "TEACHY_TV" | "RAINBOW_PASS"
            | "TEA" | "POWDER_JAR" | "RUBY" | "SAPPHIRE" => true,
            _ => false,
        };
        if !is_story { return; }
        let id = item_id_of(&self.items, item);
        if id == 0 { return; }
        let Some(sec) = firered_data::quest_log::native_map_section(self.map.name()) else { return; };
        let [lo, hi] = id.to_le_bytes();
        self.record_quest_log_event(40, &[lo, hi, sec as u8, 0]);
    }

    pub(crate) fn record_quest_log_field_move(&mut self, mon: usize, move_name: &str, section_map: Option<&str>) {
        let Some(selected) = self.party.get(mon) else { return; };
        let Some(species) = self.pokedex.native_species_id(selected.species_or_egg()) else { return; };
        let Some(idx) = firered_data::party_menu::field_move_index(move_name) else { return; };
        let sec = section_map
            .and_then(firered_data::quest_log::native_map_section)
            .map_or(255u8, |s| s as u8);
        let [lo, hi] = species.to_le_bytes();
        self.record_quest_log_event(36, &[lo, hi, idx as u8, sec]);
    }

    pub(crate) fn record_quest_log_wild_battle(&mut self, defeated: Option<&str>, caught: Option<&str>) {
        use crate::quest_log::{EventAdmission, EventContext, EventRequest, RecordingScene, RecordingState};
        let def_sp = defeated.and_then(|s| self.pokedex.native_species_id(s)).unwrap_or(0);
        let caught_sp = caught.and_then(|s| self.pokedex.native_species_id(s)).unwrap_or(0);
        if def_sp == 0 && caught_sp == 0 { return; }
        let Some(sec) = firered_data::quest_log::native_map_section(self.map.name()) else { return; };
        let stopped = self.quest_log_recording.as_mut().is_none_or(|r|
            r.actions_mut().is_none_or(|a| a.state() == RecordingState::Stopped));
        let wild_present = self.quest_log_recording.as_ref().is_some_and(|r| r.has_wild_record());
        let admission = self.quest_log_event_policy.admit(EventContext {
            map: self.map.name(),
            playback: self.quest_log_state() >= 2,
            actions_stopped: stopped,
            game_clear: self.has_flag("FLAG_SYS_GAME_CLEAR"),
            can_link_with_rs: self.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"),
            link_active: false,
            union_room: self.map.name() == "UnionRoom",
            wild_record_present: wild_present,
        }, EventRequest { id: 31, wild_species: [def_sp, caught_sp], ..Default::default() });
        match admission {
            EventAdmission::Start { start_type } => {
                let Some(scene) = self.capture_live_quest_log_scene_state(start_type) else {
                    self.note_script_gap("quest_log_scene_unknown_objects"); return;
                };
                self.quest_log_recording = RecordingScene::begin_admitted(&mut self.quest_log, scene,
                    Self::saved_direction(self.actor.facing()), admission);
            }
            EventAdmission::Record => {}
            _ => return,
        }
        if let Some(recording) = self.quest_log_recording.as_mut() {
            if !recording.record_wild_battle(&mut self.quest_log, def_sp, caught_sp, sec as u8) {
                recording.finish(&mut self.quest_log);
            }
        }
    }

    pub(crate) fn record_quest_log_trainer_victory(&mut self, trainer_id: &str, enemy_species: &str, player_species: &str) {
        use crate::quest_log::{EventContext, RecordingState, TrainerEventKind};
        let Some(native_tid) = firered_data::TrainerDb::load().native_id_of(trainer_id) else { return; };
        let Some(class_id) = firered_data::quest_log::text::trainer_class_of(native_tid) else { return; };
        let Some(sp_opp) = self.pokedex.native_species_id(enemy_species) else { return; };
        let Some(sp_plr) = self.pokedex.native_species_id(player_species) else { return; };
        let sec = firered_data::quest_log::native_map_section(self.map.name()).unwrap_or(88) as u8;
        let (cur_hp, max_hp) = self.party.iter().filter(|m| !m.summary_is_egg())
            .fold((0u32, 0u32), |(c, m), mon| (c + u32::from(mon.hp), m + u32::from(mon.max_hp)));
        let hp_fraction = if max_hp == 0 || cur_hp * 3 >= max_hp * 2 { 0 }
            else if cur_hp * 3 >= max_hp { 1 }
            else { 2 };
        let kind = match class_id {
            84 => TrainerEventKind::GymLeader,
            87 => TrainerEventKind::EliteFour,
            90 => TrainerEventKind::Champion,
            _ => TrainerEventKind::Trainer,
        };
        let stopped = self.quest_log_recording.as_mut().is_none_or(|r|
            r.actions_mut().is_none_or(|a| a.state() == RecordingState::Stopped));
        let context = EventContext {
            map: self.map.name(),
            playback: self.quest_log_state() >= 2,
            actions_stopped: stopped,
            game_clear: self.has_flag("FLAG_SYS_GAME_CLEAR"),
            can_link_with_rs: self.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"),
            link_active: false,
            union_room: self.map.name() == "UnionRoom",
            wild_record_present: self.quest_log_recording.as_ref().is_some_and(|r| r.has_wild_record()),
        };
        let battle = firered_data::quest_log::TrainerBattle {
            trainer_id: native_tid,
            species_opponent: sp_opp,
            species_player: sp_plr,
            hp_fraction,
            map_section: sec,
        };
        let mut deferred = std::mem::take(&mut self.quest_log_event_policy.deferred_trainer);
        deferred.defer(&mut self.quest_log_event_policy, context, kind, class_id as u8, battle);
        let fresh = self.capture_live_quest_log_scene_state(1)
            .map(|s| (s, Self::saved_direction(self.actor.facing())));
        let mut bank = std::mem::take(&mut self.quest_log);
        let mut active = self.quest_log_recording.take();
        let mut policy = std::mem::take(&mut self.quest_log_event_policy);
        deferred.end_battle(&mut bank, &mut active, &mut policy, || fresh);
        policy.deferred_trainer = deferred;
        self.quest_log = bank;
        self.quest_log_recording = active;
        self.quest_log_event_policy = policy;
    }

    /// SetPokeStorageQuestLogEvent(3): event27 records the two box bytes,
    /// before MultiMove_SetPlacedMonData changes any physical owner.
    pub(crate) fn record_pc_group_move(&mut self, from: u8, to: u8) {
        self.record_quest_log_event(27, &[from, to]);
    }

    pub(super) fn record_quest_log_map_departure(&mut self) {
        use firered_data::quest_log::{indoor_departure_entrance,departed_location,DEPARTED_EVENT};
        // LoadMapInStepsLocal phase 4: check the newly loaded indoor map,
        // then try the pending departure after its player/objects exist.
        if let Some(entrance)=indoor_departure_entrance(self.map.name(),self.vars.get("VAR_QL_ENTRANCE")) {
            self.vars.set("VAR_QL_ENTRANCE",entrance);
            self.set_flag("FLAG_SYS_QL_DEPARTED");
        }
        if !self.has_flag("FLAG_SYS_QL_DEPARTED") {return;}
        let (x,y)=self.object_coordinates[0].current;
        let Some(departure)=departed_location(self.map.name(),(i32::from(x),i32::from(y)),
            self.vars.get("VAR_QL_ENTRANCE")) else {return;};
        self.record_quest_log_event(DEPARTED_EVENT,&departure.payload());
        // Original clears the pending flag even when admission rejects it.
        self.clear_flag("FLAG_SYS_QL_DEPARTED");
        if departure.location==35 {
            self.vars.set("VAR_QL_ENTRANCE",32);
            self.set_flag("FLAG_SYS_QL_DEPARTED");
        }
    }

    pub(super) fn saved_direction(direction: Direction) -> u8 {
        match direction { Direction::Down => 0, Direction::Up => 1,
            Direction::Left => 2, Direction::Right => 3 }
    }

    pub(super) fn field_direction(value: u8) -> Direction {
        match value { 1 => Direction::Up, 2 => Direction::Left,
            3 => Direction::Right, _ => Direction::Down }
    }

    pub(super) fn restore_field_objects(&mut self, saved: &[firered_data::field_objects::FieldObjectSnapshot]) {
        // Retain current-map placeholders for later addobject, without
        // treating header flags/coordinates as saved live instance state.
        let mut state = self.spawn_state(self.actor.tile(), false);
        state.picked = &[];
        state.boulders = &[];
        let (sprites, mut npcs, _) = Self::spawn_npcs(self.map.name(), &self.events, &state, self.studio.npc_assets.as_deref());
        for n in &mut npcs { n.active = false; n.hidden = true; }
        self.sprites = sprites;
        self.npcs = npcs;
        let maps: Vec<String> = self.registry.names().into_iter().map(str::to_owned).collect();
        let mut restored = Vec::new();
        let mut saved_slots = Vec::new();
        for object in saved {
            if !maps.contains(&object.map) {
                self.note_script_gap(&format!("saved_object_map_{}", object.map));
                continue;
            }
            let slot = self.npcs.iter().position(|n| n.object_map == object.map
                && n.local_id_num == object.local_id);
            let mut n = if let Some(slot) = slot { self.npcs.remove(slot) } else {
                let map = self.registry.get(&object.map);
                let events = MapEvents::parse(map.events_json()).expect("embedded events parse");
                let mut state = self.spawn_state(self.actor.tile(), false);
                state.picked = &[];
                state.boulders = &[];
                let (_, candidates, _) = Self::spawn_npcs(&object.map, &events, &state, self.studio.npc_assets.as_deref());
                let Some(n) = candidates.into_iter().find(|n| n.local_id_num == object.local_id) else {
                    self.note_script_gap(&format!("saved_object_{}_{}", object.map, object.local_id));
                    continue;
                };
                n
            };
            n.active = true;
            n.hidden = object.invisible;
            n.sprite_invisible = object.sprite_invisible
                .unwrap_or(object.movement_type == "MOVEMENT_TYPE_INVISIBLE");
            n.graphics_id = object.graphics_id;
            n.elevation = object.elevation.clone().filter(|e| e.valid());
            n.sprite_name = object.graphics_id.map(|id| {
                let name = firered_data::object_graphics::ObjectGraphics::shared().sprite_name(id, &self.vars);
                if name == "meteorite" { "pushable_boulder".to_string() } else { name.to_string() }
            }).unwrap_or_else(|| object.sprite_name.clone());
            n.px = (object.current.0 * MT) as f32;
            n.py = (object.current.1 * MT) as f32;
            n.home = object.initial;
            n.range = object.range;
            n.facing = Self::field_direction(object.facing);
            n.facing_locked = object.facing_locked;
            // ReturnToField creates a sprite and overwrites this ObjectEvent bit
            // from graphicsInfo (event_object_movement.c:1590), not saved flags.
            if let Some(id) = n.graphics_id {
                n.inanimate = firered_data::object_graphics::ObjectGraphics::shared().inanimate(id, &self.vars);
            }
            n.reset_animation();
            n.home_facing = Self::field_direction(object.original_direction);
            n.movement_type = object.movement_type.clone();
            n.movement = NpcMovement::parse(&n.movement_type).0;
            n.route = NpcMovement::route_from(&n.movement_type);
            n.route_idx = object.direction_sequence_index;
            if let NpcMovement::BackAndForth(initial) = n.movement {
                n.back_forth_leg = Some(if object.direction_sequence_index == 0 { initial } else { opposite(initial) });
            }
            n.trainer_type = object.trainer_type.clone();
            n.sight = object.trainer_range;
            n.is_nurse = n.sprite_name == "nurse";
            n.is_cut_tree = n.sprite_name == "cut_tree";
            n.is_captain = n.sprite_name == "captain";
            n.is_clerk = n.sprite_name == "clerk" || n.mart_label.is_some();
            #[cfg(target_os = "none")]
            let push_legacy_sheet = n.graphics_id.is_none() || self.studio.npc_assets.is_some();
            #[cfg(not(target_os = "none"))]
            let push_legacy_sheet = true;
            if push_legacy_sheet && !self.sprites.iter().any(|s| s.0 == n.sprite_name) {
                self.sprites.push((n.sprite_name.clone(), self.studio.npc_assets.as_ref().map_or_else(
                    || SpriteSheet::npc(&n.sprite_name), |assets| assets.npc(&n.sprite_name))
                    .unwrap_or_else(SpriteSheet::blank)));
            }
            saved_slots.push(object.object_slot);
            restored.push(n);
        }
        let copyable_movements=self.object_copyable_movements;
        let pause_backups=self.object_animation_pause_backups;
        let landing_disabled=self.object_jump_landing_disabled;
        let offscreen=self.object_offscreen;
        let invisible=self.object_invisible;
        let ground=self.object_ground;
        let coordinates=self.object_coordinates;
        let animation_control=self.object_animation_control;
        // Native active slots keep their update/draw order through reload.
        // Header placeholders are handles only, so append them afterward.
        restored.append(&mut self.npcs);
        self.npcs = restored;
        self.object_pool_epoch = self.object_pool_epoch.wrapping_add(1);
        self.object_slots = [None; 16];
        self.reset_field_sprites();
        self.object_held = [None; 16];
        *self.native_held_actions = std::array::from_fn(|_|None);
        self.native_inactive_object_frozen = [false;16];
        #[cfg(test)] { self.script_movement_slots = [None; 16]; }
        self.set_object_slot(0, ObjectSlotOwner::Player);
        for (i, saved_slot) in saved_slots.into_iter().enumerate() {
            let slot = saved_slot.map(usize::from).filter(|&slot| slot > 0 && slot < 16
                && !self.object_slot_active(self.object_slots[slot]))
                .or_else(|| self.first_free_object_slot());
            if let Some(slot) = slot { self.set_object_slot(slot, ObjectSlotOwner::Npc(i)); }
            else { self.deactivate_object(i); }
        }
        self.object_copyable_movements=copyable_movements;
        self.object_animation_pause_backups=pause_backups;
        self.object_jump_landing_disabled=landing_disabled;
        self.object_offscreen=offscreen;
        self.object_invisible=invisible;
        self.object_ground=ground;
        self.object_coordinates=coordinates;
        self.object_animation_control=animation_control;
    }

    pub(super) fn movement_target_active(&self, task: &MovementTask) -> bool {
        let owner = task.owner();
        let Some(slot) = self.object_slot_for(owner) else { return false; };
        task.object_slot.is_none_or(|(bound, generation, epoch)| bound == slot
            && generation == self.object_slot_generation[slot] && epoch == self.object_pool_epoch)
    }

    pub(super) fn field_elevation_at(&self, x: i32, y: i32) -> u8 {
        // The native virtual grid includes connected-map padding. Use the
        // same cells as SaveMapView rather than the local border metatile.
        virtual_grid_elevation(&self.map, &self.events, &self.registry, x, y)
    }

    pub(super) fn update_player_ground_elevation(&mut self, current: (i32, i32), from: Option<(i32, i32)>) {
        if !self.player_elevation.as_ref().is_some_and(|state| state.valid()) {
            // InitPlayerAvatar's fresh ObjectEvent template starts at elevation0.
            // Legacy JSON omits this cache; it still needs the actual map's
            // ground initialization instead of remaining permanently unknown.
            self.player_elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(0, current));
        }
        let state = self.player_elevation.as_ref().unwrap();
        let previous = from.unwrap_or(state.previous_coords);
        let current_tile = self.field_elevation_at(current.0, current.1);
        let previous_tile = self.field_elevation_at(previous.0, previous.1);
        let state = self.player_elevation.as_mut().unwrap();
        state.previous_coords = previous;
        state.update(current_tile, previous_tile);
        self.refresh_object_priority_after_ground(ObjectSlotOwner::Player);
    }

    pub(super) fn initialize_missing_player_ground_elevation(&mut self) {
        // Existing native cache (including FixedPriority or a retained height
        // across elevation15) survives sprite recreation without recomputation.
        if self.player_elevation.as_ref().is_some_and(|state| state.valid()) { return; }
        let current = self.actor.tile(); // restore_object_coordinates already placed native currentCoords
        let previous = self.object_slot_for(ObjectSlotOwner::Player)
            .map(|slot| firered_data::object_coordinates::ObjectCoordinates::port(self.object_coordinates[slot].previous))
            .unwrap_or(current);
        self.update_player_ground_elevation(current, Some(previous));
    }

    pub(super) fn saved_player_position(&self) -> (i32, i32) {
        if let Some((current, _)) = self.object_slot_for(ObjectSlotOwner::Player)
            .and_then(|slot| self.object_movement_coords[slot]) { return current; }
        self.movements.iter().chain(self.native_held_executors()).filter(|t| t.started && !t.camera && t.target.is_none()
            && self.movement_target_active(t))
            .find_map(|t| t.lerp.map(|(_, _, x, y, _, _)| (x as i32 / MT, y as i32 / MT)))
            .unwrap_or_else(|| self.actor.tile())
    }

    pub(super) fn has_active_movements(&self) -> bool {
        self.movements.iter().chain(self.native_held_executors()).any(|task| {
            if let Some((slot, generation, epoch)) = task.object_slot {
                epoch == self.object_pool_epoch && self.object_slot_active(self.object_slots[slot])
                    && (task.scripted || generation == self.object_slot_generation[slot])
            } else {
                let owner = task.owner();
                self.object_slot_active(Some(owner))
            }
        })
    }

    pub(super) fn snapshot_auxiliary_objects(&self) -> firered_data::field_objects::AuxiliaryObjectSnapshot {
        use firered_data::field_objects::{AuxiliaryObjectSnapshot, CameraObjectSnapshot};
        let primary = self.camera_event.filter(|&i| self.camera_events[i].active)
            .or_else(|| self.camera_events.iter().position(|c| c.active));
        let snapshot = |i: usize| {
            let c = &self.camera_events[i];
            Some(CameraObjectSnapshot {
                object_slot: self.object_slot_for(ObjectSlotOwner::Camera(i))? as u8,
                map: c.map.clone(), initial: c.home, current: self.camera_event_tile(i),
                facing: Self::saved_direction(c.facing),
                facing_locked: c.facing_locked,
                inanimate: Some(c.inanimate),
                elevation: c.elevation.clone(),
            })
        };
        let camera = primary.and_then(snapshot);
        let mut additional_cameras: Vec<_> = self.camera_events.iter().enumerate()
            .filter(|(i, c)| c.active && Some(*i) != primary)
            .filter_map(|(i, _)| snapshot(i)).collect();
        additional_cameras.sort_by_key(|c| c.object_slot);
        AuxiliaryObjectSnapshot { player_invisible: self.player_script_hidden,
            player_graphics_id: Some(self.player_graphics_id()),
            player_facing_locked: self.player_facing_locked,
            player_inanimate: Some(self.player_inanimate),
            player_movement_direction: Some(Self::saved_direction(self.actor.movement_direction())),
            player_elevation: self.player_elevation.clone(), camera, additional_cameras }
    }

    pub(super) fn restore_auxiliary_objects(&mut self, saved: &firered_data::field_objects::AuxiliaryObjectSnapshot) {
        self.player_script_hidden = saved.player_invisible;
        if let Some(graphics) = saved.player_graphics_id { self.restore_saved_player_graphics(graphics); }
        self.player_inanimate = false; // All player graphics restore to their native false default.
        self.player_facing_locked = saved.player_facing_locked;
        self.actor.set_facing_locked(saved.player_facing_locked);
        if let Some(direction) = saved.player_movement_direction { self.actor.set_movement_direction(Self::field_direction(direction)); }
        self.player_elevation = saved.player_elevation.clone().filter(|e| e.valid());
        for camera in saved.camera.iter().chain(saved.additional_cameras.iter()) {
            if !self.registry.names().contains(&camera.map.as_str()) {
                self.note_script_gap(&format!("saved_camera_map_{}", camera.map));
                continue;
            }
            if self.camera_on_map(&camera.map).is_some() { continue; }
            let slot = usize::from(camera.object_slot);
            let slot = (slot > 0 && slot < 16 && !self.object_slot_active(self.object_slots[slot]))
                .then_some(slot).or_else(|| self.first_free_object_slot());
            let Some(slot) = slot else { self.note_script_gap("saved_camera_pool_full"); continue; };
            let i = self.camera_events.len();
            self.camera_events.push(CameraEventState {
                active: true, map: camera.map.clone(), home: camera.initial,
                current: camera.current,
                position: ((camera.current.0 * MT) as f32, (camera.current.1 * MT) as f32),
                facing: Self::field_direction(camera.facing),
                facing_locked: camera.facing_locked,
                inanimate: false, // Youngster graphics at ReturnToField sprite creation.
                elevation: camera.elevation.clone().filter(|e| e.valid()),
                ground_spawn_pending: true,
                sprite_y2: 0,
                animation: Default::default(), animation_advanced: false, animation_initialized: false,
                animation_pause_before_freeze: None, animation_error: None,
            });
            self.camera_events[i].reset_animation();
            self.set_object_slot(slot, ObjectSlotOwner::Camera(i));
            if self.camera_event.is_none() { self.camera_event = Some(i); }
        }
        self.sync_camera_event_view();
        // ReturnToFieldLocal follows the player; saved camera events survive,
        // but held actions and the old followed sprite are not resumed.
        self.camera_locked = false;
    }

    #[inline(never)]
    pub fn to_save(&self) -> SaveState {
        *self.to_save_boxed()
    }

    #[inline(never)]
    pub fn to_save_boxed(&self) -> Box<SaveState> {
        let mut s = firered_data::gba_sav::alloc_empty_save_state_shell();
        self.fill_save_state_core(&mut s);
        self.fill_save_state_objects(&mut s);
        self.fill_save_state_tail(&mut s);
        s
    }

    #[inline(never)]
    fn fill_save_state_core(&self, s: &mut SaveState) {
        let (x, y) = self.saved_player_position();
        s.map = self.map.name().to_string();
        s.location_warp_id = Some(self.location_warp_id);
        s.trainer_id = self.trainer_id;
        s.x = x;
        s.y = y;
        s.facing = match self.actor.facing() {
            Direction::Down => firered_data::FACING_DOWN,
            Direction::Up => firered_data::FACING_UP,
            Direction::Left => firered_data::FACING_LEFT,
            Direction::Right => firered_data::FACING_RIGHT,
        };
        s.party = self.party.clone();
        s.bag = self.bag.clone();
        s.registered_item = self.registered_item.clone();
        s.native_mail = self.native_mail.clone();
        s.fame_checker = Some((*self.fame_checker_bank).clone());
        s.mystery_gift = self.mystery_gift.clone();
        s.ereader_trainer = self.ereader_trainer.clone();
        s.ereader_trainer_tower = self.ereader_trainer_tower.as_deref().cloned();
        s.tower_unk9 = self.tower_unk9;
        s.enigma_berry = self.enigma_berry.clone();
        s.ram_script = self.ram_script.clone();
        s.defeated_trainers = self.defeated_trainers.clone();
        s.badge_flags_independent = true;
        s.two_island_customers_scripted = true;
        s.picked_items = self.picked_items.clone();
        s.cut_trees = Vec::new();
        s.smashed_rocks = Vec::new();
        s.money = self.money;
        s.berry_powder = self.berry_powder;
        s.berry_pressing_speeds = self.berry_speeds;
        s.berry_picking_best = self.berry_picking_best;
        s.pokemon_jump_best = self.pokemon_jump_best;
        s.game_corner_scores = self.game_corner_scores;
        s.safari_active = self.safari_active;
        s.safari_steps = self.safari_steps;
        s.coins = self.coins;
        s.daycare = self.daycare.clone();
        s.daycare_four_island = self.daycare_four_island.clone();
        s.daycare2 = self.daycare2.clone();
        s.daycare_egg = self.daycare_egg.clone();
        s.daycare_breeding = self.daycare_breeding;
        s.tower_records = self.tower_records.clone();
        s.tower_prize_modes = self.tower_prize_modes.clone();
        s.tower_challenge = self.tower.clone();
        s.link_battle_records = self
            .link_battle_records
            .iter()
            .filter(|r| !r.is_empty() && !r.name.is_empty())
            .cloned()
            .collect();
        s.union_room_registered_texts = if *self.union_room_registered_texts
            == firered_data::save::default_union_room_registered_texts()
        {
            None
        } else {
            Some((*self.union_room_registered_texts).clone())
        };
        #[cfg(target_os = "none")]
        {
            s.native_flags_snapshot = Some(Box::new(self.flags.native_snapshot()));
        }
        #[cfg(not(target_os = "none"))]
        {
            s.native_flags_snapshot = None;
        }
        s.last_heal = self.last_heal.clone();
        s.last_heal_id = self.last_heal_id.clone();
        s.last_heal_warp = Some(self.last_heal_warp);
        s.continue_game_warp = self.continue_game_warp;
        s.continue_game_warp_status = self.continue_game_warp_status;
        s.total_steps = self.total_steps;
        s.play_frames = self.play_frames;
        s.hall_of_fame = self.hall_of_fame.clone();
        s.hall_of_fame_records = self.hall_of_fame_records.clone();
        s.trainer_card_photo = self.trainer_card_photo.clone();
        s.dex_seen = self.dex_seen.clone();
        s.dex_caught = self.dex_caught.clone();
        s.dex_personalities = self.dex_personalities;
        s.national_dex_magic = Some(self.national_dex_magic);
        s.story_flags = self.story_flags.clone();
        #[cfg(target_os = "none")]
        {
            s.flags = Vec::new();
        }
        #[cfg(not(target_os = "none"))]
        {
            s.flags = self.flags.saved_names();
        }
        s.game_stats = self.game_stats.saved_pairs();
        s.vars = self.vars.saved_pairs();
        s.selphy_request_is_native =
            (277..=411).contains(&self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"));
        s.repel_steps = self.repel_steps;
        s.running_shoes = self.running_shoes;
        s.start_menu_opened = self.start_menu_opened;
        s.flash_active = self.flash_active;
        s.flash_level = Some(self.flash_screen.level);
        s.text_speed = self.text_speed;
        s.battle_anim = self.battle_anim;
        s.battle_style_set = self.battle_style_set;
        s.sound_stereo = self.sfx.sound_stereo();
        s.frame_type = self.frame_type;
        s.button_mode = self.button_mode;
    }

    #[inline(never)]
    fn fill_save_state_objects(&self, s: &mut SaveState) {
        let (x, y) = (s.x, s.y);
        s.dynamic_warp_origin = self.dynamic_warp_origin.clone();
        s.dynamic_warp_origin_id = self.dynamic_warp_origin_id;
        s.dynamic_warp_dest = self.dynamic_warp_dest.clone();
        s.dynamic_warp_dest_id = self.dynamic_warp_dest_id;
        s.boulder_moves = self.boulder_moves.clone();
        s.object_template_writes = self.object_template_writes.clone();
        s.object_templates = Some((*self.object_templates).clone());
        s.saved_bgm = self.saved_bgm.filter(|&song| song != 0);
        s.saved_weather = self.saved_weather;
        s.map_view = (!self.map.is_heap_released()).then(|| self.snapshot_map_view_at((x, y)));
        s.map_layout_id = Some(self.map.layout_id());
        s.field_objects = Some(self.snapshot_field_objects());
        s.auxiliary_objects = Some(self.snapshot_auxiliary_objects());
        s.object_copyable_movements = self
            .object_copyable_movements
            .iter()
            .any(|&v| v != 0)
            .then_some(self.object_copyable_movements);
        s.quest_log_object_components =
            Some(std::array::from_fn(|slot| self.quest_log_object_component(slot)));
        s.object_animation_pause_backups = self
            .object_animation_pause_backups
            .iter()
            .any(|v| v.anim || v.affine)
            .then_some(self.object_animation_pause_backups);
        s.object_jump_landing_disabled = self
            .object_jump_landing_disabled
            .iter()
            .any(|&v| v)
            .then_some(self.object_jump_landing_disabled);
        s.object_offscreen = self
            .object_offscreen
            .iter()
            .any(|&v| v)
            .then_some(self.object_offscreen);
        s.object_invisible = Some(self.object_invisible);
        s.object_ground = self
            .object_ground
            .iter()
            .any(|g| *g != Default::default())
            .then_some(self.object_ground);
        s.object_animation_control = self
            .object_animation_control
            .iter()
            .any(|g| *g != Default::default())
            .then_some(self.object_animation_control);
        s.object_coordinates = self
            .object_coordinates
            .iter()
            .any(|c| *c != Default::default())
            .then_some(self.object_coordinates);
    }

    #[inline(never)]
    fn fill_save_state_tail(&self, s: &mut SaveState) {
        s.quest_log = self
            .quest_log
            .scenes()
            .iter()
            .any(|sc| sc.start_type() != 0)
            .then(|| firered_data::quest_log::SavedScenes::from_bank(&self.quest_log));
        s.player_name = self.player_name.clone();
        s.easy_chat_profile = self.easy_chat_profile.clone();
        s.easy_chat_profile_native_hints = self.easy_chat_profile_native_hints;
        s.player_female = self.player_female;
        s.rival_name = self.rival_name.clone();
        s.got_bike = self.got_bike;
        s.pc_mons = Vec::new();
        s.pc_boxes = self.pc_boxes.clone();
        s.pc_current_box = self.pc_box_cursor as u8;
        s.pc_items = self.pc_items.clone();
        s.roamer = self.roamer.clone();
        s.vs_seeker_steps = self.vs_seeker_steps;
        s.trainer_rematches = self.trainer_rematches.clone();
        s.vs_seeker_ready_steps = self.vs_seeker_ready_steps;
        s.rematch_wins = self.rematch_wins.clone();
        s.escape_warp = self.escape_warp.clone();
        s.escape_warp_data = Some(self.escape_warp_data);
        s.ledges_hopped = self.ledges_hopped;
    }

    pub(super) fn restore_save_components(&mut self, s: &SaveState) {
        self.leave_help_startup_owner();
        self.help.save_status = 1;
        self.quest_log_playback = None;
        self.teachy_tv = None;
        self.quest_log_field = Default::default();
        self.quest_log_recording = None;
        self.quest_log_event_policy = Default::default();
        self.quest_log_arrival_pending = false;
        self.different_save_file = false;
        self.vs_seeker_task = None;
        self.vs_seeker_reset_pending = false;
        self.player_vs_seeker_graphics = None;
        self.player_fishing_graphics = None;
        self.player_fishing_offset = (0, 0);
        self.pending_wall_town_map = false;
        self.vs_seeker_emotes.clear();
        self.actor.set_facing_locked(false);
        *self.quest_log=s.quest_log.as_ref().map(|s|s.bank()).unwrap_or_default();
        // Restore persistent flags first: NPC spawn filtering uses them.
        self.defeated_trainers = s.defeated_trainers.clone();
        self.picked_items = s.picked_items.clone();
        self.safari_active = s.safari_active;
        self.safari_steps = s.safari_steps;
        self.coins = s.coins;
        self.berry_powder = s.berry_powder;
        self.berry_speeds = s.berry_pressing_speeds;
        self.berry_picking_best = s.berry_picking_best;
        self.pokemon_jump_best = s.pokemon_jump_best;
        self.game_corner_scores = s.game_corner_scores;
        self.game_corner_window = Default::default();
        self.daycare = s.daycare.clone();
        self.daycare_four_island = s.daycare_four_island.clone();
        self.daycare2 = s.daycare2.clone();
        self.daycare_egg = s.daycare_egg.clone();
        self.daycare_breeding = s.daycare_breeding;
        self.tower_records = s.tower_records.clone();
        self.tower_prize_modes = s.tower_prize_modes.clone();
        self.ereader_trainer_tower = s.ereader_trainer_tower.clone().map(Box::new);
        self.tower_unk9 = s.tower_unk9;
        self.tower = s.tower_challenge.clone();
        self.link_battle_records = std::array::from_fn(|i| {
            s.link_battle_records.get(i).cloned().unwrap_or_default()
        });
        *self.union_room_registered_texts = s
            .union_room_registered_texts
            .clone()
            .unwrap_or_else(firered_data::save::default_union_room_registered_texts);
        self.league_lighting = None;
        self.league_lighting_bank7 = None;
        // Continue clears the volatile VBlank binding. The saved map's
        // OnResume re-arms it only for an unfinished, non-expired run.
        self.tower_timer_running = false;
        self.last_heal = s.last_heal.clone();
        self.last_heal_id = s.last_heal_id.clone();
        self.trainer_card_photo = s.trainer_card_photo.clone();
        self.last_heal_warp = s.last_heal_warp.unwrap_or_else(||
            firered_data::heal_locations::LastHealWarp::from_legacy(s.last_heal.as_ref()));
        self.continue_game_warp = s.continue_game_warp;
        self.continue_game_warp_status = s.continue_game_warp_status;
        self.hall_of_fame_screen = None;
        self.hall_of_fame_pc = None;
        self.hall_of_fame_pc_pending = false;
        self.field_pc = Default::default();
        self.hall_of_fame_pc_resume_choice = None;
        self.hall_of_fame_pc_return = None;
        self.pokedex_screen = None;
        self.pokedex_entry = None;
        self.pokedex_entry_visible = (0, 0);
        self.pokedex_return = None;
        self.trainer_card = None;
        self.trainer_card_entry = None;
        self.trainer_card_return = None;
        self.slots = None;
        self.slot_machine_callback_started = false;
        self.slot_machine_callbacks = 0;
        self.slot_machine_return = None;
        self.soft_reset_requested = false;
        self.total_steps = s.total_steps;
        self.play_frames = s.play_frames;
        self.hall_of_fame = s.hall_of_fame.clone();
        self.hall_of_fame_records = s.hall_of_fame_records.clone();
        self.dex_seen = s.dex_seen.clone();
        self.dex_caught = s.dex_caught.clone();
        self.dex_personalities = s.dex_personalities;
        self.story_flags = firered_data::studio_states::flags(&s.story_flags);
        *self.fame_checker_bank = s.fame_checker.clone().unwrap_or_else(||
            firered_data::fame_checker_bank::Bank::from_legacy_flags(&self.story_flags));
        self.sync_fame_pick_state();
        self.flags = firered_data::flags::FlagSet::from_names(&firered_data::studio_states::flags(&s.flags));
        if let Some(snap) = &s.native_flags_snapshot {
            self.flags.restore_native_snapshot(snap);
            for extra in firered_data::studio_states::flags(&s.flags) {
                self.flags.set(&extra);
            }
        }
        // Some legacy checkpoints carry both current-stop aliases before
        // ever visiting Seafoam. They would suppress Route20's initial rock
        // reset and select calm water without solving either puzzle. Remove
        // only this orphan pair; any native flag, visit or pushed rock keeps
        // an old save's potentially legitimate progress intact.
        let old_currents = ["seafoam_b3f_current_stopped", "seafoam_b4f_current_stopped"];
        if old_currents.iter().all(|marker| self.story_flags.iter().any(|f| f == marker))
            && !s.map.starts_with("SeafoamIslands_")
            && !s.boulder_moves.iter().any(|b| b.map.starts_with("SeafoamIslands_"))
            && !self.flags.saved_names().iter().chain(&self.story_flags).any(|f|
                !old_currents.contains(&f.as_str()) && f.to_ascii_uppercase().contains("SEAFOAM"))
        {
            self.story_flags.retain(|f| !old_currents.contains(&f.as_str()));
        }
        self.migrate_loaded_badge_flags(s.badge_flags_independent);
        // The former Celio handover recorded this completion alias. Restore
        // the native link flag before map callbacks inspect the League gate;
        // a consumed SAPPHIRE is not evidence that the quest is unfinished.
        if self.story_flags.iter().any(|f| f == "sapphire_given") {
            self.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
        }
        // Former static-mon shortcuts recorded readable win markers without
        // the original FOUGHT bits. Preserve those proven completions on
        // Continue; OnTransition must not re-show a defeated encounter.
        for (legacy,fought,hidden) in Self::LEGACY_STATIC_MON_FLAGS {
            if self.story_flags.iter().any(|f|f==legacy) {
                self.set_flag(fought);self.set_flag(hidden);
                self.story_flags.retain(|f|f!=legacy);
            }
        }
        // The old A-on-rock puzzle saved one completion marker. Preserve
        // that completion, but discard its fake touch counters: partial
        // touches are not the original VAR_TEMP_* floor-button progress.
        if self.story_flags.iter().any(|f| f == "tanoby_unlocked") {
            self.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        }
        self.story_flags.retain(|f| f != "tanoby_unlocked" && !(0..7)
            .any(|i| f == &format!("tanoby_switch_{i}")));
        // The former immediate fossil revival saved readable receipts.
        // Preserve those proven completions without inferring acquisition
        // flags or an unfinished revival from inventory/dex ownership.
        for (legacy, native) in [("revived_helix", "FLAG_REVIVED_HELIX"),
            ("revived_dome", "FLAG_REVIVED_DOME"), ("revived_amber", "FLAG_REVIVED_AMBER")] {
            if self.story_flags.iter().any(|f| f == legacy) {
                self.set_flag(native);
                self.story_flags.retain(|f| f != legacy);
            }
        }
        // Preserve the former prospector's completion marker even if its
        // reward has since been sold; inventory alone cannot identify a gift.
        if self.story_flags.iter().any(|f| f == "got_nugget_dunsparce") {
            self.set_flag("FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL");
            self.story_flags.retain(|f| f != "got_nugget_dunsparce");
        }
        // The former Route 12 shortcut saved only this receipt marker.
        // Migrate on Continue so spending TM27 cannot award a second copy.
        if self.story_flags.iter().any(|f| f == "got_tm27") {
            self.set_flag("FLAG_GOT_TM27");
            self.story_flags.retain(|f| f != "got_tm27");
        }
        // Old Warden exchanges recorded only this story marker. Migrate it
        // in memory so the original script cannot award a second HM04.
        if self.story_flags.iter().any(|f| f == "got_hm04") {
            self.set_flag("FLAG_GOT_HM04");
            self.story_flags.retain(|f| f != "got_hm04");
        }
        // The old direct Dojo gift recorded only this marker. Canonicalize
        // it on Continue so the original YESNO script cannot grant it twice.
        if self.story_flags.iter().any(|f|f=="hitmon_dojo") {
            self.set_flag("FLAG_GOT_HITMON_FROM_DOJO");
            self.story_flags.retain(|f|f!="hitmon_dojo");
        }
        if self.story_flags.iter().any(|f| f == "got_togepi_egg") {
            self.set_flag("FLAG_GOT_TOGEPI_EGG");
            self.story_flags.retain(|f| f != "got_togepi_egg");
        }
        for (legacy, species, caught, flew, hidden) in [
            ("deoxys_fought", "DEOXYS", "FLAG_FOUGHT_DEOXYS", "FLAG_DEOXYS_FLEW_AWAY", "FLAG_HIDE_BIRTH_ISLAND_METEORITE"),
            ("lugia_fought", "LUGIA", "FLAG_FOUGHT_LUGIA", "FLAG_LUGIA_FLEW_AWAY", "FLAG_HIDE_LUGIA"),
        ] {
            if self.story_flags.iter().any(|f| f == legacy) {
                self.set_flag(if self.dex_caught.iter().any(|s| s == species) { caught } else { flew });
                self.set_flag(hidden);
                self.story_flags.retain(|f| f != legacy);
            }
        }
        // Migrate the old door spelling in memory; map OnLoad paints the
        // opening from the original flag. Save files are only written on SAVE.
        if self.story_flags.iter().any(|f| f == "ruin_braille_cut") {
            self.set_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE");
            self.story_flags.retain(|f| f != "ruin_braille_cut");
        }
        self.game_stats = firered_data::game_stats::GameStats::from_saved_pairs(&s.game_stats);
        // Older saves stored an unbounded species/level history instead of
        // the native entered-HOF stat. Recover only a missing counter; an
        // explicit saved value remains authoritative.
        if !s.game_stats.iter().any(|(name, _)| name == "GAME_STAT_ENTERED_HOF")
            && !s.hall_of_fame.is_empty()
        {
            self.game_stats.set("GAME_STAT_ENTERED_HOF", s.hall_of_fame.len().min(999) as u32);
        }
        // Old saves counted the ledges in their own field (M563): fold it into
        // the stat table, once.
        if self.game_stats.get("GAME_STAT_JUMPED_DOWN_LEDGES") == 0 && s.ledges_hopped > 0 {
            self.game_stats
                .set("GAME_STAT_JUMPED_DOWN_LEDGES", s.ledges_hopped);
        }
        self.vars = firered_data::vars::VarStore::from_saved_pairs(&firered_data::studio_states::vars(&s.vars));
        self.national_dex_magic = s.effective_national_dex_magic();
        // Only Selphy used the old host compact species index persistently.
        // Photo/icon variables already store native/mail IDs and stay untouched.
        let selphy_request = self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON");
        let native_request = firered_data::save::selphy_request_native(
            selphy_request, s.selphy_request_is_native,
        ).unwrap_or(0);
        if native_request != selphy_request {
            self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", native_request);
        }
        self.migrate_selphy_request();
        self.repel_steps = s.repel_steps;
        self.running_shoes = s.running_shoes;
        self.start_menu_opened = s.start_menu_opened;
        self.flash_active = s.flash_active;
        // RestoreSaveComponents runs before Continue installs the saved map.
        // Derive legacy state from the SAVE's header, not the title/current map.
        let flash_level = s.flash_level.unwrap_or_else(||
            if self.registry.get(&s.map).instance_requires_flash() && !s.flash_active {4}else{0});
        self.flash_screen.load(flash_level);
        self.flash_screen.vblank();
        self.text_speed = s.text_speed;
        self.battle_anim = s.battle_anim;
        self.battle_style_set = s.battle_style_set;
        self.sfx.set_sound_stereo(s.sound_stereo);
        self.frame_type = s.frame_type;
        self.button_mode = s.button_mode;
        crate::battle::set_user_frame_type(self.frame_type);
        self.location_warp_id = s.location_warp_id.unwrap_or(-1);
        self.dynamic_warp_origin = s.dynamic_warp_origin.clone();
        self.dynamic_warp_origin_id = s.dynamic_warp_origin_id;
        self.dynamic_warp_dest = s.dynamic_warp_dest.clone();
        self.dynamic_warp_dest_id = s.dynamic_warp_dest_id;
        self.boulder_moves = s.boulder_moves.clone();
        // Continue retains the saved map's templates and live boulder positions;
        // only ordinary map entry starts a new visit.
        self.object_template_writes = s.object_template_writes.clone();
        *self.object_templates = s.object_templates.clone().unwrap_or_else(|| {
            let mut bank = firered_data::object_templates::ObjectTemplates::default();
            bank.load_header(&s.map);
            bank
        });
        self.saved_bgm = s.saved_bgm.filter(|&song| song != 0);
        self.saved_weather = Some(s.saved_weather.unwrap_or_else(||
            self.registry.get(&s.map).instance_weather()));
        self.field_weather = self.saved_weather.unwrap();
        self.weather_gamma = crate::field_weather::GammaClock::settled(self.field_weather);
        self.player_name = s.player_name.clone();
        self.easy_chat_profile = s.easy_chat_profile.clone();
        self.easy_chat_profile_native_hints = s.easy_chat_profile_native_hints;
        self.player_female = s.player_female;
        self.rival_name = s.rival_name.clone();
        self.got_bike = s.got_bike;
        self.bike_riding = false;
        // Ordinary Continue restores the saved avatar after placement;
        // the one-use continue warp creates a fresh on-foot avatar.
        self.surfing = false;
        // Legacy saves need all 14 boxes even when their flat box is empty.
        self.pc_boxes = if s.pc_boxes.is_empty() {
            let mut box0 = firered_data::save::PcBox::new_default(0);
            box0.mons = s.pc_mons.clone();
            box0.slot_positions = (0..box0.mons.len()).map(|i| i as u8).collect();
            let mut boxes = vec![box0];
            boxes.extend(
                (1..firered_data::save::TOTAL_PC_BOXES)
                    .map(firered_data::save::PcBox::new_default),
            );
            boxes
        } else {
            s.pc_boxes.clone()
        };
        // Old JSON has no currentBox component and defaults to BOX1.
        // Partial legacy box vectors cannot select a nonexistent cell bank.
        self.pc_box_cursor = if usize::from(s.pc_current_box) < self.pc_boxes.len()
            && usize::from(s.pc_current_box) < firered_data::save::TOTAL_PC_BOXES
        {
            usize::from(s.pc_current_box)
        } else {
            0
        };
        // Older constructors saved a field bag here. Restore the PC's flat
        // capacity without discarding owned items, even in an overfull save.
        self.pc_items = firered_data::Bag {
            slots: s.pc_items.slots.clone(),
            ..firered_data::Bag::pc()
        };
        self.field_pc.box_to_send_mon = 0;
        self.roamer = s.roamer.clone();
        self.vs_seeker_steps = s.vs_seeker_steps;
        self.rematch_wins = s.rematch_wins.clone();
        self.active_rematch_base = None;
        self.escape_warp = s.escape_warp.clone();
        self.escape_warp_data = s.escape_warp_data.unwrap_or_else(||
            firered_data::escape_warp::EscapeWarp::from_legacy(s.escape_warp.as_ref()));
        self.ledges_hopped = s.ledges_hopped;
        self.trainer_id = s.trainer_id;
        self.rematch_battle_callback = false;
        self.trainer_rematches = s.trainer_rematches.clone();
        self.vs_seeker_ready_steps = s.vs_seeker_ready_steps;
        self.party = s.party.clone();
        self.saved_player_party = s.party.clone();
        self.selected_party_order.clear();
        self.bag = s.bag.clone();
        self.registered_item = s.registered_item.clone();
        self.native_mail = s.native_mail.clone();
        self.mystery_gift = s.mystery_gift.clone();
        self.ereader_trainer = s.ereader_trainer.clone();
        self.enigma_berry = s.enigma_berry.clone();
        let enigma_arc = self.enigma_berry.clone().map(std::sync::Arc::new);
        for mon in &mut self.party {
            mon.bind_enigma_berry(enigma_arc.clone());
        }
        for mon in &mut self.saved_player_party {
            mon.bind_enigma_berry(enigma_arc.clone());
        }
        self.ram_script = s.ram_script.clone();
        self.money = s.money;
    }

    /// The old map entry cleared all three hide flags together. Recover only
    /// that signature, using the last visited shop tier and its clerk receipts.
    fn restore_legacy_two_island_customers(&mut self, s: &SaveState) -> &'static [(&'static str, &'static str)] {
        const CUSTOMERS: [(&str, &str); 3] = [
            ("FLAG_HIDE_TWO_ISLAND_WOMAN", "FLAG_TWO_ISLAND_SHOP_EXPANDED_1"),
            ("FLAG_HIDE_TWO_ISLAND_BEAUTY", "FLAG_TWO_ISLAND_SHOP_EXPANDED_2"),
            ("FLAG_HIDE_TWO_ISLAND_POKE_MANIAC", "FLAG_TWO_ISLAND_SHOP_EXPANDED_3"),
        ];
        let tier = self.vars.get("VAR_MAP_SCENE_TWO_ISLAND");
        if s.two_island_customers_scripted || !self.has_flag("FLAG_VISITED_TWO_ISLAND")
            || !(1..=3).contains(&tier) || CUSTOMERS.iter().any(|(flag, _)| self.has_flag(flag))
        {
            return &[];
        }
        let pending = &CUSTOMERS[usize::from(tier - 1)..];
        if pending.iter().any(|(_, receipt)| self.has_flag(receipt)) {
            return &[];
        }
        for &(flag, _) in pending {
            self.set_flag(flag);
        }
        pending
    }

    /// Restore a save snapshot through the normal Continue path.
    pub fn load_save(&mut self, s: &SaveState) {
        self.pending_connection_arrival = None;
        self.trainer_common=None;
        self.pointer_cancel();
        self.authored_credits=None;
        let migrated = s.migrated_content();
        let s = migrated.as_ref();
        self.native_move_relearner = None;
        self.native_move_deleter = None;
        self.field_naming = None;
        self.caught_naming = None;
        self.field_callback_continuation = None;
        self.map_warp_continuations.clear();
        self.pending_map_callbacks.clear();
        self.pending_map_spawn = None;
        self.map_callback_active = false;
        self.native_battle_reshow=None;
        self.native_mailbox = None;
        self.native_mail_manager = crate::mailbox::controller::Manager([0; 16]);
        self.native_party_mail_take = None;
        self.native_party_item_give = None;
        self.native_party_bag_parent = None;
        self.native_field_tutor = None;
        self.flash_menu = None;
        self.fly_flow = None;
        self.flash_banner = None;
        self.flash_player_pose = false;
        self.native_field_tasks.reset();
        self.return_field_tileset_copies.clear();
        self.native_party_bag_memory = crate::party_bag_parent::Context::default();
        self.bag_menu_memory = crate::storage_item_bag::BagMemory::default();
        self.native_party_give_origin = None;
        self.native_mail_view = None;
        self.native_fame_checker = None;
        self.easy_chat = None;
        self.profile_chat = None;
        self.pending_mail_give = None;
        self.menu = None;
        self.pokedex_screen = None;
        self.pokedex_entry = None;
        self.pokedex_return = None;
        self.trainer_card = None;
        self.trainer_card_entry = None;
        self.trainer_card_return = None;
        self.pc_menu = None;
        self.shop = None;
        self.pouch = None;
        self.elevator_menu = None;
        self.mail_view = None;
        self.restore_save_components(s);
        let migrated_customers = self.restore_legacy_two_island_customers(s);
        // Restore party/bag/money before the map's callbacks inspect them.
        let facing = match s.facing {
            firered_data::FACING_UP => Direction::Up,
            firered_data::FACING_LEFT => Direction::Left,
            firered_data::FACING_RIGHT => Direction::Right,
            _ => Direction::Down,
        };
        let continue_warp = self.continue_game_warp.filter(|_| self.continue_game_warp_status);
        if let Some((warp, map)) = continue_warp.and_then(|w| w.map().map(|map| (w, map))) {
            // CB2_ContinueSavedGame takes the saved continue warp only once
            // in RAM. A reset before the next SAVE reads the on-disk status
            // again, just as the cartridge does. This is a fresh map load,
            // so old Hall of Fame objects, TEMP vars and the saved viewport
            // must not be resumed on Pallet Town's new map.
            self.continue_game_warp_status = false;
            self.safari_active = false;
            self.safari_steps = 0;
            self.clear_flag("FLAG_SYS_SAFARI_MODE");
            self.vars.set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 0);
            self.sfx.stop_map_music();
            self.script_run = None;
            self.script_overlay = None;
            self.script_lock = false;
            self.script_lock_all = false;
            self.movements.clear();
            self.cutscene = None;
            self.dialogue = None;
            self.warp_anim = None;
            self.enter_map_at_warp(map, i32::from(warp.coords().0), i32::from(warp.coords().1), warp.warp_id());
            self.start_screen_fade("FADE_FROM_BLACK", 0);
        } else {
            self.continue_saved_map(&s.map, s.x, s.y, facing, s.map_view.as_ref(), s.map_layout_id,
                s.field_objects.as_deref(), s.auxiliary_objects.as_ref(),
                s.object_copyable_movements.unwrap_or([0;16]),
                s.object_animation_pause_backups.unwrap_or([Default::default();16]),
                s.object_jump_landing_disabled.unwrap_or([false;16]),
                s.object_offscreen.unwrap_or([false;16]),
                s.object_ground,s.object_animation_control.unwrap_or_default(),s.object_coordinates,s.object_invisible);
            // Legacy saves contain no identities for retired physical slots.
            *self.quest_log_object_components = s.quest_log_object_components.unwrap_or([None;16]);
        }
        // Saved live objects deliberately override header flags on Continue.
        // A migrated encounter or shop customer can still occupy an old slot.
        let migrated_static_hidden: Vec<_> = Self::LEGACY_STATIC_MON_FLAGS.into_iter()
            .filter_map(|(legacy,_,hidden)|s.story_flags.iter().any(|f|f==legacy).then_some(hidden)).collect();
        let retired: Vec<_> = self.npcs.iter().enumerate().filter_map(|(i, npc)| {
            let flag = npc.object_flag.as_deref()?;
            let hidden_customer = npc.object_map == "TwoIsland"
                && migrated_customers.iter().any(|&(customer, _)| customer == flag)
                && self.has_flag(flag);
            (migrated_static_hidden.contains(&flag) || hidden_customer).then_some(i)
        }).collect();
        for i in retired {self.deactivate_object(i);}
        self.center_camera();
        self.camera.update(0.0);
        self.help_owner_key = None;
        self.refresh_help_context();
    }

    /// Save to a JSON or native 128 KiB GBA `.sav`/`.srm` file.
    #[cfg(feature = "std")]
    pub fn save_to_file(&mut self, path: &std::path::Path) -> Result<(), String> {
        self.save_player_party_to_bank();
        let state = self.to_save();
        if crate::storage::is_binary_gba_sav_path(path) {
            let existing = std::fs::read(path).ok();
            let bytes = state.write_gba_sav_slot(existing.as_deref());
            std::fs::write(path, bytes).map_err(|e| e.to_string())
        } else {
            std::fs::write(path, state.to_json()).map_err(|e| e.to_string())
        }
    }

    #[cfg(feature = "std")]
    pub fn load_from_file(path: &std::path::Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let state = if crate::storage::is_binary_gba_sav_path(path)
            || (bytes.len() == firered_data::gba_sav::GBA_SAV_SIZE && !bytes.starts_with(b"{"))
        {
            SaveState::from_gba_sav_bytes(&bytes)?
        } else {
            let raw = String::from_utf8(bytes).map_err(|e| e.to_string())?;
            SaveState::from_json(&raw)?
        };
        // Bootstrap without running entry scripts against fresh-game state.
        // load_save restores persistent state before performing the map entry.
        let mut game = Self::new_internal(&state.map, false).map_err(|e| e.to_string())?;
        game.load_save(&state);
        Ok(game)
    }

    /// New Game and the ending both replace game RAM while keeping the
    /// host's save destination and pointer setting.
    #[inline(never)]
    pub(crate) fn fresh_pallet_town_boxed(&mut self, run_entry_hooks: bool) -> Box<Self> {
        let slot = std::mem::take(&mut self.save_slot);
        let mut fresh = Self::new_with_slot_boxed("PalletTown", run_entry_hooks, slot)
            .expect("embedded Pallet Town map");
        fresh.enable_touch_ui(self.touch_ui.enabled);
        #[cfg(feature = "debug-server")]
        {
            fresh.debug_harness.save_path = self.debug_harness.save_path.take();
        }
        fresh
    }

    pub(crate) fn fresh_pallet_town(&mut self, run_entry_hooks: bool) -> Self {
        *self.fresh_pallet_town_boxed(run_entry_hooks)
    }

    /// The ending's SoftReset(RESET_ALL) resets RAM before the copyright /
    /// title chain reloads the fixed save slot.
    #[inline(never)]
    pub fn take_soft_reset_boxed(&mut self) -> Option<Box<Self>> {
        if !std::mem::take(&mut self.soft_reset_requested) {
            return None;
        }
        let mut fresh = self.fresh_pallet_town_boxed(true);
        *fresh.sfx = self.sfx.take_after_soft_reset();
        Some(fresh)
    }

    pub fn take_soft_reset(&mut self) -> Option<Self> {
        self.take_soft_reset_boxed().map(|b| *b)
    }

    pub(crate) fn request_soft_reset(&mut self) {
        self.soft_reset_requested = true;
    }

    /// `ClearSaveData()` (`src/save.c`): wipes both regular save sectors and
    /// Hall of Fame sectors on the configured save slot (and debug save path).
    pub(crate) fn clear_all_save_data(&mut self) {
        let _ = self.save_slot.clear();
        #[cfg(feature = "debug-server")]
        if let Some(ref p) = self.debug_harness.save_path {
            let _ = crate::storage::clear_save_at(p);
        }
        self.hall_of_fame.clear();
        self.hall_of_fame_records.clear();
    }

}
