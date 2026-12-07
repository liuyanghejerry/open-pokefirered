use super::*;

impl FireRedGame {
    /// Step NPC wander one frame. Follows movement_type with range limits;
    /// NPCs never enter walls, the player's tile, or each other's tiles.
    /// Dialogue pauses movement (callers skip this when text is open).
    /// One frame of the tileset-animation dispatchers for this map's primary
    /// and secondary tilesets (src/tileset_anims.c UpdateTilesetAnimations).
    pub(super) fn tick_tileset_anims(&mut self) {
        #[cfg(target_os = "none")]
        if self.tileset_anims.is_pure_static() && self.map.custom_animation_clocks().next().is_none() {
            let (p0, s0) = self.map.tileset_key_strs();
            let keys = if p0 == s0 { [p0, ""] } else { [p0, s0] };
            for key in keys {
                if key.is_empty() {
                    continue;
                }
                let cycle = self.tileset_anims.cycle(key);
                if cycle == 0 {
                    continue;
                }
                let counter = if let Some(c) = self.tileset_anim_counters.get_mut(key) {
                    *c += 1;
                    if *c >= cycle {
                        *c = 0;
                    }
                    *c
                } else {
                    let v = if 1 >= cycle { 0 } else { 1 };
                    self.tileset_anim_counters.insert(key.to_string(), v);
                    v
                };
                self.tileset_anims.apply_static(key, counter, &mut |idx, px| {
                    self.map.set_tile_static(idx, px);
                    self.tileset_anim_gen = self.tileset_anim_gen.wrapping_add(1);
                    crate::gba_ppu::mark_tileset_tile_dirty(idx);
                });
            }
            return;
        }
        let writes = self.collect_field_tileset_animation_copies();
        self.apply_field_tileset_animation_copies(writes);
    }

    pub(super) fn collect_field_tileset_animation_copies(&mut self) -> Vec<(Option<String>, usize, [u8; 64])> {
        let mut native_keys: [&'static str; 16] = [""; 16];
        let mut native_len = 0usize;
        let mut custom_keys: Vec<String> = Vec::new();
        let push_native = |k: &'static str, buf: &mut [&'static str; 16], len: &mut usize| {
            if !buf[..*len].contains(&k) && *len < buf.len() {
                buf[*len] = k;
                *len += 1;
            }
        };
        {
            let (p0, s0) = self.map.tileset_key_strs();
            push_native(p0, &mut native_keys, &mut native_len);
            push_native(s0, &mut native_keys, &mut native_len);
            for (key, _) in self.map.custom_animation_clocks() {
                if !custom_keys.iter().any(|k| k == key) {
                    custom_keys.push(key.to_owned());
                }
            }
            #[cfg(not(target_os = "none"))]
            for c in &self.events.connections {
                if let Some(name) = c.map_name.as_deref() {
                    if let Some(m) = self.registry.find(name) {
                        let (pn, sn) = m.tileset_key_strs();
                        push_native(pn, &mut native_keys, &mut native_len);
                        push_native(sn, &mut native_keys, &mut native_len);
                        for (key, _) in m.custom_animation_clocks() {
                            if !custom_keys.iter().any(|k| k == key) {
                                custom_keys.push(key.to_owned());
                            }
                        }
                    }
                }
            }
        }
        let mut writes: Vec<(Option<String>, usize, [u8; 64])> = Vec::new();
        let (cur_primary, cur_secondary) = self.map.tileset_key_strs();
        for &key in &native_keys[..native_len] {
            let cycle = self.tileset_anims.cycle(key);
            if cycle == 0 {
                continue;
            }
            let counter = if let Some(c) = self.tileset_anim_counters.get_mut(key) {
                *c += 1;
                if *c >= cycle {
                    *c = 0;
                }
                *c
            } else {
                let v = if 1 >= cycle { 0 } else { 1 };
                self.tileset_anim_counters.insert(key.to_string(), v);
                v
            };
            if cur_primary == key || cur_secondary == key {
                self.tileset_anims
                    .apply(key, counter, &mut |idx, px| writes.push((None, idx, *px)));
            }
            #[cfg(not(target_os = "none"))]
            for c in &self.events.connections {
                let Some(name) = c.map_name.as_deref() else { continue };
                let Some(m) = self.registry.find(name) else { continue };
                let (pn, sn) = m.tileset_key_strs();
                if pn == key || sn == key {
                    let mut owner: Option<String> = None;
                    self.tileset_anims.apply(key, counter, &mut |idx, px| {
                        let owned = owner.get_or_insert_with(|| name.to_owned());
                        writes.push((Some(owned.clone()), idx, *px));
                    });
                }
            }
        }
        for key in custom_keys {
            let cycle = self
                .map
                .custom_animation_cycle(&key)
                .or_else(|| {
                    self.events
                        .connections
                        .iter()
                        .filter_map(|c| c.map_name.as_deref())
                        .filter_map(|name| {
                            self.registry
                                .find(name)
                                .and_then(|m| m.custom_animation_cycle(&key))
                        })
                        .next()
                })
                .unwrap_or(0);
            if cycle == 0 {
                continue;
            }
            let counter = {
                let c = self.tileset_anim_counters.entry(key.clone()).or_insert(0);
                *c += 1;
                if *c >= cycle {
                    *c = 0;
                }
                *c
            };
            self.map
                .apply_custom_animation(&key, counter, &mut |idx, px| writes.push((None, idx, *px)));
            #[cfg(not(target_os = "none"))]
            for c in &self.events.connections {
                let Some(name) = c.map_name.as_deref() else { continue };
                let Some(m) = self.registry.find(name) else { continue };
                m.apply_custom_animation(&key, counter, &mut |idx, px| {
                    writes.push((Some(name.to_owned()), idx, *px))
                });
            }
        }
        writes
    }

    pub(super) fn apply_field_tileset_animation_copies(&mut self, writes: Vec<(Option<String>, usize, [u8; 64])>) {
        for (owner, idx, px) in writes {
            match owner {
                None => {
                    self.map.set_tile(idx, &px);
                    self.tileset_anim_gen = self.tileset_anim_gen.wrapping_add(1);
                    crate::gba_ppu::mark_tileset_tile_dirty(idx);
                }
                Some(name) => {
                    if let Some(m) = self.registry.find_mut(&name) {
                        m.set_tile(idx, &px);
                    }
                    if idx < firered_data::NUM_TILES_IN_PRIMARY as usize {
                        self.tileset_anim_gen = self.tileset_anim_gen.wrapping_add(1);
                        crate::gba_ppu::mark_tileset_tile_dirty(idx);
                    }
                }
            }
        }
    }


}
