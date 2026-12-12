//! Sendout for double battles.

use super::*;

/// The four boxes' entry slide (StartHealthboxSlideIn) is over after 43
/// frames: 115 px at 5 px a frame for the three early boxes, the player's
/// right one 20 frames late (box_slide_dx). Until then the ROM is still in
/// the send-out — its message box carries the send-out lines and no menu.
pub(crate) const BOX_ENTRY_FRAMES: u32 = 43;

/// How long one of the send-out's lines stays up before the next (the ROM's
/// intro pages wait on the printed text plus a beat; this engine's send-out
/// has no typewriter, so the page is a flat hold — an A press skips it).
pub(crate) const INTRO_PAGE_FRAMES: u32 = 60;

/// When a released mon's second cry lands, in frames after its throw: the
/// ROM's `Task_PlayCryWhenReleasedFromBall` waits 6 frames, then for the
/// doubles cry to finish, then 3 more (src/pokeball.c:733-745) — a cry's
/// length in this port is [`crate::move_anim`]'s 45-frame stand-in.
pub(super) const SECOND_CRY_FRAMES: u32 = 54;

/// The general form: `w` by `h` pixels of RGBA art.
/// One side's send-out path in a double battle (src/pokeball.c, the same two
/// functions a single battle runs): the player throws its balls
/// (`SpriteCB_PlayerMonSendOut_*`), while the foe's never leave their spots
/// (`SpriteCB_OpponentMonSendOut`). Each side's two actives start together;
/// the right-hand one's sprite waits `RELEASE2_DELAY` more frames before the
/// ball hands it over (`SpriteCB_ReleaseMon2FromBall`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SendOutPath {
    Throw,
    Static,
}

/// The right-hand mon's hand-over delay (`SpriteCB_ReleaseMon2FromBall` runs
/// 25 frames before it falls into SpriteCB_ReleaseMonFromBall).
pub(super) const RELEASE2_DELAY: u32 = 25;

impl SendOutPath {
    pub(super) fn for_side(side: usize) -> SendOutPath {
        if side == 0 {
            SendOutPath::Throw
        } else {
            SendOutPath::Static
        }
    }

    /// Frames until this side's left-hand ball pops open: the throw's own
    /// release, or the static ball's sixteen-frame hold (docs/regression-m449).
    pub(super) fn release(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_RELEASE,
            SendOutPath::Static => crate::battle::FOE_BALL_OPEN,
        }
    }

    /// The burst takes over this many frames into the release, and the mon
    /// gets its own colours back this many (the single battle's measurements).
    pub(super) fn flash(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_FLASH,
            SendOutPath::Static => crate::battle::FOE_FLASH,
        }
    }

    pub(super) fn materialize(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_MATERIALIZE,
            SendOutPath::Static => crate::battle::FOE_MATERIALIZE,
        }
    }
}

impl DoubleBattle {

    /// A mon's send-out state: `None` keeps it inside its ball (dark),
    /// `Some(blend)` draws it — 16 is its own colours, below that the pink
    /// silhouette it materialises out of (the same 10-frame blend a single
    /// battle uses, a side's right-hand mon starting `RELEASE2_DELAY` later).
    pub(super) fn sendout_blend(&self, side: usize, right: bool) -> Option<u32> {
        let Some(t) = self.sendout[side] else {
            return if matches!(self.phase, DPhase::Intro) {
                None
            } else {
                Some(16)
            };
        };
        let materialize = SendOutPath::for_side(side).materialize() + mon_shift(right);
        if t >= materialize {
            Some(((t - materialize) * 16 / crate::battle::SEND_OUT_MATERIALIZE_LEN).min(16))
        } else {
            None
        }
    }

    /// A side's send-out balls, both actives at once (their side's clock):
    /// the player's leave the trainer's hand 51 px above the mon (8 px to the
    /// side) and fall onto its spot with the accelerating drop the single
    /// battle's frames read off the ROM (docs/regression-m420); the foe's
    /// never move — `SpriteCB_OpponentMonSendOut` drops them straight onto
    /// their spots, `BATTLER_COORD_Y + 24`, closed for sixteen frames
    /// (docs/regression-m449). Each ball then plays its release's opening
    /// frame and the lid-off shell, its particles going with it.
    pub(super) fn draw_sendout_balls(&self, fb: &mut FrameBuffer, side: usize, art_origins: [(i32, i32); 2]) {
        let Some(t) = self.sendout[side] else { return };
        let path = SendOutPath::for_side(side);
        for (i, (ox, oy)) in art_origins.iter().enumerate() {
            let mon=if side==side_index(Side::Player){&self.player[i].mon}else{&self.enemy[i].mon};
            let kind=crate::ball_anim::BallKind::from_mon(mon);
            let right = i == 1;
            let release = path.release() + mon_shift(right);
            let (cx, cy) = (*ox as f32 + 32.0, *oy as f32 + 32.0);
            match path {
                SendOutPath::Static => {
                    // The shell holds six frames (M912: the single battle's own
                    // ROM frames, docs/regression-m912) — `release + 11` covers
                    // the fifth plus the `ANIMCMD_END` frame.
                    if (crate::battle::FOE_BALL_APPEAR..release + 11).contains(&t) {
                        let frame = if t < release {
                            0
                        } else if t < release + 5 {
                            1
                        } else {
                            2
                        };
                        crate::ball_anim::draw_ball_frame(fb, cx as i32, cy as i32 + 24, kind, frame);
                    }
                }
                SendOutPath::Throw => {
                    if (crate::battle::SEND_OUT_BALL_START..release + 11).contains(&t) {
                        let (bx, by, frame) =
                            if t < crate::battle::SEND_OUT_BALL_END {
                                let p = (t - crate::battle::SEND_OUT_BALL_START) as f32
                                    / (crate::battle::SEND_OUT_BALL_END
                                        - crate::battle::SEND_OUT_BALL_START)
                                        as f32;
                                let dx = if side == 0 { -8.0 } else { 8.0 };
                                (
                                    cx + dx * (1.0 - p),
                                    cy - 51.0 * (1.0 - p * p),
                                    0,
                                )
                            } else if t < release {
                                (cx, cy, 0)
                            } else if t < release + 5 {
                                (cx, cy, 1)
                            } else {
                                (cx, cy, 2)
                            };
                        crate::ball_anim::draw_ball_frame(fb, bx as i32, by as i32, kind, frame);
                    }
                }
            }
            // The ball's own burst, five pixels above its centre — the first
            // particle lands the frame *after* the ball's own switch
            // (`release + 1`, M912: the single battle's ROM frames).
            crate::ball_anim::draw_ball_open_particles(
                fb,
                cx as i32,
                cy as i32 - 5,
                kind,
                t,
                release + 1,
            );
        }
    }

    /// A preparation animation names one actual doubles battler. The
    /// interpreter keeps four native anchor/palette identities;
    /// all four pictures and its particles share the native OAM rank order.
    pub(super) fn draw_entry_battlers(&self, fb: &mut FrameBuffer, _actor_side:Side, _actor_slot:usize, anim: &crate::move_anim::MoveAnim<'static>) {
        let icons = self.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        let (background,level)=anim.bg_state();
        let effect=background.and_then(firered_data::battle_bg::move_anim_bg);
        for y in 0..112u32 {for x in 0..240u32 {
            if let Some(c)=fb.get_pixel(x,y) {
                let c=if let Some(image)=effect.as_ref() {
                    anim.effect_background_pixel(image,x as usize,y as usize).unwrap_or_else(||anim.field_palette_pixel(c))
                } else {anim.field_palette_pixel(c)};
                fb.set_pixel(x,y,crate::fade::darken_rgb555(c,level));
            }
        }}
        crate::battle::draw_curse_window(fb, anim);
        let mut copies:Vec<_>=anim.drawn_mon_bg_copies().collect();copies.sort_by_key(|c|std::cmp::Reverse(c.bank));
        for copy in copies {
            let (side,slot)=battler_at(copy.id);let b=self.battler(side,slot);
            if self.faint_hidden[copy.id] || b.semi_move().is_some() || (self.roar_target_offscreen(copy.id) || self.baton_pass_actor_hidden(copy.id)) {continue;}
            let player=side==Side::Player;let substitute=self.shown_substitute(side,slot,Some(anim));
            let art=if substitute {Some(std::borrow::Cow::Borrowed(Self::substitute_art(player)))}else if player {b.back_picture(icons,self.castform_picture_form(copy.id,b)).map(std::borrow::Cow::Borrowed)}else{b.front_picture(icons,self.castform_picture_form(copy.id,b))};
            if let Some(art)=art {
                let shiny=if b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none() && !substitute {firered_data::battle_bg::tint_shiny(&b.mon.species,&art)}else{None};
                let mut picture_copy=copy.clone();
                if (b.mon.species=="CASTFORM" || b.transform_picture.is_some()) && !substitute {let(x,y)=self.picture_origin(side,slot,b);picture_copy.x=x+32;picture_copy.y=y+32-i32::from(player);}
                crate::battle::draw_mon_bg_copy(fb,anim,&picture_copy,shiny.as_deref().unwrap_or(&art));
            }
        }
        let minimize_background=anim.drawn_minimize().map(|_|fb.data.clone());
        let trace_background = (!anim.traces().is_empty()).then(|| fb.clone());
        enum Layer<'s> { Battler(usize), Particle(&'s crate::move_anim::AnimSprite), Trace(crate::move_anim::TracePicture), Silhouette, Sandstorm }
        let mut layers: Vec<_> = [30, 40, 20, 50].into_iter().enumerate().map(|(id, sub)| {
            let priority = if anim.picture_window().is_some_and(|m| m.higher_partner() == Some(id)) { 1 } else { 2 };
            ((sub | (priority << 8), 0, 0), Layer::Battler(id))
        }).collect();
        for sprite in anim.displayed_sprites() {
            let rank = (sprite.subpriority.max(3) & 255) | (sprite.oam_priority << 8);
            let (_, y, order) = anim.sprite_oam_key(sprite);
            layers.push(((rank, -y.0, order as i32), Layer::Particle(sprite)));
        }
        for &trace in anim.traces() {
            let order = if anim.trace_behind_actor(trace) { 1 } else { -1 };
            layers.push(((trace.rank(), order, -trace.offset[1]), Layer::Trace(trace)));
        }
        let silhouette=anim.drawn_role_play();
        let silhouette_background=silhouette.map(|_|fb.data.clone());
        if let Some(p)=silhouette {layers.push(((5|(p.priority<<8),0,0),Layer::Silhouette));}
        let sand = anim.sandstorm().is_some();
        if sand { layers.push((((2 << 8) - 1, 0, 0), Layer::Sandstorm)); }
        layers.sort_by_key(|layer| std::cmp::Reverse(layer.0));
        for (_, layer) in layers {
            if matches!(layer, Layer::Sandstorm) {
                crate::battle::draw_front_bg(fb, anim, |_| false);
                continue;
            }
            if matches!(layer, Layer::Silhouette) {
                if let (Some(p),Some(background))=(silhouette,silhouette_background.as_deref()) {
                    crate::battle::draw_role_play_silhouette(fb,anim.alpha_blend(),p,background);
                }
                continue;
            }
            if let Layer::Battler(id) | Layer::Trace(crate::move_anim::TracePicture { actor: id, .. }) = layer {
                let trace = if let Layer::Trace(trace) = layer { Some(trace) } else { None };
                let (side, slot) = battler_at(id);
                let b = self.battler(side, slot);
                if self.faint_hidden[id] || b.semi_move().is_some() || (trace.is_none() && anim.battler_hidden(id)) || (self.roar_target_offscreen(id) || self.baton_pass_actor_hidden(id)) { continue; }
                let player = side == Side::Player;
                let (mut x, mut y) = self.picture_origin(side,slot,b);
                if player { y -= 1; }
                let substitute=self.shown_substitute(side,slot,Some(anim));
                if substitute {(x,y)=Self::substitute_origin(side,slot);}
                let (dx,dy) = anim.drawn_battler_offset(id);
                let art = if substitute {Some(std::borrow::Cow::Borrowed(Self::substitute_art(player)))} else if player { b.back_picture(icons,self.castform_picture_form(id,b)).map(std::borrow::Cow::Borrowed) }
                    else { b.front_picture(icons,self.castform_picture_form(id,b)) };
                let Some(art) = art else { continue; };
                let shiny = if b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none() && !self.shown_substitute(side,slot,Some(anim)) { firered_data::battle_bg::tint_shiny(&b.mon.species, &art) } else { None };
                let art = shiny.as_deref().unwrap_or(&art);
                if let (Some(trace), Some(bg)) = (trace, trace_background.as_ref()) {
                    let native = !substitute && b.transform_picture.is_none() && icons.battle_override(&b.mon.species, player).is_none();
                    crate::battle::draw_mon_trace(fb, anim, trace, (x, y), art, bg, native.then_some(b.mon.personality));
                    continue;
                }
                x += dx; y += dy;
                let (faint_art,drop)=self.faint_art(id,art);let art=faint_art.as_ref();y+=drop;
                if let Some(matrix)=anim.drawn_picture_matrix(id) {
                    crate::battle::blit_affine_mon_matrix(fb,x+32,y+32,matrix,art,|r,g,b|anim.mon_palette_pixel(Rgba::rgb(r,g,b),id));
                } else if anim.drawn_minimize().is_some_and(|v|v.actor==id) {
                    let matrix=anim.drawn_battler_matrix(id);crate::battle::blit_affine_mon_matrix(fb,x+32,y+32,(matrix,0,0,matrix),art,|r,g,b|anim.mon_palette_pixel(Rgba::rgb(r,g,b),id));
                } else {
                crate::battle::blit_affine_mon_alpha(fb,x+32,y+32,256,anim.drawn_battler_rotation(id),art,anim.drawn_picture_alpha(id),|r,g,b| {
                    let color=anim.mon_palette_pixel(Rgba::rgb(r,g,b),id);
                    color
                });                }

            } else if let Layer::Particle(sprite) = layer {
                if crate::move_anim::MoveAnim::sprite_hidden(sprite) { continue; }
                let anchor = sprite.anchor_override.unwrap_or(sprite.side);
                let (ox, oy) = crate::move_anim::MoveAnim::offset(sprite);
                let x = anim.anchor(anchor).coord_x() + sprite.x as i32 + ox;
                let y = anim.pic_offset_y_side(anchor) + sprite.y as i32 + oy;
                if sprite.template.starts_with("StudioSprite:") && anim.preview_sprites.is_some() {
                    crate::battle::draw_studio_particle(fb, sprite, x, y, anim.preview_sprites.as_deref());
                } else {
                    crate::battle::draw_anim_sprite_blended_with_mix(
                        fb, gfx, sprite, x, y, anim.drawn_sprite_blend(), None,
                        |color| anim.tag_palette_pixel(sprite.tag, color),
                    );
                }
            }
        }
        if let (Some(view),Some(under))=(anim.drawn_minimize(),minimize_background.as_deref()) {
            let mut objects=Vec::new();
            for id in 0..4 {
                let (side,slot)=battler_at(id);let b=self.battler(side,slot);if self.faint_hidden[id]||b.semi_move().is_some() {continue;}
                let player=side==Side::Player;let sub=self.shown_substitute(side,slot,Some(anim));
                let art=if sub {Some(std::borrow::Cow::Borrowed(Self::substitute_art(player)))}else if player {b.back_picture(icons,self.castform_picture_form(id,b)).map(std::borrow::Cow::Borrowed)}else{b.front_picture(icons,self.castform_picture_form(id,b))};
                if let Some(mut art)=art {
                    if b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none() && !sub {if let Some(shiny)=firered_data::battle_bg::tint_shiny(&b.mon.species,&art) {art=std::borrow::Cow::Owned(shiny);}}
                    let (x,mut y)=if sub {Self::substitute_origin(side,slot)}else {self.picture_origin(side,slot,b)};if player && !sub {y-=1;}objects.push((id,x,y,art));
                }
            }
            let blockers:Vec<_>=objects.iter().map(|(id,x,y,art)|{let (dx,dy)=anim.drawn_battler_offset(*id);crate::battle::MinimizeOccluder {rank:512+[30,40,20,50][*id],origin:(*x+dx,*y+dy),matrix:anim.drawn_battler_matrix(*id),art:art.as_ref()}}).collect();
            if let Some((_,x,y,art))=objects.iter().find(|o|o.0==view.actor) {crate::battle::draw_minimize_clones(fb,anim,(*x,*y),art,under,&blockers);}
        }
        crate::battle::draw_surf_wave(fb, anim);
        if !sand {
            crate::battle::draw_front_bg(fb, anim, |id| {
                let (side, slot) = battler_at(id);
                self.battler(side, slot).mon.shiny
            });
        }
        if let Some(mask)=anim.picture_window() {
            let window=|id:usize| {
                let (side,slot)=battler_at(id);let b=self.battler(side,slot);let player=side==Side::Player;let sub=self.shown_substitute(side,slot,Some(anim));
                let art=if sub {Some(std::borrow::Cow::Borrowed(Self::substitute_art(player)))}else if player {b.back_picture(icons,self.castform_picture_form(id,b)).map(std::borrow::Cow::Borrowed)}else{b.front_picture(icons,self.castform_picture_form(id,b))};
                let (mut x,mut y)=if sub {Self::substitute_origin(side,slot)}else {self.picture_origin(side,slot,b)};
                if player && !sub {y-=1;}let (dx,dy)=anim.drawn_battler_offset(id);x+=dx;y+=dy;
                art.map(|art|(x,y,art))
            };
            if let Some((x,y,art))=window(mask.actor()) {
                let other=mask.higher_partner().and_then(window);
                crate::battle::draw_picture_window(fb,anim,mask,(x,y),&art,other.as_ref().map(|(x,y,a)|(*x,*y,a.as_ref())));
                if let Some((px,py,partner)) = mask.masked_partner().and_then(window) {
                    // Both OBJ windows enable the same BG1 pixel in their overlap.
                    crate::battle::draw_picture_window(fb,anim,mask,(px,py),&partner,Some((x,y,&art)));
                }
            }
        }
    }
}
