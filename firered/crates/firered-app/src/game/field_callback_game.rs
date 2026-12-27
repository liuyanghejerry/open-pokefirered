//! Field sprite services shared by the ordinary field and native local return.
//! These functions do not read keys, run scripts, tick sound or advance clocks.
use super::*;

impl FireRedGame {
    pub(super) fn prepare_field_sprite_callbacks(&mut self) {
        for npc in &mut self.npcs {
            npc.animation_advanced = false;
        }
        for camera in &mut self.camera_events {
            camera.animation_advanced = false;
        }
        self.player_animation_advanced = false;
        self.object_animation_callback_started = [false; 16];
        self.object_visibility_callbacks = [false; 16];
        self.object_ground_jump_finished = [false; 16];
    }

    pub(super) fn finish_field_sprite_callbacks(&mut self) {
        self.tick_flash_banner_sprite();
        for i in 0..self.npcs.len() {
            if self.npcs[i].active && !self.npcs[i].animation_advanced {
                self.advance_npc_sprite_animation(i);
            }
        }
        if !self.player_animation_advanced {
            self.advance_player_animation();
        }
        for i in 0..self.camera_events.len() {
            if self.camera_events[i].active && !self.camera_events[i].animation_advanced {
                let owner = ObjectSlotOwner::Camera(i);
                self.begin_object_animation_callback(owner);
                self.finish_object_animation_callback(owner);
                self.camera_events[i].advance_animation(&self.vars);
            }
        }
        // Free player/NPC callbacks still use the existing field phase;
        // held objects above sample visibility in their sprite callback.
        let cam_off = (
            -(firered_data::platform::round_f32_i32(self.camera.position.x)) as i16,
            (-(firered_data::platform::round_f32_i32(self.camera.position.y))
                - i32::from(self.fall_camera_pan)) as i16,
        );
        let is_ss_anne = self.map.name() == "SSAnne_Exterior";
        for slot in 0..16 {
            if !self.object_visibility_callbacks[slot] {
                if let Some(owner) = self.object_slots[slot] {
                    if self.object_ground_spawn_pending[slot] {
                        self.ensure_object_ground_spawn(owner);
                    }
                    if self.object_ground[slot]
                        .will_pass(firered_data::object_ground::Phase::Finish)
                    {
                        let (current, previous) = self.object_ground_coords_slot(slot, owner);
                        self.process_object_ground_stop(owner, current, previous);
                    }
                    self.update_object_visibility_slot(slot, owner, cam_off, is_ss_anne);
                }
            }
        }
    }

    pub(super) fn record_field_arrival(&mut self) {
        if self.intro.is_none() && self.new_game.is_none() && self.quest_log_arrival_pending {
            self.quest_log_arrival_pending = false;
            if let Some(section) = firered_data::quest_log::native_map_section(self.map.name()) {
                self.record_quest_log_event(42, &section.to_le_bytes());
            }
        }
    }

    pub(super) fn tick_field_movement_sprite_callbacks(&mut self) {
        self.capture_field_shadow_samples();
        if self.quest_log_playback.is_none()
            && (!self.movements.is_empty()
                || self.native_held_actions.iter().any(Option::is_some)
                || !self.dust.is_empty()
                || !self.ss_anne_sprites.is_empty()
                || self.object_priority_ground_pending.iter().any(|p| *p)
                || self
                    .camera_events
                    .iter()
                    .any(|c| c.active && c.ground_spawn_pending))
        {
            let running = std::mem::take(&mut self.movements);
            self.movements = self.tick_movement_sprite_pass(running);
        }
    }

    pub(super) fn tick_restored_field_sprites(&mut self) {
        self.prepare_field_sprite_callbacks();
        self.tick_turn_beat();
        self.tick_selected_faces();
        self.tick_field_movement_sprite_callbacks();
        self.tick_npcs();
        self.finish_field_sprite_callbacks();
        self.tick_pending_grass();
        self.tick_pending_dust();
        self.tick_pending_ground_sprites();
        self.tick_field_shadows();
        self.center_camera();
        self.camera.update(0.0);
        self.record_field_arrival();
    }

    pub(super) fn reset_return_field_tilesets(&mut self) {
        self.return_field_tileset_copies.clear();
        self.tileset_anim_counters.clear();
        // InitMapView restores base graphics before InitTilesetAnimations.
        // Keep runtime metatiles, layout, objects and saved viewport intact.
        let mut names = vec![self.map.name().to_string()];
        names.extend(
            self.events
                .connections
                .iter()
                .filter_map(|c| c.map_name.clone()),
        );
        names.sort();
        names.dedup();
        for name in names {
            let map = if name == self.map.name() {
                Some(&mut self.map)
            } else {
                self.registry.find_mut(&name)
            };
            if let Some(map) = map {
                // InitMapView loads the active layout's graphics, including
                // dynamic layout swaps. Only copy graphics; apply_layout
                // would discard the live metatiles and saved viewport.
                let layout = firered_data::map_layouts::get(map.layout_id());
                let graphics = layout
                    .as_ref()
                    .and_then(|layout| layout.graphics_map.as_deref())
                    .unwrap_or(name.as_str());
                let Some(base) = firered_data::GameMap::load(graphics) else {
                    continue;
                };
                for tile in 0..base.tile_count() {
                    if let Some(pixels) = base.tile(tile as u16) {
                        map.set_tile(tile, pixels);
                    }
                }
            }
        }
    }

    pub(super) fn queue_return_field_tileset_copies(&mut self) {
        // UpdateTilesetAnimations resets the CPU transfer list each main CB.
        self.return_field_tileset_copies.clear();
        let current = self.map.name().to_string();
        let copies = self.collect_field_tileset_animation_copies();
        self.return_field_tileset_copies.extend(
            copies
                .into_iter()
                .map(|(map, tile, pixels)| (map.unwrap_or_else(|| current.clone()), tile, pixels)),
        );
    }

    pub(super) fn publish_return_field_tileset_copies(&mut self) {
        let writes = std::mem::take(&mut self.return_field_tileset_copies);
        let current = self.map.name();
        let writes = writes
            .into_iter()
            .map(|(map, tile, pixels)| ((map != current).then_some(map), tile, pixels))
            .collect();
        self.apply_field_tileset_animation_copies(writes);
    }
}
