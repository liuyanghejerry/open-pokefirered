use super::*;

impl FireRedGame {
    /// Step NPC wander one frame. Follows movement_type with range limits;
    /// NPCs never enter walls, the player's tile, or each other's tiles.
    /// Dialogue pauses movement (callers skip this when text is open).
    /// One frame of the tileset-animation dispatchers for this map's primary
    /// and secondary tilesets (src/tileset_anims.c UpdateTilesetAnimations).
    pub(super) fn tick_tileset_anims(&mut self) {
        let writes = self.collect_field_tileset_animation_copies();
        self.apply_field_tileset_animation_copies(writes);
    }

    pub(super) fn collect_field_tileset_animation_copies(&mut self) -> Vec<(Option<String>, usize, [u8; 64])> {
        // The tilesets on screen: the current map's two, plus each connected
        // neighbour's (its rows are drawn across the edge). One phase per
        // tileset, however many visible maps carry it.
        let mut keys: Vec<String> = Vec::new();
        {
            let mut add = |m: &firered_data::GameMap, keys: &mut Vec<String>| {
                let (primary, secondary) = m.tileset_keys();
                for k in [primary, secondary] {
                    if !keys.iter().any(|x| *x == k) {
                        keys.push(k);
                    }
                }
                for (key,_) in m.custom_animation_clocks(){if !keys.iter().any(|k|k==key){keys.push(key.to_owned());}}
            };
            add(&self.map, &mut keys);
            for c in &self.events.connections {
                if let Some(name) = &c.map_name {
                    if let Some(m) = self.registry.find(name) {
                        add(m, &mut keys);
                    }
                }
            }
        }
        let neighbours: Vec<String> = self
            .events
            .connections
            .iter()
            .filter_map(|c| c.map_name.clone())
            .collect();
        // `None` targets the current map's own copy; `Some(name)` a neighbour's.
        let mut writes: Vec<(Option<String>, usize, [u8; 64])> = Vec::new();
        for key in keys {
            let cycle = if key.starts_with("studio:") {
                self.map.custom_animation_cycle(&key).or_else(||neighbours.iter().filter_map(|name|self.registry.find(name).and_then(|m|m.custom_animation_cycle(&key))).next()).unwrap_or(0)
            }else{self.tileset_anims.cycle(&key)};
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
            let (primary, secondary) = self.map.tileset_keys();
            if primary == key || secondary == key {
                self.tileset_anims
                    .apply(&key, counter, &mut |idx, px| writes.push((None, idx, *px)));
            }
            self.map.apply_custom_animation(&key,counter,&mut|idx,px|writes.push((None,idx,*px)));
            for name in &neighbours {
                let Some(m) = self.registry.find(name) else {
                    continue;
                };
                m.apply_custom_animation(&key,counter,&mut|idx,px|writes.push((Some(name.clone()),idx,*px)));
                let (primary, secondary) = m.tileset_keys();
                if primary == key || secondary == key {
                    let owner = Some(name.clone());
                    self.tileset_anims.apply(&key, counter, &mut |idx, px| {
                        writes.push((owner.clone(), idx, *px))
                    });
                }
            }
        }
        writes
    }

    pub(super) fn apply_field_tileset_animation_copies(&mut self, writes: Vec<(Option<String>, usize, [u8; 64])>) {
        for (owner, idx, px) in writes {
            match owner {
                None => self.map.set_tile(idx, &px),
                Some(name) => {
                    if let Some(m) = self.registry.find_mut(&name) {
                        m.set_tile(idx, &px);
                    }
                }
            }
        }
    }


}
