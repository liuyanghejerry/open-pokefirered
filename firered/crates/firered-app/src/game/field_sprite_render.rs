use super::*;

impl FireRedGame {
    /// The tall grass rustle (`FldEff_TallGrass`, M995): a 16x16 picture (2x2
    /// tiles) covering the tile the object event is stepping into, in the
    /// shared `gFieldEffectObjectPalette1`. `FldEff_TallGrass` places the
    /// sprite with `SetSpritePosToOffsetMapCoords(&x, &y, 8, 8)`, whose `x`/`y`
    /// are the sprite's *centre* — the OAM pass then subtracts the 16x16
    /// picture's own `centerToCornerVec` of (-8, -8), so the drawn box lands
    /// exactly on the tile (ROM-measured: the sprite's OAM entry is the tile's
    /// top-left, docs/regression-m995 §1).
    ///
    /// `sAnim_TallGrass` runs `FRAME(1,10) FRAME(2,10) FRAME(3,10) FRAME(4,10)
    /// FRAME(0,10)`, so the sheet's frames are shown in that order, ten frames
    /// each — and the spawn variant starts four commands in, i.e. on picture 0.
    ///
    /// Which side of the walkers a rustle lands on is not this function's
    /// business any more (M1004): the caller ranks every rustle with
    /// [`FireRedGame::rustle_rank`] and draws the whole field's sprites in the
    /// ROM's own order ([`FireRedGame::field_sprite_order`]).
    ///
    /// `cam_x`/`cam_y` are the work layer's camera: the rustles are drawn at the
    /// same integer offset as the objects they rank against, and the rank
    /// comparison is camera-independent anyway ([`Self::subpriority_row_term`]),
    /// so each sprite is ranked where it is drawn.
    pub(super) fn draw_rustle(&self, fb: &mut FrameBuffer, r: &GrassRustle, cam_x: i32, cam_y: i32) {
        let art = firered_data::field_art::grass();
        let (gfx,pal) = (art.pixels,art.palette);
        let base = Self::grass_rustle_picture(r) * GRASS_RUSTLE_FRAME_BYTES;
        let x0 = r.tx * MT - cam_x;
        let y0 = r.ty * MT - cam_y;
        for gy in 0..16i32 {
            let py = y0 + gy;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for gx in 0..16i32 {
                let px = x0 + gx;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                let o = base + (gy as usize * 16 + gx as usize) / 2;
                if o >= gfx.len() {
                    break;
                }
                let b = gfx[o];
                let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue;
                }
                let c = pal[v as usize];
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }
    }

    /// Pass 2 of the field: every sprite of the objects' own pass — the
    /// walkers, the tall grass rustles and the push's dust — in the ROM's
    /// [`FireRedGame::field_sprite_order`].
    ///
    /// `field_sprite_order` hands them over **front to back** (OAM entry 0
    /// first), and the port has no OAM hardware to resolve that order itself:
    /// it paints, so the pass walks the list backwards (back to front) and lets
    /// each sprite overwrite the ones behind it.
    ///
    /// The player's own sprite is skipped while a door warp hides him
    /// (`player_hidden`), exactly as before.
    pub(super) fn draw_field_sprites(&self, fb:&mut FrameBuffer,cam_x:i32,cam_y:i32) {
        self.draw_field_sprites_with_priorities(fb,cam_x,cam_y,None);
    }

    // Screen-clipped bounds of every pixel a field sprite can write. Player
    // animations can include a separate surf blob or field-move picture, so
    // retain the full viewport for that compound sprite.
    /// Native Sprite.x/y are centred on the 16px anchor tile; compound
    /// OAM pieces use their own signed offsets, not the image PNG geometry.
    pub(super) fn npc_subsprite_geometry(&self,i:usize)->Option<(&'static [firered_data::object_subsprites::Part],i32,i32)> {
        let npc=&self.npcs[i];let id=npc.graphics_id?;
        if self.object_subsprite_mode(ObjectSlotOwner::Npc(i))==0 {return None;}
        let table=self.object_slot_for(ObjectSlotOwner::Npc(i))
            .map_or(0,|slot|self.object_subsprite_tables[slot]);
        let parts=firered_data::object_subsprites::ObjectSubsprites::shared().parts(id,&self.vars,table)?;
        let (_,height)=firered_data::object_graphics::ObjectGraphics::shared().dimensions(id,&self.vars);
        let rx = firered_data::platform::round_f32_i32(npc.px) + i32::from(npc.sprite_x2);
        let ry = firered_data::platform::round_f32_i32(npc.py) + npc.jump_z;
        Some((parts, rx + 8, ry + 16 - i32::from(height) / 2))
    }

    pub(super) fn npc_primary_geometry(&self,i:usize)->Option<(firered_data::object_subsprites::Part,i32,i32)> {
        let npc=&self.npcs[i];let id=npc.graphics_id?;
        let part=firered_data::object_subsprites::ObjectSubsprites::shared().primary(id,&self.vars);
        let (_,height)=firered_data::object_graphics::ObjectGraphics::shared().dimensions(id,&self.vars);
        let rx = firered_data::platform::round_f32_i32(npc.px) + i32::from(npc.sprite_x2);
        let ry = firered_data::platform::round_f32_i32(npc.py) + npc.jump_z;
        Some((part, rx + 8, ry + 16 - i32::from(height) / 2))
    }

    #[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
    pub(super) fn field_sprite_unclamped_rect(&self, sprite:FieldSprite, cam_x:i32, cam_y:i32)->(i32,i32,i32,i32) {
        match sprite {
            FieldSprite::Player => {
                let fly_visible = match &self.fly_flow {
                    Some(f) => f.visible_player.is_some(),
                    None => false,
                };
                let show_mon_toss = match &self.show_mon {
                    Some(e) => e.toss > 0,
                    None => false,
                };
                if self.player_riding
                    || self.surf_blob.is_some()
                    || fly_visible
                    || show_mon_toss
                {
                    (0, 0, SCREEN_W, SCREEN_H)
                } else if match self.object_slot_for(ObjectSlotOwner::Player) {
                    Some(s) => self.object_sprite_offscreen[s],
                    None => false,
                }
                {
                    (0, 0, 0, 0)
                } else {
                    let id = self.player_graphics_id();
                    let (picture, _) = self.player_frame();
                    if let Some(sheet) = firered_data::object_pictures::ObjectPictures::shared()
                        .get(id, &self.vars, picture as u16)
                    {
                        let (fw, fh) = sheet.frame_size();
                        let half_mt = (MT - fw as i32) / 2;
                        let dx = half_mt
                            + i32::from(
                                self.quest_log_field.sprite_offset.0 + self.player_fishing_offset.0,
                            );
                        let dy = self.player_jump_z
                            + i32::from(self.player_sprite_y_offset)
                            + i32::from(
                                self.quest_log_field.sprite_offset.1 + self.player_fishing_offset.1,
                            );
                        let sx = firered_data::platform::round_f32_i32(self.actor.px()) + dx - cam_x + half_mt;
                        let sy = firered_data::platform::round_f32_i32(self.actor.py()) + dy - cam_y - sheet.lift();
                        (sx, sy, fw as i32, fh as i32)
                    } else {
                        (0, 0, 0, 0)
                    }
                }
            }
            FieldSprite::FlyBird => match &self.fly_flow {
                Some(f) => match &f.visible_bird {
                    Some(b) => {
                        let radius = if b.affine.is_some() { 64 } else { 32 };
                        (i32::from(b.x + b.x2) - radius, i32::from(b.y + b.y2) - radius, radius * 2, radius * 2)
                    }
                    None => (0, 0, 0, 0),
                },
                None => (0, 0, 0, 0),
            },
            FieldSprite::SsAnne(i) => self.ss_anne_sprites[i].bounds(),
            FieldSprite::Npc(i) => {
                let n=&self.npcs[i];
                if let Some(sheet)=self.custom_npc_sheet(n) {
                    let (w,h)=sheet.frame_size();
                    (firered_data::platform::round_f32_i32(n.px + f32::from(n.sprite_x2)) - cam_x,
                        firered_data::platform::round_f32_i32(n.py + n.jump_z as f32) - cam_y - sheet.lift(), w as i32, h as i32)
                } else if n.script=="BirthIsland_Exterior_EventScript_Triangle" {
                    (n.px as i32-8-cam_x,n.py as i32-16-cam_y,32,32)
                } else if let Some((parts,bx,by))=self.npc_subsprite_geometry(i) {
                    let mut min_x=i32::MAX;let mut min_y=i32::MAX;let mut max_x=i32::MIN;let mut max_y=i32::MIN;
                    for part in parts {let (x,y)=part.offset(n.animation.h_flip,n.animation.v_flip);
                        min_x=min_x.min(bx+x);min_y=min_y.min(by+y);
                        max_x=max_x.max(bx+x+i32::from(part.width));max_y=max_y.max(by+y+i32::from(part.height));}
                    (min_x-cam_x,min_y-cam_y,max_x-min_x,max_y-min_y)
                } else if let Some(id)=n.graphics_id {
                    if firered_data::object_pictures::ObjectPictures::shared().get(id,&self.vars,u16::from(n.animation.image)).is_some() {
                        let (part,bx,by)=self.npc_primary_geometry(i).unwrap();
                        let (dx,dy)=(i32::from(part.x),i32::from(part.y));
                        // Primary OAM keeps its parent corner; flips mirror
                        // its pixels, not its rectangle around the parent.
                        (bx+dx-cam_x,by+dy-cam_y,i32::from(part.width),i32::from(part.height))
                    }else{(0,0,0,0)}
                } else {
                    let mut found = None;
                    for (name, sheet) in &self.sprites {
                        if *name == n.sprite_name {
                            found = Some(sheet);
                            break;
                        }
                    }
                    if let Some(sheet) = found {
                        let (w,h)=sheet.frame_size();
                        (firered_data::platform::round_f32_i32(n.px + f32::from(n.sprite_x2)) - cam_x, firered_data::platform::round_f32_i32(n.py + n.jump_z as f32) - cam_y - sheet.lift(), w as i32, h as i32)
                    } else {(0,0,0,0)}
                }
            }
            FieldSprite::Rustle(i) => {let r=&self.grass_rustles[i];(r.tx*MT-cam_x,r.ty*MT-cam_y,16,16)}
            FieldSprite::Dust(i) => {let d=&self.dust[i];
                let (x,y,w,h)=d.impact.geometry();(d.tx*MT+x-cam_x,d.ty*MT+y-cam_y,w,h)}
            FieldSprite::Ground(i) => {let (x,y,w,h)=self.ground_sprite_geometry(self.ground_sprites.sprites[i]);(x-cam_x,y-cam_y,w,h)}
            FieldSprite::Shadow(i) => {let s=&self.field_shadows[i];let (w,h,_)=firered_data::field_shadows::mask(s.info.size);
                (s.position.0-w as i32/2-cam_x,s.position.1-h as i32/2-cam_y,w as i32,h as i32)}
        }
    }

    pub(super) fn field_sprite_draw_bounds(&self, sprite:FieldSprite, cam_x:i32, cam_y:i32)->(u32,u32,u32,u32) {
        let (x,y,w,h)=self.field_sprite_unclamped_rect(sprite, cam_x, cam_y);
        (x.clamp(0,SCREEN_W) as u32,y.clamp(0,SCREEN_H) as u32,
            (x+w).clamp(0,SCREEN_W) as u32,(y+h).clamp(0,SCREEN_H) as u32)
    }

    pub(super) fn draw_field_sprites_with_priorities(&self, fb:&mut FrameBuffer,cam_x:i32,cam_y:i32,priorities:Option<&mut [u8]>) {
        self.draw_field_sprite_regions_with_layer(fb,cam_x,cam_y,priorities,true,None,None);
    }

    pub(super) fn draw_field_sprites_with_priorities_and_layer(
        &self,
        fb: &mut FrameBuffer,
        cam_x: i32,
        cam_y: i32,
        priorities: Option<&mut [u8]>,
        scratch_layer: Option<&mut FrameBuffer>,
        sprite_order_scratch: Option<&mut Vec<(u8, i32, i32, usize, FieldSprite)>>,
    ) {
        self.draw_field_sprite_regions_with_layer(
            fb,
            cam_x,
            cam_y,
            priorities,
            true,
            scratch_layer,
            sprite_order_scratch,
        );
    }

    pub(super) fn draw_field_sprite_regions(&self, fb:&mut FrameBuffer,cam_x:i32,cam_y:i32,priorities:Option<&mut [u8]>,bounded:bool) {
        self.draw_field_sprite_regions_with_layer(fb,cam_x,cam_y,priorities,bounded,None,None);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_field_sprite_regions_with_layer(
        &self,
        fb: &mut FrameBuffer,
        cam_x: i32,
        cam_y: i32,
        mut priorities: Option<&mut [u8]>,
        bounded: bool,
        provided_layer: Option<&mut FrameBuffer>,
        sprite_order_scratch: Option<&mut Vec<(u8, i32, i32, usize, FieldSprite)>>,
    ) {
        let cam_y_rank = cam_y;
        let player_hidden = self.player_script_hidden || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
        // Reuse one transparent OBJ layer for the duration of this draw.
        let gamma=self.field_gamma_index();
        let need_layer = gamma != 0
            || self.quest_log_playback.is_some()
            || self.sweet_scent.is_some()
            || priorities.is_some();
        #[cfg(target_os = "none")]
        if provided_layer.is_none() && priorities.is_none() {
            let mut local_order = Vec::new();
            let order_buf = sprite_order_scratch.unwrap_or(&mut local_order);
            self.fill_field_sprite_order(cam_y_rank, order_buf);
            let mut max_bw = 0u32;
            let mut max_bh = 0u32;
            if need_layer {
                for &(_, _, _, _, sprite) in order_buf.iter() {
                    if matches!(sprite, FieldSprite::SsAnne(_) | FieldSprite::FlyBird) {
                        continue;
                    }
                    let excluded = match sprite {
                        FieldSprite::Player => true,
                        FieldSprite::Npc(i) => {
                            let graphics = firered_data::object_graphics::ObjectGraphics::shared();
                            let id = self.npcs[i].graphics_id.unwrap_or_else(|| {
                                graphics
                                    .num(&format!(
                                        "OBJ_EVENT_GFX_{}",
                                        self.npcs[i].sprite_name.to_uppercase()
                                    ))
                                    .unwrap_or(16)
                            });
                            graphics.palette_slot(id, &self.vars) == 0
                        }
                        _ => false,
                    };
                    let tinted = self.sweet_scent.is_some() && !excluded;
                    let gamma_type = self.field_sprite_gamma(sprite);
                    let weather_tinted =
                        gamma != 0 && gamma_type == crate::field_weather::GammaType::Normal;
                    if tinted || weather_tinted || self.quest_log_playback.is_some() {
                        let (x0, y0, x1, y1) = if bounded {
                            self.field_sprite_draw_bounds(sprite, cam_x, cam_y)
                        } else {
                            (0, 0, SCREEN_W as u32, SCREEN_H as u32)
                        };
                        let bw = x1.saturating_sub(x0);
                        let bh = y1.saturating_sub(y0);
                        if bw > 0 && bh > 0 && bw <= 64 && bh <= 64 {
                            max_bw = max_bw.max(bw);
                            max_bh = max_bh.max(bh);
                        }
                    }
                }
            }
            let mut mini_canvas = (max_bw > 0 && max_bh > 0).then(|| {
                FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(max_bw, max_bh),
                    Rgba::new(0, 0, 0, 0),
                )
            });
            for &(_, _, _, _, sprite) in order_buf.iter().rev() {
                let excluded = match sprite {
                    FieldSprite::Player => true,
                    FieldSprite::Npc(i) => {
                        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
                        let id = self.npcs[i].graphics_id.unwrap_or_else(|| {
                            graphics
                                .num(&format!(
                                    "OBJ_EVENT_GFX_{}",
                                    self.npcs[i].sprite_name.to_uppercase()
                                ))
                                .unwrap_or(16)
                        });
                        graphics.palette_slot(id, &self.vars) == 0
                    }
                    _ => false,
                };
                let tinted = self.sweet_scent.is_some() && !excluded;
                let gamma_type = self.field_sprite_gamma(sprite);
                let weather_tinted =
                    gamma != 0 && gamma_type == crate::field_weather::GammaType::Normal;
                let scratch = tinted || weather_tinted || self.quest_log_playback.is_some();
                let (x0, y0, x1, y1) = if bounded {
                    self.field_sprite_draw_bounds(sprite, cam_x, cam_y)
                } else {
                    (0, 0, SCREEN_W as u32, SCREEN_H as u32)
                };
                let bw = x1.saturating_sub(x0);
                let bh = y1.saturating_sub(y0);
                let can_mini = scratch
                    && bw > 0
                    && bh > 0
                    && bw <= 64
                    && bh <= 64
                    && !matches!(sprite, FieldSprite::SsAnne(_) | FieldSprite::FlyBird);
                if can_mini {
                    let canvas = mini_canvas.as_mut().unwrap();
                    canvas.fill_rect(0, 0, bw, bh, Rgba::new(0, 0, 0, 0));
                    let lcx = cam_x + x0 as i32;
                    let lcy = cam_y + y0 as i32;
                    match sprite {
                        FieldSprite::Player => {
                            if !player_hidden {
                                self.draw_player(canvas, lcx, lcy);
                            }
                        }
                        FieldSprite::Npc(i) => self.draw_npc(canvas, i, lcx, lcy),
                        FieldSprite::Rustle(i) => {
                            if let Some(r) = self.grass_rustles.get(i) {
                                self.draw_rustle(canvas, r, lcx, lcy);
                            }
                        }
                        FieldSprite::Dust(i) => {
                            if let Some(d) = self.dust.get(i) {
                                self.draw_dust(canvas, d, lcx, lcy);
                            }
                        }
                        FieldSprite::Ground(i) => {
                            self.draw_ground_sprite(canvas, self.ground_sprites.sprites[i], lcx, lcy)
                        }
                        FieldSprite::Shadow(i) => {
                            self.draw_field_shadow(canvas, &self.field_shadows[i], lcx, lcy)
                        }
                        FieldSprite::SsAnne(_) | FieldSprite::FlyBird => {}
                    }
                    let ql_bank = self.quest_log_playback.as_ref().map(|_| {
                        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
                        match sprite {
                            FieldSprite::Player => {
                                graphics.palette_slot(self.player_graphics_id(), &self.vars)
                            }
                            FieldSprite::Npc(i) => {
                                graphics.palette_slot(self.npcs[i].graphics_id.unwrap_or(16), &self.vars)
                            }
                            FieldSprite::Shadow(_) | FieldSprite::FlyBird => 0,
                            FieldSprite::Ground(i) => {
                                self.ground_sprite_palette(self.ground_sprites.sprites[i])
                            }
                            FieldSprite::SsAnne(_) => 10,
                            FieldSprite::Dust(_) | FieldSprite::Rustle(_) => 13,
                        }
                    });
                    for ly in 0..bh {
                        let c_row = ly as usize * max_bw as usize;
                        let fb_row = (y0 + ly) as usize * fb.width as usize;
                        for lx in 0..bw {
                            let ci = (c_row + lx as usize) * 4;
                            let src = &canvas.data[ci..ci + 4];
                            if src[3] != 0 {
                                let c = Rgba::new(src[0], src[1], src[2], src[3]);
                                let c = if let Some(bank) = ql_bank {
                                    self.quest_log_gamma_color(
                                        self.quest_log_palette_color(
                                            c,
                                            256 + usize::from(bank) * 16 + 1,
                                        ),
                                        gamma_type,
                                        gamma,
                                    )
                                } else {
                                    crate::field_weather::colour(c, gamma_type, gamma)
                                };
                                let out_c = if tinted {
                                    self.sweet_scent_colour(c, true)
                                } else {
                                    c
                                };
                                let fi = (fb_row + (x0 + lx) as usize) * 4;
                                fb.data[fi..fi + 4]
                                    .copy_from_slice(&[out_c.r, out_c.g, out_c.b, out_c.a]);
                            }
                        }
                    }
                } else {
                    match sprite {
                        FieldSprite::Player => {
                            if !player_hidden {
                                self.draw_player(fb, cam_x, cam_y);
                            }
                        }
                        FieldSprite::Npc(i) => self.draw_npc(fb, i, cam_x, cam_y),
                        FieldSprite::Rustle(i) => {
                            if let Some(r) = self.grass_rustles.get(i) {
                                self.draw_rustle(fb, r, cam_x, cam_y);
                            }
                        }
                        FieldSprite::Dust(i) => {
                            if let Some(d) = self.dust.get(i) {
                                self.draw_dust(fb, d, cam_x, cam_y);
                            }
                        }
                        FieldSprite::Ground(i) => {
                            self.draw_ground_sprite(fb, self.ground_sprites.sprites[i], cam_x, cam_y)
                        }
                        FieldSprite::Shadow(i) => {
                            self.draw_field_shadow(fb, &self.field_shadows[i], cam_x, cam_y)
                        }
                        FieldSprite::SsAnne(i) => self.draw_ss_anne_sprite(fb, i),
                        FieldSprite::FlyBird => {
                            if let Some(bird) =
                                self.fly_flow.as_ref().and_then(|f| f.visible_bird.as_ref())
                            {
                                bird.draw(fb);
                            }
                        }
                    }
                }
            }
            return;
        }
        let mut fallback_layer = if need_layer && provided_layer.is_none() {
            Some(Self::transparent_field_layer())
        } else {
            None
        };
        let mut layer: Option<&mut FrameBuffer> = if need_layer {
            Some(
                provided_layer
                    .or_else(|| fallback_layer.as_mut())
                    .expect("layer allocated when needed"),
            )
        } else {
            None
        };
        let mut local_order = Vec::new();
        let order_buf = sprite_order_scratch.unwrap_or(&mut local_order);
        self.fill_field_sprite_order(cam_y_rank, order_buf);
        let mut previous_bounds=(0u32,0u32,0u32,0u32);
        for &(_, _, _, _, sprite) in order_buf.iter().rev() {
            // Fade the selected OBJ palettes before compositing. Keeping the
            // player's palette out of this layer preserves real occlusion;
            // repainting the player after a whole-screen fade would not.
            let excluded=match sprite {
                FieldSprite::Player => true,
                FieldSprite::Npc(i) => {
                    let graphics=firered_data::object_graphics::ObjectGraphics::shared();
                    let id=self.npcs[i].graphics_id.unwrap_or_else(||graphics.num(&format!("OBJ_EVENT_GFX_{}",self.npcs[i].sprite_name.to_uppercase())).unwrap_or(16));
                    graphics.palette_slot(id,&self.vars)==0
                }
                _ => false,
            };
            let tinted=self.sweet_scent.is_some() && !excluded;
            let gamma_type=self.field_sprite_gamma(sprite);
            let weather_tinted=gamma!=0 && gamma_type==crate::field_weather::GammaType::Normal;
            let scratch=tinted || weather_tinted || self.quest_log_playback.is_some() || priorities.is_some();
            let bounds=if bounded {self.field_sprite_draw_bounds(sprite,cam_x,cam_y)}else{(0,0,SCREEN_W as u32,SCREEN_H as u32)};
            let target=if scratch {
                let target=layer.as_deref_mut().unwrap();
                let (x0,y0,x1,y1)=previous_bounds;
                target.fill_rect(x0,y0,x1-x0,y1-y0,Rgba::new(0,0,0,0));
                previous_bounds=bounds;
                target
            } else { &mut *fb };
            match sprite {
                FieldSprite::Player => {
                    if !player_hidden {
                        self.draw_player(target, cam_x, cam_y);
                    }
                }
                FieldSprite::Npc(i) => self.draw_npc(target, i, cam_x, cam_y),
                FieldSprite::Rustle(i) => {
                    if let Some(r) = self.grass_rustles.get(i) {
                        self.draw_rustle(target, r, cam_x, cam_y);
                    }
                }
                FieldSprite::Dust(i) => {
                    if let Some(d) = self.dust.get(i) { self.draw_dust(target, d, cam_x, cam_y); }
                }
                FieldSprite::Ground(i) => self.draw_ground_sprite(target,self.ground_sprites.sprites[i],cam_x,cam_y),
                FieldSprite::Shadow(i) => self.draw_field_shadow(target, &self.field_shadows[i], cam_x, cam_y),
                FieldSprite::SsAnne(i) => self.draw_ss_anne_sprite(target, i),
                FieldSprite::FlyBird => {if let Some(bird)=self.fly_flow.as_ref().and_then(|f|f.visible_bird.as_ref()) {bird.draw(target);}}
            }
            if scratch {
                let priority=match sprite {
                    FieldSprite::Player=>self.object_priority(ObjectSlotOwner::Player),
                    FieldSprite::Npc(i)=>self.object_priority(ObjectSlotOwner::Npc(i)),
                    FieldSprite::Rustle(_)=>2,
                    FieldSprite::FlyBird=>1,
                    FieldSprite::Dust(i)=>self.dust[i].priority,
                    FieldSprite::Shadow(i)=>self.field_shadows[i].priority,
                    FieldSprite::Ground(i)=>self.ground_sprites.sprites[i].priority,
                    FieldSprite::SsAnne(i)=>self.ss_anne_sprites[i].priority(),
                };
                let ql_bank = self.quest_log_playback.as_ref().map(|_| {
                    let graphics=firered_data::object_graphics::ObjectGraphics::shared();
                    match sprite {
                        FieldSprite::Player=>graphics.palette_slot(self.player_graphics_id(),&self.vars),
                        FieldSprite::Npc(i)=>graphics.palette_slot(self.npcs[i].graphics_id.unwrap_or(16),&self.vars),
                        FieldSprite::Shadow(_)|FieldSprite::FlyBird=>0,
                        FieldSprite::Ground(i)=>self.ground_sprite_palette(self.ground_sprites.sprites[i]),
                        FieldSprite::SsAnne(_)=>10,
                        FieldSprite::Dust(_)|FieldSprite::Rustle(_)=>13,
                    }
                });
                let npc_subsprite = if priorities.is_some() {
                    if let FieldSprite::Npc(i) = sprite {
                        self.npc_subsprite_geometry(i).map(|(parts, bx, by)| {
                            (
                                parts,
                                bx,
                                by,
                                self.npcs[i].animation.h_flip,
                                self.npcs[i].animation.v_flip,
                                self.object_subsprite_mode(ObjectSlotOwner::Npc(i)),
                            )
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };
                let base_child_priority = if priorities.is_some()
                    && matches!(sprite, FieldSprite::Player)
                    && !self.player_riding
                    && !self.show_mon.as_ref().is_some_and(|e| e.toss > 0)
                    && self.object_subsprite_mode(ObjectSlotOwner::Player) != 0
                {
                    let mode = self.object_subsprite_mode(ObjectSlotOwner::Player);
                    let table = self
                        .object_slot_for(ObjectSlotOwner::Player)
                        .map_or(0, |s| self.object_subsprite_tables[s]);
                    firered_data::object_subsprites::ObjectSubsprites::shared()
                        .parts(self.player_graphics_id(), &self.vars, table)
                        .and_then(|p| p.first())
                        .map_or(priority, |p| {
                            firered_data::object_subsprites::ObjectSubsprites::child_priority(
                                mode,
                                priority,
                                p.priority,
                            )
                        })
                } else {
                    priority
                };
                let layer=layer.as_deref().unwrap();
                let (x0,y0,x1,y1)=bounds;
                for y in y0..y1 {
                    let row_idx = y as usize * SCREEN_W as usize;
                    for x in x0..x1 {
                        let px_idx = row_idx + x as usize;
                        let src = &layer.data[px_idx * 4..px_idx * 4 + 4];
                        if src[3] != 0 {
                            let c = Rgba::new(src[0], src[1], src[2], src[3]);
                            let c = if let Some(bank) = ql_bank {
                                self.quest_log_gamma_color(
                                    self.quest_log_palette_color(c, 256 + usize::from(bank) * 16 + 1),
                                    gamma_type,
                                    gamma,
                                )
                            } else {
                                crate::field_weather::colour(c, gamma_type, gamma)
                            };
                            let out_c = if tinted { self.sweet_scent_colour(c, true) } else { c };
                            let fb_idx = (y as usize * fb.width as usize + x as usize) * 4;
                            fb.data[fb_idx..fb_idx + 4]
                                .copy_from_slice(&[out_c.r, out_c.g, out_c.b, out_c.a]);
                            if let Some(p) = priorities.as_deref_mut() {
                                let child_priority = if let Some((parts, bx, by, h_flip, v_flip, mode)) =
                                    npc_subsprite
                                {
                                    parts
                                        .iter()
                                        .find_map(|part| {
                                            let (dx, dy) = part.offset(h_flip, v_flip);
                                            let px = x as i32 + cam_x - bx - dx;
                                            let py = y as i32 + cam_y - by - dy;
                                            (px >= 0
                                                && py >= 0
                                                && px < i32::from(part.width)
                                                && py < i32::from(part.height))
                                            .then_some(
                                                firered_data::object_subsprites::ObjectSubsprites::child_priority(
                                                    mode,
                                                    priority,
                                                    part.priority,
                                                ),
                                            )
                                        })
                                        .unwrap_or(priority)
                                } else {
                                    base_child_priority
                                };
                                p[px_idx] = child_priority;
                            }
                        }
                    }
                }
            }
        }
        if let Some(layer) = layer.as_deref_mut() {
            let (x0, y0, x1, y1) = previous_bounds;
            layer.fill_rect(x0, y0, x1 - x0, y1 - y0, Rgba::new(0, 0, 0, 0));
        }
    }

    pub(super) fn draw_field_shadow(&self, fb: &mut FrameBuffer, shadow: &FieldShadow, cam_x: i32, cam_y: i32) {
        let (width, height, mask) = firered_data::field_shadows::mask(shadow.info.size);
        let x0 = shadow.position.0 - width as i32 / 2 - cam_x;
        let y0 = shadow.position.1 - height as i32 / 2 - cam_y;
        for y in 0..height { for x in 0..width {
            let at = y * width + x;
            let pixel = if at % 2 == 0 { mask[at / 2] >> 4 } else { mask[at / 2] & 15 };
            let (px, py) = (x0 + x as i32, y0 + y as i32);
            if pixel != 0 && px >= 0 && py >= 0 && px < SCREEN_W && py < SCREEN_H {
                fb.set_pixel(px as u32, py as u32, Rgba::BLACK);
            }
        }}
    }

    pub(super) fn draw_player(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32) {
        if let Some((x,y))=self.fly_flow.as_ref().and_then(|f|f.visible_player) {
            let (picture,flip)=self.player_frame();
            if let Some(sheet)=firered_data::object_pictures::ObjectPictures::shared().get(self.player_graphics_id(),&self.vars,picture as u16) {
                let (_,h)=sheet.frame_size();
                self.draw_actor_flips(fb,sheet,0,flip,self.player_animation.v_flip,
                    (i32::from(x)+cam_x-8) as f32,
                    (i32::from(y)+cam_y-h as i32/2+sheet.lift()) as f32,cam_x,cam_y);
            }
            return;
        }
        let offscreen=self.object_slot_for(ObjectSlotOwner::Player).is_some_and(|s|self.object_sprite_offscreen[s]);
        // The surfer (`PLAYER_AVATAR_GFX_RIDE`, M849): the riding pictures
        // (east is west flipped — the hop's own `ANIM_GET_ON_OFF_POKEMON_*`
        // pictures are the same three) and the blob drawn underneath first
        // (`FLDEFF_SURF_BLOB`, its sprite priority is the player's).
        if self.player_riding && (self.player_vs_seeker_graphics.is_some() || self.player_fishing_graphics.is_some()) {
            if let Some(blob) = self.surf_blob.as_ref() { self.draw_surf_blob(fb, cam_x, cam_y, blob); }
        }
        if self.player_riding && self.player_vs_seeker_graphics.is_none() && self.player_fishing_graphics.is_none() {
            let bob = self.surf_blob_bob();
            if let Some(blob) = self.surf_blob.as_ref() {
                self.draw_surf_blob(fb, cam_x, cam_y, blob);
            }
            if offscreen {return;} // Surf blob is an independent Sprite.
            let (image,hflip)=self.ride_frames();
            if let Some(sheet)=firered_data::object_pictures::ObjectPictures::shared()
                .get(self.player_graphics_id(),&self.vars,image as u16) {
                let (width,_)=sheet.frame_size();
                self.draw_actor_flips(fb,sheet,0,hflip,self.player_animation.v_flip,
                    self.actor.px()+(MT as f32-width as f32)/2.0,
                    self.actor.py()+(self.player_jump_z+bob+i32::from(self.player_sprite_y_offset)) as f32,cam_x,cam_y);
            }
            return;
        }
        if offscreen {return;}
        // The toss (`MOVEMENT_ACTION_START_ANIM_IN_DIRECTION` over
        // `sAnim_FieldMove`, M814). It is the show-mon beat that draws it:
        // `UseSurfEffect_2`'s own 24 frames run *before* that beat, and the
        // beat's replay of the picture lands on the ROM's toss within a frame
        // (measured: the port's toss on +54, the ROM's on +53), so the surf
        // effect's step 1 must not draw a second one.
        if let Some(e) = self.show_mon.as_ref().filter(|e| e.toss > 0) {
            self.draw_field_move_toss(fb, cam_x, cam_y, e.toss);
            return;
        }
        let id=self.player_graphics_id();
        let (picture,hflip)=self.player_frame();
        if let Some(sheet)=firered_data::object_pictures::ObjectPictures::shared().get(id,&self.vars,picture as u16) {
            let (width,_)=sheet.frame_size();
            let bob = if self.player_riding && self.player_fishing_graphics.is_some() { self.surf_blob_bob() } else { 0 };
            self.draw_actor_flips(fb,sheet,0,hflip,self.player_animation.v_flip,
                self.actor.px()+(MT as f32-width as f32)/2.0+f32::from(self.quest_log_field.sprite_offset.0+self.player_fishing_offset.0),self.actor.py()+(self.player_jump_z+bob+i32::from(self.player_sprite_y_offset)+i32::from(self.quest_log_field.sprite_offset.1+self.player_fishing_offset.1)) as f32,cam_x,cam_y);
        }
    }

    /// Bottom-align the NPC frame and center it on its 16px event tile.
    pub(super) fn draw_actor(
        &self,
        fb: &mut FrameBuffer,
        sheet: &SpriteSheet,
        frame: usize,
        hflip: bool,
        wx: f32,
        wy: f32,
        cam_x: i32,
        cam_y: i32,
    ) {
        self.draw_actor_flips(fb, sheet, frame, hflip, false, wx, wy, cam_x, cam_y);
    }

    pub(super) fn draw_actor_flips(&self, fb: &mut FrameBuffer, sheet: &SpriteSheet, frame: usize,
        hflip: bool, vflip: bool, wx: f32, wy: f32, cam_x: i32, cam_y: i32) {
        let (fw, fh) = sheet.frame_size();
        let screen_x = firered_data::platform::round_f32_i32(wx) - cam_x + (MT - fw as i32) / 2;
        let screen_y = firered_data::platform::round_f32_i32(wy) - cam_y - sheet.lift();
        for fy in 0..fh {
            let py = screen_y + fy as i32;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for fx in 0..fw {
                let src_fx = if hflip { fw - 1 - fx } else { fx };
                let c = sheet.pixel(frame, src_fx, if vflip { fh - 1 - fy } else { fy });
                if c.a == 0 {
                    continue;
                }
                let px = screen_x + fx as i32;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    /// The ground-impact dust (`FldEff_Dust`, M810): three 16x8 pictures on an
    /// eight-frame beat, centred 8px right and 12px down from the top-left of the
    /// tile the boulder is leaving (`SetSpritePosToOffsetMapCoords(&x, &y, 8,
    /// 12)`), in the shared `gFieldEffectObjectPalette0`.
    pub(super) fn draw_dust(&self, fb: &mut FrameBuffer, d: &DustPuff, cam_x: i32, cam_y: i32) {
        use firered_data::jump_landing::JumpImpact as K;
        use firered_data::field_effects_gen as G;
        let (gfx,pal)=match d.impact {
            K::Dust=>(G::DUST_GFX,G::DUST_PALETTE),K::TallGrass=>(G::JUMP_TALL_GRASS_GFX,G::TALL_GRASS_PALETTE),
            K::BigSplash=>(G::JUMP_BIG_SPLASH_GFX,G::DUST_PALETTE),K::SmallSplash=>(G::JUMP_SMALL_SPLASH_GFX,G::DUST_PALETTE),
            K::LongGrass=>(G::JUMP_LONG_GRASS_GFX,G::TALL_GRASS_PALETTE),
        };
        let (x,y,width,height)=d.impact.geometry();
        let base=usize::from(d.animation.command())*(width*height/2) as usize;
        let x0=d.tx*MT+x-cam_x;let y0=d.ty*MT+y-cam_y;
        for gy in 0..height {
            let py = y0 + gy;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for gx in 0..width {
                let px = x0 + gx;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                let o = base + (gy as usize * width as usize + gx as usize) / 2;
                if o >= gfx.len() {
                    break;
                }
                let b = gfx[o];
                let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue;
                }
                let c = pal[v as usize];
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }
    }

    /// The field move's "show mon" beat (M814): the streaks layer inside the
    /// ROM's window (BG0, `STREAKS_GFX` + its 10x32 tilemap, scrolled 16px a
    /// frame) and the party member's front picture sliding across it
    /// (`InitFieldMoveMonSprite` puts it at (0x78, 0x50) once it lands).
    pub(super) fn draw_show_mon(&self, fb: &mut FrameBuffer) {
        let Some(e) = self.show_mon.as_ref() else {
            return;
        };
        let config = firered_data::field_animation::settings();
        let (mut left, top, mut right, bottom) = e.window;
        if e.indoor {
            // `SlideIndoorBannerOnscreen`: the banner's own 32px of width are
            // what has slid on so far, from the right edge of the band.
            let shown = e.banner * MT;
            left = (SCREEN_W - shown).max(0);
            right = SCREEN_W - 1;
        }
        // The window masks the field inside its band: the ROM's WIN0 keeps
        // only BG0 (the streaks) and the backdrop, so everything the streaks
        // do not cover reads black there (`Task_ShowMon_Outdoors` clears BG0
        // otherwise; the ROM's own frames are (0,0,0) across the band). Found
        // by the M849 surf comparison, which runs the same beat.
        for y in top.max(0)..=bottom.min(SCREEN_H - 1) {
            for x in left.max(0)..=right.min(SCREEN_W - 1) {
                fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 0, 0));
            }
        }
        if e.open {
            let art = firered_data::field_art::streaks(e.indoor);
            let (gfx,pal) = (art.pixels,art.palette);
            let map = firered_data::field_art::streaks_map(e.indoor);
            // The ROM writes its map at `screenbase + 0x140` (outdoors) or
            // `screenbase + 0x140 + screenbase_indoor` (:2776) — 0x140 bytes =
            // 160 entries = row 5 — so the ten rows land on screen y 0x28-0x77
            // indoors and 0x50-0x9F outdoors. Everything above is the cleared
            // half, transparent. The extractor keeps exactly those 320 entries.
            let art_top = if e.indoor { config.indoor_top } else { config.outdoor_center };
            for y in top.max(0)..=bottom.min(SCREEN_H - 1) {
                let local_y = y - art_top;
                if !(0..80).contains(&local_y) {
                    continue;
                }
                for x in left.max(0)..=right.min(SCREEN_W - 1) {
                    let col = ((x + e.scroll).rem_euclid(32 * 8)) / 8;
                    let entry = (((local_y / 8) * 32 + col) as usize) * 2;
                    if entry + 1 >= map.len() {
                        continue;
                    }
                    let tile_entry = u16::from_le_bytes([map[entry], map[entry + 1]]);
                    let tile = tile_entry as usize & 0x3FF;
                    let fx = ((x + e.scroll).rem_euclid(8)) as usize;
                    let fy = (local_y % 8) as usize;
                    let fx = if tile_entry & 0x400 != 0 {7-fx} else {fx};
                    let fy = if tile_entry & 0x800 != 0 {7-fy} else {fy};
                    let o = tile * 32 + fy * 4 + fx / 2;
                    if o >= gfx.len() {
                        continue;
                    }
                    let b = gfx[o];
                    let v = if fx % 2 == 0 { b >> 4 } else { b & 0xF };
                    if v == 0 {
                        continue; // BG colour 0 is transparent
                    }
                    let c = pal[v as usize];
                    fb.set_pixel(x as u32, y as u32, Rgba::rgb(c[0], c[1], c[2]));
                }
            }
        }
        // The mon (`SpriteCB_FieldMoveMon*`'s sprite->x, screen coordinates):
        // its 64x64 front picture, from the party member's species.
        if let Some(mon) = self.party.get(e.mon) {
            if let Some(art) = self.pokedex.preview_icons_ref().unwrap_or(&self.icons).front_for(
                &mon.species,
                mon.personality,
            ) {
                for py in 0..64i32 {
                    let y = config.mon_y + py;
                    if y < 0 || y >= SCREEN_H {
                        continue;
                    }
                    for px in 0..64i32 {
                        let x = e.mon_x + px;
                        if x < 0 || x >= SCREEN_W {
                            continue;
                        }
                        let o = (py * 64 + px) as usize * 4;
                        if art[o + 3] == 0 {
                            continue;
                        }
                        fb.set_pixel(
                            x as u32,
                            y as u32,
                            Rgba::new(art[o], art[o + 1], art[o + 2], 255),
                        );
                    }
                }
            }
        }
    }

    /// One NPC's field sprite, with the same 16x32 frame layout as the
    /// player's (`draw_actor`). The caller picks the order — see
    /// [`FireRedGame::field_sprite_order`].
    pub(super) fn custom_npc_sheet(&self, npc: &Npc) -> Option<&SpriteSheet> {
        if self.sprites.is_empty() {
            return None;
        }
        let custom = match &self.studio.npc_assets {
            Some(assets) => assets.npc_is_custom(&npc.sprite_name),
            None => firered_data::studio_graphics::has_npc(&npc.sprite_name),
        };
        if !custom { return None; }
        for (name, sheet) in &self.sprites {
            if *name == npc.sprite_name {
                return Some(sheet);
            }
        }
        None
    }

    pub(super) fn draw_npc(&self, fb: &mut FrameBuffer, i: usize, cam_x: i32, cam_y: i32) {
        let npc = &self.npcs[i];
        // Off the field: the map is holding this template back until a
        // scene's `addobject` runs (the reference never built the sprite).
        if !npc.active || npc.hidden || self.object_slot_for(ObjectSlotOwner::Npc(i)).is_some_and(|s|self.object_sprite_invisible[s]) {
            return;
        }
        // Registered pixel art overrides the native picture bank while the
        // native graphics ID continues to own animation and ObjectEvent state.
        if let Some(sheet) = self.custom_npc_sheet(npc) {
            let (frame, hflip) = self.npc_sheet_frame(npc, sheet);
            if frame != usize::MAX {
                self.draw_actor(fb, sheet, frame, hflip, npc.px + f32::from(npc.sprite_x2),
                    npc.py + npc.jump_z as f32, cam_x, cam_y);
            }
            return;
        }
        if npc.script == "BirthIsland_Exterior_EventScript_Triangle" {
            let stage = self.vars.get("VAR_DEOXYS_INTERACTION_NUM") as usize;
            for y in 0..32 {
                for x in 0..32 {
                    let c = firered_data::deoxys::color(stage, firered_data::deoxys::ROCK[y * 32 + x]);
                    let px = npc.px as i32 - 8 + x as i32 - cam_x;
                    let py = npc.py as i32 - 16 + y as i32 - cam_y;
                    if c.a != 0 && px >= 0 && px < SCREEN_W && py >= 0 && py < SCREEN_H { fb.set_pixel(px as u32, py as u32, c); }
                }
            }
            return;
        }
        if let Some(id) = npc.graphics_id {
            let picture = usize::from(npc.animation.image);
            let hflip = npc.animation.h_flip;
            if picture == usize::MAX { return; }
            if let Some(sheet) = firered_data::object_pictures::ObjectPictures::shared()
                .get(id, &self.vars, picture as u16) {
                if let Some((parts,bx,by))=self.npc_subsprite_geometry(i) {
                    for part in parts.iter().rev() {
                        let (dx,dy)=part.offset(hflip,npc.animation.v_flip);
                        for y in 0..usize::from(part.height) {for x in 0..usize::from(part.width) {
                            let colour=part.pixel(sheet,x,y,hflip,npc.animation.v_flip);
                            let px=bx+dx+x as i32-cam_x;let py=by+dy+y as i32-cam_y;
                            if colour.a!=0 && px>=0 && py>=0 && px<SCREEN_W && py<SCREEN_H {fb.set_pixel(px as u32,py as u32,colour);}
                        }}
                    }
                    return;
                }
                let (part,bx,by)=self.npc_primary_geometry(i).unwrap();
                for y in 0..usize::from(part.height) {for x in 0..usize::from(part.width) {
                    let colour=part.pixel(sheet,x,y,hflip,npc.animation.v_flip);
                    let px=bx+i32::from(part.x)+x as i32-cam_x;
                    let py=by+i32::from(part.y)+y as i32-cam_y;
                    if colour.a!=0 && px>=0 && py>=0 && px<SCREEN_W && py<SCREEN_H {fb.set_pixel(px as u32,py as u32,colour);}
                }}
                return;
            }
            // A native ID has one authoritative pic table. Do not reinterpret
            // an invalid image as a horizontal frame of the legacy PNG.
            return;
        }
        let custom=self.studio.npc_assets.as_ref().map_or_else(
            ||firered_data::studio_graphics::has_npc(&npc.sprite_name),
            |assets|assets.npc_is_custom(&npc.sprite_name));
        if self.map.name()=="BirthIsland_Exterior" && npc.local_id.as_deref()==Some("LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK") && npc.sprite_name=="meteorite" && !custom {
            let sheet=crate::deoxys_puzzle::sheet(self.vars.get("VAR_DEOXYS_INTERACTION_NUM"));
            self.draw_actor(fb,sheet,0,false,npc.px,npc.py+npc.jump_z as f32,cam_x,cam_y);
            return;
        }
        let Some((_, sheet)) = self.sprites.iter().find(|(name, _)| *name == npc.sprite_name) else {
            return;
        };
        let (frame, hflip) = self.npc_sheet_frame(npc, sheet);
        if frame == usize::MAX {
            // An obstacle on a blink's off frame draws nothing (M808).
            return;
        }
        // A jump lifts the sprite (`sprite->y2`) without moving its tile.
        let z = npc.jump_z as f32;
        self.draw_actor(fb, sheet, frame, hflip, npc.px + f32::from(npc.sprite_x2), npc.py + z, cam_x, cam_y);
    }

    pub(super) fn draw_deoxys_fragments(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32) {
        let Some(b) = self.deoxys_rock_burst.as_ref().filter(|b| b.frame >= 122) else { return; };
        let t = (b.frame - 122) as i32;
        for (part, (dx, dy)) in [(-16, -12), (16, -12), (-16, 12), (16, 12)].iter().enumerate() {
            let x0 = b.center.0 + dx * t - cam_x - 4;
            let y0 = b.center.1 + dy * t - cam_y - 4;
            for y in 0..8 { for x in 0..8 {
                let px = x0 + x; let py = y0 + y;
                let c = firered_data::deoxys::color(10, firered_data::deoxys::FRAGMENTS[part * 64 + (y * 8 + x) as usize]);
                if c.a != 0 && px >= 0 && px < SCREEN_W && py >= 0 && py < SCREEN_H { fb.set_pixel(px as u32, py as u32, c); }
            }}
        }
    }

    /// The frame an NPC's sheet shows this frame: the walk rhythm
    /// ([`Self::npc_frame`]), the still-only sheets, and the bow's own beats.
    pub(super) fn npc_sheet_frame(&self, npc: &Npc, sheet: &firered_data::SpriteSheet) -> (usize, bool) {
        let (mut frame, mut hflip) = self.npc_frame(npc);
        if npc.sprite_name=="deoxys_n" && sheet.frames()==2 && !self.studio.npc_assets.as_ref().map_or_else(||firered_data::studio_graphics::has_npc("deoxys_n"),|a|a.npc_is_custom("deoxys_n")) {
            // Original nine-picture table reuses the two source images.
            return (usize::from(matches!(frame,4|6|8)),false);
        }

        // Sheets that only carry facing stills (three or four images: the
        // nurse, the leaders) play those for a step too. The ROM's own pic
        // tables send every walk picture to the still the sheet holds
        // (`sPicTable_Nurse` maps pics 7/8 onto her west image,
        // src/object_event_graphics.h), while the port's nine-frame walk
        // layout asked for art those sheets do not have: past the sheet's
        // width `SpriteSheet::pixel` draws nothing (she vanished for the whole
        // walk-in-place) and index 3 is her *bow*, not a step (M652 measured
        // both: docs/regression-m652).
        if sheet.frames() < 9 {
            let (idle, _, _, flip) = facing_frames(npc.facing);
            frame = idle;
            hflip = flip;
        }
        if npc.obstacle.is_some() {
            if npc.sprite_invisible { return (usize::MAX, false); }
            return (usize::from(npc.animation.image), npc.animation.h_flip);
        }
        // `sAnim_NurseBow` (M707): 8 frames on the standing frame, 32 on the
        // *bow* image — the nurse's pic 9, her sheet's last frame
        // (docs/regression-m652) — then 8 standing again.
        if let Some(t) = npc.bow {
            let beat = firered_data::movement::NURSE_BOW_STAND_FRAMES;
            let down = firered_data::movement::NURSE_BOW_DOWN_FRAMES;
            if (beat..beat + down).contains(&t) {
                let (idle, _, _, flip) = facing_frames(Direction::Down);
                frame = sheet.frames().saturating_sub(1).max(idle);
                hflip = flip;
            }
        }
        if sheet.frames()==1 { return (0,false); }
        (frame, hflip)
    }

    /// An NPC's sprite frame: the decomp walk anims are the same tables for
    /// every object event, so a walking NPC plays the player's rhythm (see
    /// [`FireRedGame::step_frame`]) — step sprite for the first half of the
    /// step, still sprite for the rest, legs alternating across chained steps
    /// (the sight-ritual approach). Standing NPCs show the facing still frame.
    pub(super) fn npc_frame(&self, npc: &Npc) -> (usize, bool) {
        if let Some(frame) = npc.frozen_frame { return frame; }
        let (idle, walk_a, walk_b, hflip) = facing_frames(npc.facing);
        let step = if npc.walk_parity { walk_b } else { walk_a };
        if let Some(elapsed)=npc.slow_walk_elapsed.filter(|_|npc.walking_to.is_some()) {
            // WalkSlower uses sAnim_Go*, four eight-frame commands, even
            // though pixel displacement pauses every other callback.
            let other=if npc.walk_parity {walk_a}else{walk_b};
            let pose=match elapsed.saturating_sub(1)/8 {0=>step,2=>other,_=>idle};
            return (pose,hflip);
        }
        if npc.script_step {
            // A scripted `applymovement` step (`NpcTakeStep`) wears the step
            // frames for the whole tile.
            return (step, hflip);
        }
        // A refused walking-loop step is `InitMoveInPlace`'s step on the spot
        // (:6133-6157): the walk anim, unpaused, from the leg the alternation
        // would use next — the same [step][still] halves a walking step draws,
        // its "distance" being the frames the beat still owes
        // (`MovementAction_WalkInPlace_Step1`, :6142-6151, pauses the sprite
        // once they run out).
        // (Only the walking loops can be refused into this beat: a leftover flag
        // — a script changed the type mid-beat — must not dress another
        // family's dock.)
        if npc.walk_in_place && !npc.movement.rom_movement_delay() && npc.cooldown > 0 {
            return (
                in_place_pose(npc.cooldown, PLAYER_WALK_IN_PLACE_FRAMES, step, idle),
                hflip,
            );
        }
        match npc.walking_to {
            None => (idle, hflip),
            Some((tx, ty)) => {
                let dist = ((tx * MT) as f32 - npc.px).abs()
                    + ((ty * MT) as f32 - npc.py).abs();
                ((dist >= MT as f32 / 2.0).then_some(step).unwrap_or(idle), hflip)
            }
        }
    }

}
