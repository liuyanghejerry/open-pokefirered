use super::*;

impl FireRedGame {
    /// `SetObjectSubpriorityByElevation`'s row term (src/event_object_movement.c:
    /// 8414-8422) for a field sprite whose 16-px-high box top is `box_top`
    /// pixels down the screen:
    ///
    /// ```c
    /// y = (sprite->y - sprite->centerToCornerVecY + gSpriteCoordOffsetY + 8) & 0xFF;
    /// y = (16 - (y >> 4)) << 1;
    /// sprite->subpriority = sElevationToSubpriority[elevation] + y + subpriority;
    /// ```
    ///
    /// The elevation term is dropped: both sides of every comparison here carry
    /// the *walker's* own elevation (a rustle's `data[0]` is the walker's
    /// `previousElevation`, src/event_object_movement.c:8443-8470), so it
    /// cancels. The caller's own `subpriority` argument is added by the caller.
    ///
    /// `box_top` here is the sprite's **drawn** top (its OAM y), which is what
    /// the port's `draw_*` places: the ROM's `sprite->y` is a *world* coordinate
    /// and `gSpriteCoordOffsetY` carries the camera's own pixel offset
    /// (`sprite->y + centerToCornerVecY + gSpriteCoordOffsetY` is the OAM y,
    /// src/event_object_movement.c:7983-7984; `gSpriteCoordOffsetY =
    /// gTotalCameraPixelOffsetY - sVerticalCameraPan - 8`, src/field_camera.c:
    /// 526-527), so `sprite->y - centerToCornerVecY + gSpriteCoordOffsetY + 8`
    /// in OAM terms is `oam_y - 2 * centerToCornerVecY + 8` — the camera drops
    /// out of the comparison exactly. The ROM-measured check: the walker
    /// (16x32, `centerToCornerVecY` -16) at OAM y 56 ranks 21 and a 16x16 rustle
    /// at OAM y 86 ranks 24 (`SetObjectSubpriorityByElevation`'s measured
    /// `subpriority - 115`, docs/regression-m997 §1).
    pub(super) fn subpriority_row_term(box_top: i32, center_to_corner_y: i32) -> i32 {
        let y = ((box_top - 2 * center_to_corner_y + 8) & 0xFF) >> 4;
        (16 - y) << 1
    }

    /// A rustle's own subpriority: `SetObjectSubpriorityByElevation(
    /// sprite->data[0], sprite, animCmdIndex == 0 ? 4 : 0)` (src/
    /// field_effect_helpers.c:320-332) — the elevation term drops out (see
    /// [`FireRedGame::subpriority_row_term`]), the `4` rides the anim's *first*
    /// command only, and the spawn variant starts at the fifth command
    /// (`SeekSpriteAnim(sprite, 4)`), so it never carries it.
    ///
    /// The first command is **eleven** frames of this counter, not ten: the
    /// flag is read by the sprite callback, which `AnimateSprites` runs *before*
    /// `AnimateSprite` advances the same sprite in the same frame (src/sprite.c:
    /// 256-268), so the callback still sees `animCmdIndex == 0` on the frame the
    /// drain reaches it — the ROM's own numbers show the `+4` on that frame with
    /// `animCmdIndex` already 1 (`f0037` of M997's probe: `cmd=1` and
    /// `sub=131 = 127 + 4`), and the port's `frame` counter is one per ROM frame
    /// (M1002 measured both sides side by side). A rustle one frame past that
    /// window is drawn *in front* of the walker who is stepping into its tile,
    /// which is exactly the 17 px of `field_grass` f09 and the 36 px of f33
    /// (docs/regression-m1002 §1).
    ///
    /// The rustle is 16x16 with `centerToCornerVec` (-8, -8) and its box top is
    /// exactly its tile's top.
    pub(super) fn rustle_subpriority(r: &GrassRustle, cam_y: i32) -> i32 {
        let offset = if r.callback_first_command { 4 } else { 0 };
        Self::subpriority_row_term(r.ty * MT - cam_y, -MT / 2) + offset
    }

    /// An object event sprite's own subpriority: `ObjectEventUpdateSubpriority`
    /// → `SetObjectSubpriorityByElevation(objEvent->previousElevation, sprite,
    /// 1)` (src/event_object_movement.c:8424-8430). An object event's field
    /// sprite is 16x32 with its feet on the tile's bottom edge and
    /// `centerToCornerVec` (-8, -16), so its drawn top is `py - 16` and
    /// `py` is the tile's top edge while standing — the port's `actor.py()`.
    pub(super) fn walker_subpriority(py: i32, cam_y: i32) -> i32 {
        Self::subpriority_row_term(py - MT - cam_y, -MT) + 1
    }

    /// `UpdateGrassFieldEffectSubpriority`'s own test for one object event
    /// sprite (src/field_effect_helpers.c:1398-1420): does this walker's sprite
    /// overlap the rustle in the way that hands the rustle to it?
    ///
    /// The ROM works in sprite-centre coordinates: the rustle's centre is
    /// `tile + (8, 8)` with `centerToCornerVec = (-8, -8)`, an object event's
    /// sprite centre is `(walker.px + 8, walker.py)` with `(-8, -16)` — so the
    /// rustle's x span is its tile's 16 px, `lyhi` is the walker's sprite top,
    /// `ylo` the rustle's bottom edge and `yhi` the rustle's top edge:
    ///
    /// * `xhi < sprite->x && var > sprite->x`: the walker's centre column is
    ///   strictly inside the rustle's tile (a walker one tile over fails);
    /// * `(lyhi < yhi || lyhi < ylo)`: the walker's sprite reaches above the
    ///   rustle's bottom edge (true unless he stands two tiles up);
    /// * `var > yhi`: the walker's own tile row is *below* the rustle's top —
    ///   `walker.py > ry` is `walker tile row >= rustle row`, and standing on
    ///   the rustle's own tile reads `==`, which does **not** hold: that is the
    ///   case the base subpriority already settles (see
    ///   [`FireRedGame::rustle_in_front_of_the_player`]).
    pub(super) fn walker_hands_rustle_to(r: &GrassRustle, px: i32, py: i32) -> bool {
        let xhi = r.tx * MT; // sprite->x + centerToCornerVecX
        let var = r.tx * MT + MT; // sprite->x - centerToCornerVecX
        let centre_x = px + MT / 2;
        if xhi < centre_x && var > centre_x {
            let lyhi = py - MT; // the walker's sprite top
            let ylo = r.ty * MT + MT; // the rustle's bottom edge
            let yhi = ylo - MT; // = the rustle's top edge
            if (lyhi < yhi || lyhi < ylo) && py > yhi {
                return true;
            }
        }
        false
    }

    /// Every walker the ROM's loop tests, in the ROM's own order: object event
    /// 0 is the player (`gPlayerAvatar.objectEventId`) and the map's NPCs follow
    /// in object-event order — the order their templates were spawned in
    /// (`spawn_npcs` walks `events.objects`, `TrySpawnObjectEventTemplate`
    /// assigns ids in the same order), which is the port's `self.npcs` order.
    /// A hidden NPC is a template the reference never built
    /// (`objectEvent->active == FALSE`), so the loop never sees it.
    pub(super) fn rustle_walkers(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        std::iter::once((
            firered_data::platform::round_f32_i32(self.actor.px()),
            firered_data::platform::round_f32_i32(self.actor.py()),
        ))
        .chain(
            self.npcs
                .iter()
                .filter(|n| !n.hidden)
                .map(|n| (
                    firered_data::platform::round_f32_i32(n.px),
                    firered_data::platform::round_f32_i32(n.py),
                )),
        )
    }

    /// The ROM's `UpdateGrassFieldEffectSubpriority` (src/field_effect_helpers.c:
    /// 1390-1421) second half: **what rank does this rustle end up at?**
    ///
    /// After the elevation sort the ROM walks `gObjectEvents` in index order and
    /// re-ranks the sprite to `linkedSprite->subpriority + 2` the first time one
    /// passes [`Self::walker_hands_rustle_to`] and `sprite->subpriority <=
    /// linkedSprite->subpriority` — a value *larger* than that walker's, i.e. a
    /// rank the ROM's `SortSprites` (src/sprite.c:363-437) draws **after** it
    /// (the sort puts the smallest `(oam.priority, subpriority)` first and the
    /// lowest OAM index wins, so smaller is nearer the viewer). The lift is
    /// therefore "hand this rustle to that walker": a walker standing *below* the
    /// blades gets drawn over them, which is the top-down reading of the field.
    ///
    /// The gate `sprite->subpriority <= linkedSprite->subpriority` is what keeps
    /// the lift from *demoting* a rustle that already outranks the walker; the
    /// loop `break`s on the first hit, so the gate always reads the rustle's
    /// rank from the elevation sort — never a rank an earlier walker handed out.
    /// The player is object event 0, so it is tested first and wins whenever it
    /// passes; the NPCs only matter when it does not (M1001).
    pub(super) fn rustle_rank(&self, r: &GrassRustle, cam_y: i32) -> i32 {
        // The rank reads the sprite's *world* position — the camera enters the
        // ROM's row term through `gSpriteCoordOffsetY` and cancels out of it
        // (see `subpriority_row_term`), so the ranking is camera-independent and
        // takes the work layer's camera for every walker.
        let rank = Self::rustle_subpriority(r, cam_y);
        for (px, py) in self.rustle_walkers() {
            let walker = Self::walker_subpriority(py, cam_y);
            if rank <= walker && Self::walker_hands_rustle_to(r, px, py) {
                return walker + 2; // the ROM's lift: behind that walker
            }
        }
        rank
    }

    /// `SortSprites`' own answer for one walker: is the rustle (at `rank`) drawn
    /// in front of a walker ranked `walker` whose drawn top is `walker_top`?
    ///
    /// Equal ranks fall to the same sort's second key: for equal `(priority,
    /// subpriority)` the *smaller* OAM y is drawn in front, i.e. the box that
    /// sits higher on the screen. Both box tops are the camera-space ones the
    /// draw pass uses.
    pub(super) fn rustle_in_front_of_rank(
        r: &GrassRustle,
        cam_y: i32,
        rank: i32,
        walker: i32,
        walker_top: i32,
    ) -> bool {
        if rank == walker {
            return r.ty * MT - cam_y < walker_top;
        }
        rank < walker
    }

    /// The same question for the player alone (M997): the rustle's rank against
    /// the player's sprite.
    pub(super) fn rustle_in_front_of_the_player(&self, r: &GrassRustle) -> bool {
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y);
        let rank = self.rustle_rank(r, cam_y);
        let py = firered_data::platform::round_f32_i32(self.actor.py());
        Self::rustle_in_front_of_rank(
            r,
            cam_y,
            rank,
            Self::walker_subpriority(py, cam_y),
            py - MT - cam_y,
        )
    }

    /// Whether an object event's field sprite shares any pixel with a rustle's
    /// box: the walker is 16x32 with its feet on its tile's bottom edge, so its
    /// box is `(px, py - MT) .. (px + MT, py + MT)` (`centerToCornerVec`
    /// (-8, -16) around `(px + 8, py)`), and the rustle's box is its own tile.
    pub(super) fn walker_overlaps_rustle(r: &GrassRustle, px: i32, py: i32) -> bool {
        let (rx, ry) = (r.tx * MT, r.ty * MT);
        px < rx + MT && px + MT > rx && py - MT < ry + MT && py + MT > ry
    }

    /// The order the field's sprites are drawn in — the ROM's own
    /// (`SortSprites`, src/sprite.c:363-437, then `AddSpritesToOamBuffer`,
    /// :475-493, hands the sorted list the OAM buffer's entries in order).
    ///
    /// The sort works on `gSpritePriorities` = `subpriority | (oam.priority <<
    /// 8)` and is an **ascending, stable** insertion sort with one extra key:
    /// two sprites of equal priority are swapped when the *earlier* one has the
    /// smaller `oam.y`, i.e. equal priorities are ordered by *descending*
    /// `oam.y`. Element 0 of the result is OAM entry 0, which the hardware
    /// draws in front (for equal priorities the lower OAM index wins) — so the
    /// list this returns is **front to back**: the smallest
    /// `(oam.priority, subpriority)`, then the largest `oam.y`, then the
    /// smallest sprite index.
    ///
    /// Objects use cached previousElevation for OAM priority and subpriority.
    /// Grass priority stays2 with its birth elevation; dust captures its
    /// owner's priority; shadows copy owner priority on their callback.
    /// Background/subsprite interleaving remains a separate rendering pass.
    ///
    /// The index key is the sprite's creation order. `gSpriteOrder` is only
    /// reset by `ResetAllSprites` (src/sprite.c:855-864), so the ROM's ties
    /// actually keep the *previous* frame's relative order — and the M1004
    /// probes caught exactly that: Pallet Town's sign lady and the player, same
    /// screen row and same key, came back NPC-first when he stood left of her
    /// and player-first when he stood right (`lady.log` f0215 / f0333). The
    /// port's stable creation order (the player's sprite is the first one made,
    /// the NPCs follow in object-event order, the field effects come last) is
    /// the stand-in; for two 16-wide sprites a tie can only happen on the same
    /// screen row, where their boxes never share a pixel (measured: the
    /// `left`/`right` rows of docs/regression-m1004 §1), so it is a tie the
    /// player never sees.
    pub(super) fn refresh_object_priority_after_ground(&mut self, owner:ObjectSlotOwner) {
        if self.object_elevation(owner).is_some_and(|e| !e.fixed_priority) {
            if let Some(slot)=self.object_slot_for(owner) { self.fixed_sprite_priorities[slot]=None; }
        }
    }

    pub(super) fn object_pixel_position(&self, owner:ObjectSlotOwner) -> (i32,i32) {
        let (x,y) = match owner {
            ObjectSlotOwner::Player => (self.actor.px(),self.actor.py()),
            ObjectSlotOwner::Npc(i) => (self.npcs[i].px,self.npcs[i].py),
            ObjectSlotOwner::Camera(i) => self.camera_events[i].position,
        };
        (firered_data::platform::round_f32_i32(x), firered_data::platform::round_f32_i32(y))
    }

    pub(super) fn init_fixed_object_sprite_priority(&mut self, slot:usize) {
        let Some(owner) = self.object_slots[slot] else {return;};
        if self.object_sprite_ids[slot].is_none() {return;}
        if self.object_elevation(owner).is_some_and(|e| e.fixed_priority) {
            let (_,py) = self.object_pixel_position(owner);
            let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y);
            let sub = Self::elevation_subpriority_base(self.object_elevation(owner).unwrap().previous)
                + Self::walker_subpriority(py,cam_y);
            self.fixed_sprite_priorities[slot] = Some(FixedObjectSpritePriority {priority:2,subpriority:sub as u8});
        }
    }

    pub(super) fn object_priority(&self, owner:ObjectSlotOwner) -> u8 {
        if matches!(owner,ObjectSlotOwner::Player) {
            if let Some(priority)=self.teleport_sprite_priority {return priority;}
            if let Some((priority,_,_))=self.rope_sprite_state {return priority;}
        }
        self.object_slot_for(owner).and_then(|slot| self.fixed_sprite_priorities[slot])
            .map_or_else(|| Self::render_priority(self.object_elevation(owner)),|s| s.priority)
    }

    pub(super) fn set_object_fixed_priority(&mut self, owner:ObjectSlotOwner, fixed:bool, subpriority:Option<u8>) {
        let Some(slot) = self.object_slot_for(owner).filter(|_| self.object_sprite_id(owner).is_some()) else {return;};
        let (px,py) = self.object_pixel_position(owner);
        let state = FixedObjectSpritePriority {priority:self.object_priority(owner),
            subpriority:subpriority.unwrap_or_else(|| self.object_subpriority(owner,py,
                firered_data::platform::round_f32_i32(self.camera.position.y)) as u8)};
        let tile = (px.div_euclid(MT),py.div_euclid(MT));
        let known = self.field_elevation_at(tile.0,tile.1);
        let elevation = match owner {
            ObjectSlotOwner::Player => &mut self.player_elevation,
            ObjectSlotOwner::Npc(i) => &mut self.npcs[i].elevation,
            ObjectSlotOwner::Camera(i) => &mut self.camera_events[i].elevation,
        };
        // A legacy snapshot has no history. An explicit new action establishes
        // a live cache from the current grid; it does not recover lost history.
        elevation.get_or_insert_with(|| firered_data::field_objects::FieldElevationSnapshot::from_template(known,tile))
            .fixed_priority = fixed;
        // ResetObjectSubpriority changes the flag and ground trigger only;
        // sprite fields stay unchanged until the next native callback.
        self.fixed_sprite_priorities[slot] = Some(state);
    }

    pub(super) fn object_elevation(&self, owner: ObjectSlotOwner) -> Option<&firered_data::field_objects::FieldElevationSnapshot> {
        match owner {
            ObjectSlotOwner::Player => self.player_elevation.as_ref(),
            ObjectSlotOwner::Npc(i) => self.npcs.get(i)?.elevation.as_ref(),
            ObjectSlotOwner::Camera(i) => self.camera_events.get(i)?.elevation.as_ref(),
        }
    }

    pub(super) fn elevation_subpriority_base(elevation: u8) -> i32 {
        const BASE: [u8;16] = [115,115,83,115,83,115,83,115,83,115,83,115,83,0,0,115];
        i32::from(BASE[usize::from(elevation & 15)])
    }

    pub(super) fn render_priority(elevation: Option<&firered_data::field_objects::FieldElevationSnapshot>) -> u8 {
        const PRIORITY: [u8;16] = [2,2,2,2,1,2,1,2,1,2,1,2,1,0,0,2];
        // Recreated sprite templates start at priority2. FixedPriority skips
        // UpdateObjectEventElevationAndPriority; mutable custom sprite priority
        // still needs independent runtime state.
        elevation.filter(|e| !e.fixed_priority).map_or(2, |e| PRIORITY[usize::from(e.previous & 15)])
    }

    pub(super) fn object_subpriority(&self, owner: ObjectSlotOwner, py: i32, cam_y: i32) -> i32 {
        if owner==ObjectSlotOwner::Player && self.player_elevation.as_ref().is_some_and(|e|e.fixed_priority) {
            if let Some((_,sub,_))=self.rope_sprite_state {return i32::from(sub);}
        }
        if let Some(slot) = self.object_slot_for(owner) {
            if self.object_elevation(owner).is_some_and(|e|e.fixed_priority)
                || self.object_priority_ground_pending[slot] {
                if let Some(state)=self.fixed_sprite_priorities[slot] { return i32::from(state.subpriority); }
            }
        }
        Self::elevation_subpriority_base(self.object_elevation(owner).map_or(3, |e| e.previous))
            + Self::walker_subpriority(py,cam_y)
    }

    pub(super) fn field_rustle_rank(&self, r: &GrassRustle, cam_y: i32) -> i32 {
        let rank = Self::elevation_subpriority_base(r.elevation) + Self::rustle_subpriority(r,cam_y);
        // UpdateGrassFieldEffectSubpriority checks active objects in physical
        // object order, including invisible objects and camera objects.
        for owner in self.object_slots.iter().flatten().copied() {
            if !self.object_slot_active(Some(owner)) { continue; }
            let (px,py) = match owner {
                ObjectSlotOwner::Player => (self.actor.px(),self.actor.py()),
                ObjectSlotOwner::Npc(i) => (self.npcs[i].px,self.npcs[i].py),
                ObjectSlotOwner::Camera(i) => self.camera_events[i].position,
            };
            let (px,py) = (
                firered_data::platform::round_f32_i32(px),
                firered_data::platform::round_f32_i32(py),
            );
            let h = i32::from(self.shadow_graphics_info(owner).height);
            let centre_y = py + 16 - h / 2;
            let lyhi = centre_y - h / 2;
            let ylo = r.ty * MT + MT;
            let yhi = ylo - h / 2;
            let walker = self.object_subpriority(owner,py,cam_y);
            if r.tx * MT < px + 8 && r.tx * MT + MT > px + 8
                && (lyhi < yhi || lyhi < ylo) && centre_y > yhi && rank <= walker {
                return (walker + 2) & 255;
            }
        }
        rank & 255
    }

    #[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
    pub(super) fn fill_field_sprite_order(
        &self,
        cam_y: i32,
        items: &mut Vec<(u8, i32, i32, usize, FieldSprite)>,
    ) {
        items.clear();
        let py = firered_data::platform::round_f32_i32(self.actor.py()) + i32::from(self.player_sprite_y_offset);
        items.push((
            self.object_priority(ObjectSlotOwner::Player),
            self.object_subpriority(ObjectSlotOwner::Player, py, cam_y),
            py + self.player_jump_z - MT - cam_y,
            match self.object_sprite_id(ObjectSlotOwner::Player) {
                Some(id) => usize::from(id),
                None => 64,
            },
            FieldSprite::Player,
        ));
        for (i, npc) in self.npcs.iter().enumerate() {
            if !npc.active || npc.hidden {
                continue;
            }
            let owner = ObjectSlotOwner::Npc(i);
            let ny = firered_data::platform::round_f32_i32(npc.py);
            let h = i32::from(self.shadow_graphics_info(owner).height);
            items.push((
                self.object_priority(owner),
                self.object_subpriority(owner, ny, cam_y),
                ny + 16 - h + npc.jump_z - cam_y,
                match self.object_sprite_id(owner) {
                    Some(id) => usize::from(id),
                    None => 64,
                },
                FieldSprite::Npc(i),
            ));
        }
        for (i, r) in self.grass_rustles.iter().enumerate() {
            items.push((
                2,
                self.field_rustle_rank(r, cam_y),
                r.ty * MT - cam_y,
                usize::from(r.sprite_id),
                FieldSprite::Rustle(i),
            ));
        }
        for (i, d) in self.dust.iter().enumerate() {
            let top = d.ty * MT + d.impact.geometry().1 - cam_y;
            items.push((
                d.priority,
                Self::elevation_subpriority_base(d.elevation)
                    + Self::subpriority_row_term(top, -d.impact.geometry().3 / 2),
                top,
                usize::from(d.sprite_id),
                FieldSprite::Dust(i),
            ));
        }
        for (i, &s) in self.ground_sprites.sprites.iter().enumerate() {
            let (_, top, _, _) = self.ground_sprite_geometry(s);
            items.push((
                s.priority,
                self.ground_sprite_rank(s, cam_y),
                top - cam_y,
                usize::from(s.sprite_id),
                FieldSprite::Ground(i),
            ));
        }
        for (i, shadow) in self.field_shadows.iter().enumerate() {
            let (_, height, _) = firered_data::field_shadows::mask(shadow.info.size);
            items.push((
                shadow.priority,
                0x94,
                shadow.position.1 - height as i32 / 2 - cam_y,
                usize::from(shadow.sprite_id),
                FieldSprite::Shadow(i),
            ));
        }
        for (i, s) in self.ss_anne_sprites.iter().enumerate() {
            items.push((
                s.priority(),
                s.subpriority(),
                s.bounds().1,
                usize::from(s.sprite_id),
                FieldSprite::SsAnne(i),
            ));
        }
        if let Some(flow) = &self.fly_flow {
            if let Some(bird) = &flow.visible_bird {
                items.push((
                    1,
                    1,
                    i32::from(bird.y + bird.y2) - if bird.affine.is_some() { 64 } else { 32 },
                    usize::from(match flow.bird_sprite_id {
                        Some(id) => id,
                        None => 64,
                    }),
                    FieldSprite::FlyBird,
                ));
            }
        }
        // Stable, zero-heap, zero-closure insertion sort (typically 1..14 items):
        let len = items.len();
        for i in 1..len {
            let cur = items[i];
            let cy = cur.2 & 255;
            let cur_neg_y = -(if cy >= 160 { cy - 256 } else { cy });
            let cur_key = (cur.0, cur.1 & 255, cur_neg_y, cur.3);
            let mut j = i;
            while j > 0 {
                let prev = items[j - 1];
                let py2 = prev.2 & 255;
                let prev_neg_y = -(if py2 >= 160 { py2 - 256 } else { py2 });
                let prev_key = (prev.0, prev.1 & 255, prev_neg_y, prev.3);
                if prev_key <= cur_key {
                    break;
                }
                items[j] = prev;
                j -= 1;
            }
            items[j] = cur;
        }
    }

    pub(super) fn field_sprite_order(&self, cam_y: i32) -> Vec<FieldSprite> {
        let mut items = Vec::with_capacity(16);
        self.fill_field_sprite_order(cam_y, &mut items);
        items.into_iter().map(|(_, _, _, _, s)| s).collect()
    }

}
