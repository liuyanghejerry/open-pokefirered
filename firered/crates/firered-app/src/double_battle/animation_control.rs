//! Animation control for double battles.

use super::*;

impl DoubleBattle {
    pub(super) fn animation_forms(&self) -> [firered_data::castform::Form;4] {
        std::array::from_fn(|id| { let(side,slot)=battler_at(id); self.battler(side,slot).castform_form })
    }
    pub(super) fn animation_for_move(&self, name: &str, attacker_player: bool, target_player: bool,
        turn: u32) -> Option<crate::move_anim::MoveAnim<'static>> {
        let mut anim = if let Some((owned, sprites)) = self.studio_animations.get(name) {
            crate::move_anim::MoveAnim::from_owned(owned.clone(), "PREVIEW", attacker_player, target_player, turn)
                .map(|mut anim| { anim.preview_sprites = Some(sprites.clone()); anim })
        } else {
            let source = self.studio_moves.get(name).map(|(_, source)| source.as_str()).unwrap_or(name);
            crate::move_anim::MoveAnim::new(firered_data::move_anims::MoveAnimsDb::shared(), source,
                attacker_player, target_player, turn)
        }?;
        anim.bind_field(self.terrain, self.eff_weather());
        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
        anim.friendship = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).mon.friendship
        });
        Some(anim)
    }
    pub(super) fn move_label<'a>(&'a self,name:&'a str)->&'a str{self.studio_moves.get(name).and_then(|(m,_)|m.display_name.as_deref().or(m.display.as_deref())).unwrap_or_else(||crate::battle::move_label(name))}

    /// Pin an isolated Studio movie to the component renderer without
    /// starting or advancing any of the live battle callbacks.
    #[cfg(feature = "studio-preview")]
    pub fn prepare_studio_animation_preview(&mut self, mut anim: crate::move_anim::MoveAnim<'static>, attacker: usize, target: usize) {
        anim.bind_field(self.terrain, self.eff_weather());
        let species = std::array::from_fn(|position| {
            let (side, slot) = battler_at(position);
            self.battler(side, slot).mon.species.clone()
        });
        anim.configure_doubles(attacker, target, species).expect("validated Studio actor slots");
        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
        self.phase = DPhase::Resolve;
        self.messages = vec![String::new()];
        self.presented_pages = 0;
        self.text_page = 0;
        self.live_action_callbacks = false;
        self.focus_page = None;
        self.live_strike = None;
        self.native_move_end = None;
        self.initial_entry_page = None;
        self.move_presentations.clear();
        self.animation_queue.clear();
        self.sendout = [None; 2];
        self.party_tray = None;
        self.box_entry_t = BOX_ENTRY_FRAMES;
        self.bounce_t = None;
        self.active_animation = Some(Box::new(DoubleMoveAnimation {
            page: 0, anim, positions: [attacker, target],
            actors: (self.player.clone(), self.enemy.clone()),
        }));
    }

    #[cfg(feature = "studio-preview")]
    pub fn studio_preview_animation(&mut self) -> &mut crate::move_anim::MoveAnim<'static> {
        &mut self.active_animation.as_mut().expect("prepared Studio animation").anim
    }

    pub(super) fn animation_checkpoint(&self) -> AnimationCheckpoint {
        AnimationCheckpoint {
            page: self.presented_pages + self.messages.len().saturating_sub(1),
            actors: (self.player.clone(),self.enemy.clone()),
        }
    }

    pub(super) fn queue_move_animation(&mut self, action: &Action, target_side: Side, target: usize, mv: &MoveData) {
        self.queue_move_animation_at(action,target_side,target,mv,self.animation_checkpoint());
    }

    pub(super) fn queue_move_animation_at(&mut self, action: &Action, target_side: Side, target: usize, mv: &MoveData, checkpoint: AnimationCheckpoint) {
        self.queue_move_animation_packet_at(action,target_side,target,mv,checkpoint,None);
    }

    pub(super) fn queue_move_animation_packet_at(&mut self, action: &Action, target_side: Side, target: usize, mv: &MoveData, checkpoint: AnimationCheckpoint, damage: Option<i32>) {
        if self.live_action_callbacks || !crate::move_anim::move_animation_enabled(self.anim_on, &mv.name) { return; }
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let turn=u32::from(matches!(move_effect(mv),MoveEffect::ChargeUp));
        let animation=if let Some((owned,sprites))=self.studio_animations.get(&mv.name){
            crate::move_anim::MoveAnim::from_owned(owned.clone(),"PREVIEW",action.side==Side::Player,target_side==Side::Player,turn).map(|mut anim|{anim.preview_sprites=Some(sprites.clone());anim})
        }else{
            let source=self.studio_moves.get(&mv.name).map(|(_,source)|source.as_str()).unwrap_or(&mv.name);
            crate::move_anim::MoveAnim::new(db,source,action.side==Side::Player,target_side==Side::Player,turn)
        };
        let Some(mut anim)=animation else{return};
        anim.preview_icons=self.studio_icons.clone();
        anim.bind_picture_forms(std::array::from_fn(|id| {let(side,slot)=battler_at(id);
            if side==Side::Player {checkpoint.actors.0[slot].castform_form} else {checkpoint.actors.1[slot].castform_form}}));
        let species = std::array::from_fn(|i| {
            let (side,slot) = battler_at(i);
            if side == Side::Player { checkpoint.actors.0[slot].picture_species().into() }
            else { checkpoint.actors.1[slot].picture_species().into() }
        });
        if anim.configure_doubles(battler_index(action.side,action.slot),
            battler_index(target_side,target),species).is_err() { return; }
        let user = if action.side == Side::Player {
            &checkpoint.actors.0[action.slot].mon
        } else {
            &checkpoint.actors.1[action.slot].mon
        };
        anim.bind_user_types(&user.type_ids);
        anim.bind_field(self.terrain, self.eff_weather());
        anim.move_power = mv.power;
        anim.friendship = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            if side == Side::Player { checkpoint.actors.0[slot].mon.friendship }
            else { checkpoint.actors.1[slot].mon.friendship }
        });
        let actor = if action.side == Side::Player { &checkpoint.actors.0[action.slot] } else { &checkpoint.actors.1[action.slot] };
        anim.fury_cutter_count = actor.fury_count as u8;
        if mv.name == "TRANSFORM" {
            if let Some(picture) = &actor.transform_picture {anim.bind_battle_animation_arg(picture.after.form as u16);}
        }
        if let Some(damage)=damage {anim.move_damage=damage;}
        self.animation_queue.push_back(DoubleMoveAnimation {
            page: checkpoint.page, anim,
            positions: [battler_index(action.side,action.slot),battler_index(target_side,target)],
            actors: checkpoint.actors,
        });
    }

    /// UI-only clock. Headless page() remains a deliberate skip and never
    /// runs simulation again; each queued visual is consumed exactly once.
    pub(super) fn tick_move_animation(&mut self) -> bool {
        if self.active_animation.is_none() {
            while self.animation_queue.front().is_some_and(|a| a.page < self.presented_pages) {
                self.animation_queue.pop_front();
            }
            if self.animation_queue.front().is_some_and(|a| a.page == self.presented_pages) {
                self.active_animation = self.animation_queue.pop_front().map(Box::new);
            }
        }
        let Some(active) = self.active_animation.as_mut() else { return false };
        let first_sfx = active.anim.sfx_log.len();
        let first_cry = active.anim.cry_log.len();
        for b in active.actors.0.iter_mut().chain(&mut active.actors.1) {
            if let Some(picture) = &mut b.transform_picture {picture.publish();}
        }
        active.anim.tick_shared(&mut self.rng);
        if active.anim.transform_graphics_applied() {
            let id = active.positions[0];
            let (side,slot) = battler_at(id);
            let b = if side == Side::Player {&mut active.actors.0[slot]} else {&mut active.actors.1[slot]};
            if let Some(picture) = b.transform_picture.as_mut().filter(|p|!p.applied) {
                picture.applied = true;
                b.castform_form = picture.after.form;
                active.anim.replace_battler_species(id,picture.after.species.clone());
            }
        }
        for event in &active.anim.sfx_log[first_sfx..] {
            if let Ok(id) = u16::try_from(event.song) {
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(id,event.pan.clamp(-64,63) as i8,
                    crate::sfx::SfxSource::MoveAnim));
            }
        }
        for cry in &active.anim.cry_log[first_cry..] {
            let position = active.positions[(cry.side & 1) as usize] ^ if cry.side >= 2 { 2 } else { 0 };
            let (side,slot) = battler_at(position);
            let mon = if side == Side::Player { &active.actors.0[slot].mon } else { &active.actors.1[slot].mon };
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(self.studio_cries.clip(self.studio_cry_sources.get(&mon.species).map(String::as_str).unwrap_or(&mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY),cry.mode,
                if side == Side::Player { -64 } else { 63 }));
        }
        if active.anim.is_done() { self.active_animation = None; }
        true
    }

    pub(crate) fn battle_vblank_rng_active(&self) -> bool {
        !self.opening_initializing() && self.required_party_battle_vblank()
    }

    pub(crate) fn move_animation_vblank(&self) -> bool {
        if !self.required_party_battle_vblank() { return false; }
        // A live strike owns its interpreter directly. The presentation
        // queue only holds moves without a live action controller.
        self.active_animation.is_some()
            || self.native_present_animation().is_some()
            || self.live_strike.as_ref().is_some_and(|page| {
                page.position == 0 && page.anim.is_some()
                    && matches!(page.phase, DoubleStrikePhase::Animation | DoubleStrikePhase::UtilityAnimation)
            })
            || self.pursuit_animation().is_some()
            || self.live_roar_animation().is_some()
            || self.live_baton_pass_animation().is_some()
            || self.live_transform_animation().is_some()
    }

    pub(super) fn draw_move_particles(&self, fb: &mut FrameBuffer, band: crate::move_anim::AnimBand) {
        use crate::move_anim::MoveAnim;
        let Some(active) = &self.active_animation else { return };
        let anim = &active.anim;
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for sprite in anim.sprites_in_band(band) {
            if MoveAnim::sprite_hidden(sprite) { continue; }
            let side = sprite.anchor_override.unwrap_or(sprite.side);
            let (dx,dy) = MoveAnim::offset(sprite);
            let x=anim.anchor(side).coord_x()+sprite.x as i32+dx;
            let y=anim.pic_offset_y_side(side)+sprite.y as i32+dy;
            if sprite.template.starts_with("StudioSprite:")&&anim.preview_sprites.is_some(){
                crate::battle::draw_studio_particle(fb,sprite,x,y,anim.preview_sprites.as_deref());
            }else{crate::battle::draw_anim_sprite_blended(fb,gfx,sprite,x,y,anim.alpha_blend());}
        }
    }

    /// The announcement retains the actors before the move; subsequent
    /// result pages show that move's result, never a later move's damage or
    /// replacement. Unrecorded phases still use the live field.
    pub(super) fn presentation_battlers(&self) -> (&[DoubleBattler; 2], &[DoubleBattler; 2]) {
        if self.live_action_callbacks { return (&self.player, &self.enemy); }
        if self.phase == DPhase::Resolve {
            if let Some(active) = &self.active_animation {
                return (&active.actors.0, &active.actors.1);
            }
            if let Some(p) = self.move_presentations.iter().find(|p|
                p.first_page <= self.presented_pages && self.presented_pages < p.end_page
            ) {
                let state = if self.presented_pages == p.first_page { &p.before } else { &p.after };
                return (&state.0, &state.1);
            }
        }
        (&self.player, &self.enemy)
    }
}
