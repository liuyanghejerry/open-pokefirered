//! Typed move cues tied to resolution pages; no inference from translated text.
use super::*;
use crate::move_anim::MoveAnim;

#[derive(Clone)]
pub(super) struct AnimationCue {
    pub page: usize,
    pub move_name: String,
    pub attacker: usize,
    pub target: usize,
    pub mons: [Mon; 4],
    pub turn: u32,
    pub target_resolved: bool,
    pub hit_result: Option<bool>,
    pub power: Option<u8>,
    pub label:Option<&'static str>,
}

pub(super) struct ActiveAnimation {
    pub cue: AnimationCue,
    pub player: MoveAnim<'static>,
}

impl DoubleBattle {
    #[cfg(feature = "studio-preview")]
    pub fn prepare_studio_animation_preview(&mut self, player: MoveAnim<'static>, attacker:usize, target:usize) {
        self.phase=DPhase::Resolve;self.messages=vec![String::new()];self.intro_page=0;
        self.party_tray=None;self.sendout=[None,None];self.box_entry_t=60;
        let mons=[self.player[0].mon.clone(),self.enemy[0].mon.clone(),self.player[1].mon.clone(),self.enemy[1].mon.clone()];
        self.active_animation=Some(ActiveAnimation{cue:AnimationCue{page:0,move_name:"STUDIO_PREVIEW".into(),attacker,target,mons,turn:0,target_resolved:true,hit_result:Some(true),power:None,label:None},player});
    }
    #[cfg(feature = "studio-preview")]
    pub fn studio_preview_animation(&mut self)->&mut MoveAnim<'static> {
        &mut self.active_animation.as_mut().expect("Studio preview animation").player
    }
    pub(super) fn queue_move_animation(&mut self, action: &Action, name: &str) {
        let id = |side, slot: usize| slot.min(1) * 2 + usize::from(side == Side::Enemy);
        self.animation_cues.push(AnimationCue {
            page: self.messages.len(),
            move_name: name.into(),
            attacker: id(action.side, action.slot),
            target: id(action.target_side, action.target),
            mons: [
                self.player[0].mon.clone(),
                self.enemy[0].mon.clone(),
                self.player[1].mon.clone(),
                self.enemy[1].mon.clone(),
            ],
            turn: self.turn,
            target_resolved: false,
            hit_result: None,
            power: None,
            label:None,
        });
    }

    pub(super) fn retarget_animation(&mut self, action: &Action, target: Option<(Side, usize)>) {
        if let (Some(cue), Some((side, slot))) = (self.animation_cues.last_mut(), target) {
            let attacker = action.slot * 2 + usize::from(action.side == Side::Enemy);
            if cue.attacker == attacker && cue.move_name == action.move_name {
                cue.target = slot * 2 + usize::from(side == Side::Enemy);
                cue.target_resolved = true;
            }
        }
    }

    pub(super) fn first_animation_target(&mut self, action: &Action, side: Side, slot: usize) {
        if self
            .animation_cues
            .last()
            .is_some_and(|c| !c.target_resolved)
        {
            self.retarget_animation(action, Some((side, slot)));
        }
    }

    pub(super) fn animation_hit_result(&mut self, action: &Action, hit: bool) {
        if let Some(cue) = self.animation_cues.last_mut() {
            let attacker = action.slot * 2 + usize::from(action.side == Side::Enemy);
            if cue.attacker == attacker && cue.move_name == action.move_name {
                cue.hit_result = Some(cue.hit_result.unwrap_or(false) || hit);
            }
        }
    }

    pub(super) fn advance_animation_page(&mut self) {
        self.active_animation = None;
        self.animation_started = false;
        self.animation_cues.retain_mut(|cue| {
            if cue.page == 0 {
                false
            } else {
                cue.page -= 1;
                true
            }
        });
    }

    /// Returns true while a resolution animation owns the current page.
    pub(super) fn tick_move_animation(&mut self) -> bool {
        if !matches!(self.phase, DPhase::Resolve) {
            self.active_animation = None;
            return false;
        }
        if !self.animation_started {
            self.animation_started = true;
            if self.anim_on {
                if let Some(cue) = self
                    .animation_cues
                    .iter()
                    .find(|c| c.page == 0 && c.hit_result != Some(false))
                    .cloned()
                {
                    let db=firered_data::move_anims::MoveAnimsDb::shared();
                    let animation=if let Some(label)=cue.label {
                        MoveAnim::from_label(db,label,cue.attacker%2==0,cue.target%2==0,cue.turn)
                    } else {MoveAnim::new(db,&cue.move_name,cue.attacker%2==0,cue.target%2==0,cue.turn)};
                    if let Some(mut player) = animation {
                        player.set_doubles(
                            cue.attacker,
                            cue.target,
                            std::array::from_fn(|i| cue.mons[i].species.clone()),
                        );
                        player.move_power = cue.power.unwrap_or_else(||firered_data::Pokedex::shared()
                            .move_(&cue.move_name)
                            .map(|m| m.power)
                            .unwrap_or(0));
                        self.active_animation = Some(ActiveAnimation { cue, player });
                    }
                }
            }
        }
        let Some(active) = self.active_animation.as_mut() else {
            return false;
        };
        let before = active.player.sfx_log.len();
        let cries = active.player.cry_log.len();
        let running = active.player.tick();
        for se in &active.player.sfx_log[before..] {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                se.song as u16,
                se.pan as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
        for cry in &active.player.cry_log[cries..] {
            let id = match cry.side {
                1 => active.cue.target,
                2 => active.cue.attacker ^ 2,
                3 => active.cue.target ^ 2,
                _ => active.cue.attacker,
            };
            let pan = if id % 2 == 0 {
                crate::sfx::SOUND_PAN_ATTACKER
            } else {
                crate::sfx::SOUND_PAN_TARGET
            };
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(
                cry_id(&active.cue.mons[id].species),
                cry.mode,
                pan,
            ));
        }
        if !running {
            self.active_animation = None;
        }
        running
    }
}

impl DoubleBattle {
    pub(super) fn draw_animation_background(&self, fb: &mut FrameBuffer) {
        let Some(active) = &self.active_animation else {
            return;
        };
        let player = &active.player;
        let (effect, fade) = player.bg_state();
        let background = effect
            .filter(|id| *id != 0)
            .and_then(firered_data::battle_bg::move_anim_bg);
        let script = player.script_fade();
        let terrain = firered_data::BattleTerrain::from_id(self.terrain).image();
        for y in 0..112usize {
            for x in 0..240usize {
                let mut color = Rgba::rgb(0x28, 0x50, 0x88);
                let palette;
                if let Some(image) = &background {
                    let i = (y * image.width + x) * 4;
                    if image.pixels[i + 3] != 0 {
                        color = Rgba::new(
                            image.pixels[i],
                            image.pixels[i + 1],
                            image.pixels[i + 2],
                            255,
                        );
                    }
                    palette = script.map(|f| f.plates_coeff()).unwrap_or(0);
                } else {
                    if let Some(image) = terrain {
                        let sx = (image.margin() as i32 + x as i32 + player.terrain_x())
                            .clamp(0, image.width as i32 - 1)
                            as usize;
                        let sy = (image.vmargin() as i32 + y as i32 + player.terrain_y())
                            .clamp(0, image.height as i32 - 1)
                            as usize;
                        let i = (sy * image.width + sx) * 4;
                        if image.pixels[i + 3] != 0 {
                            color = Rgba::new(
                                image.pixels[i],
                                image.pixels[i + 1],
                                image.pixels[i + 2],
                                255,
                            );
                        }
                    }
                    palette = script.map(|f| f.field_coeff()).unwrap_or(0);
                }
                if let Some(f) = script {
                    color = crate::fade::blend_rgb_target(color, f.target5(), palette);
                }
                let fade = |v: u8| (v as u32 * (16 - fade) / 16) as u8;
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::rgb(fade(color.r), fade(color.g), fade(color.b)),
                );
            }
        }
    }

    /// Paint four actors and animation sprites in the native OAM rank order.
    pub(super) fn draw_animated_battlers(&self, fb: &mut FrameBuffer) {
        let Some(active) = &self.active_animation else {
            return;
        };
        let player = &active.player;
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        let icons = firered_data::icons::IconDb::shared();
        let ranks = [30, 40, 20, 50];
        let mut layers: Vec<(i32, usize, bool)> =
            (0..4).map(|i| (ranks[i] | (2 << 8), i, false)).collect();
        layers.extend(
            player
                .sprites()
                .iter()
                .enumerate()
                .map(|(i, s)| (s.rank(), i, true)),
        );
        layers.sort_by_key(|v| std::cmp::Reverse(v.0));
        for (_, index, particle) in layers {
            if particle {
                let sprite = &player.sprites()[index];
                if MoveAnim::sprite_hidden(sprite)
                    || matches!(sprite.kind, crate::move_anim::SpriteKind::MonMove)
                {
                    continue;
                }
                let side = sprite.anchor_override.unwrap_or(sprite.side);
                let (dx, dy) = MoveAnim::offset(sprite);
                let x = player.anchor(side).coord_x() + sprite.x as i32 + dx;
                let y = player.pic_offset_y_side(side) + sprite.y as i32 + dy;
                crate::battle::draw_anim_sprite_blended(
                    fb,
                    gfx,
                    sprite,
                    x,
                    y,
                    player.alpha_blend(),
                );
            } else {
                let mon = &active.cue.mons[index];
                if mon.hp == 0 {
                    continue;
                }
                let (dx, dy, hidden, rot) = player.battler_draw_state(index);
                if hidden {
                    continue;
                }
                let (art, (x, y)) = if index % 2 == 0 {
                    (
                        icons.back_for(&mon.species, mon.personality),
                        firered_data::battle_bg::player_pic_origin_doubles(
                            &mon.species,
                            index >= 2,
                        ),
                    )
                } else {
                    (
                        icons.front_for(&mon.species, mon.personality),
                        firered_data::battle_bg::enemy_pic_origin_doubles(&mon.species, index >= 2),
                    )
                };
                if let Some(art) = art {
                    let y = y + if index % 2 == 0 { -1 } else { 0 };
                    let fade = player.script_fade();
                    crate::battle::blit_affine_mon(
                        fb,
                        x + 32 + dx,
                        y + 32 + dy,
                        0x100,
                        rot,
                        art,
                        |r, g, b| {
                            let color = Rgba::new(r, g, b, 255);
                            match fade {
                                Some(f) => crate::fade::blend_rgb_target(
                                    color,
                                    f.target5(),
                                    f.battler_coeff(index),
                                ),
                                None => color,
                            }
                        },
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn session() -> DoubleBattle {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let p = vec![
            Mon::new(&d, "CHARMANDER", 30, &["PSYCHIC"]),
            Mon::new(&d, "SQUIRTLE", 30, &["SPLASH"]),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &p,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                Mon::new(&d, "MAGIKARP", 30, &["SPLASH"]),
                Mon::new(&d, "MAGIKARP", 30, &["SPLASH"]),
            ],
            17,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..60 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.player[0].mon.speed = 999;
        for side in [&mut b.player, &mut b.enemy] {
            for actor in side {
                actor.mon.hp = 1000;
                actor.mon.max_hp = 1000;
            }
        }
        b
    }
    #[test]
    fn real_turn_cues_gate_pages_play_sound_and_restore_background() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let mut b = session();
        b.choose_action(&d, &c, 0, "PSYCHIC", 1);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.animation_cues.len(), 4);
        let cue = b.animation_cues.first().unwrap();
        assert_eq!((cue.attacker, cue.target), (0, 3));
        while b.animation_cues.first().unwrap().page > 0 {
            b.page();
        }
        let message = b.messages[0].clone();
        let count = b.messages.len();
        let mut saw_background = false;
        let mut saw_sound = false;
        let mut frames = 0;
        for _ in 0..500 {
            let mut a = InputState::new();
            a.begin_frame();
            a.press(GbButton::A);
            b.update_ui(&d, &c, &a);
            frames += 1;
            saw_sound |= b
                .take_sfx_requests()
                .iter()
                .any(|se| se.source == crate::sfx::SfxSource::MoveAnim);
            if let Some(active) = &b.active_animation {
                assert_eq!(
                    b.messages[0], message,
                    "button cannot skip an active animation"
                );
                saw_background |= active.player.bg_state().0 == Some(3);
                assert_eq!(
                    (active.player.anchor(1).x, active.player.anchor(1).y),
                    (152, 32)
                );
            }
            if b.messages.first() != Some(&message) {
                break;
            }
        }
        assert!(frames > 20 && saw_background && saw_sound);
        assert!(b.active_animation.is_none());
        assert!(
            b.messages.len() < count,
            "page resumes once animation finishes"
        );
    }
    fn action(target: usize) -> Action {
        Action {
            side: Side::Player,
            slot: 0,
            move_name: "PSYCHIC".into(),
            target,
            target_side: Side::Enemy,
            is_switch: false,
            is_item: false,
            item: None,
        }
    }
    #[test]
    fn protected_hit_has_no_animation_and_follow_me_keeps_redirected_target() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let mut protected = session();
        protected.enemy[1].protected = true;
        protected.execute_action(&d, &c, &action(1));
        assert_eq!(protected.animation_cues[0].hit_result, Some(false));
        protected.phase = DPhase::Resolve;
        assert!(!protected.tick_move_animation());
        assert!(protected.active_animation.is_none());
        let mut redirected = session();
        redirected.followme[side_index(Side::Enemy)] = Some(1);
        redirected.execute_action(&d, &c, &action(0));
        assert_eq!(redirected.animation_cues[0].target, 3);
        assert!(redirected.animation_cues[0].target_resolved);
    }
    #[test]
    fn action_background_takes_precedence_over_a_lingering_intro_flash() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let mut b = session();
        b.execute_action(&d, &c, &action(1));
        b.phase = DPhase::Resolve;
        b.sendout[0] = Some(crate::battle::SEND_OUT_FLASH);
        let mut found = false;
        for _ in 0..400 {
            b.tick_move_animation();
            if b.active_animation
                .as_ref()
                .is_some_and(|a| a.player.bg_state() == (Some(3), 0))
            {
                let mut fb = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::BLACK,
                );
                b.draw(&mut fb);
                let art = firered_data::battle_bg::move_anim_bg(3).unwrap();
                assert_eq!(&fb.data[..4], &art.pixels[..4]);
                found = true;
                break;
            }
        }
        assert!(found);
    }
    #[test]
    fn disabled_animation_setting_pages_without_spawning_or_sound() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let mut b = session();
        b.anim_on = false;
        b.choose_action(&d, &c, 0, "PSYCHIC", 1);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        b.take_sfx_requests();
        let before = b.messages.len();
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
        assert!(b.active_animation.is_none());
        // Disabling move animation does not skip the independent healthbar
        // controller. The first press waits for that bar, then pages normally.
        assert_eq!(b.messages.len(), before);
        for _ in 0..64 {
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            b.update_ui(&d, &c, &input);
            assert!(b.active_animation.is_none());
            if b.messages.len() < before { break; }
        }
        assert_eq!(b.messages.len(), before - 1);
        assert!(!b
            .take_sfx_requests()
            .iter()
            .any(|se| se.source == crate::sfx::SfxSource::MoveAnim));
    }
}
