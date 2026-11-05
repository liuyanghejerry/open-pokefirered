//! Player/OpponentHandleSwitchInAnim and their single-battler callbacks.
//! The opening's paired release has a different controller chain. This one
//! observes only the selected battler, even in a double battle.

use super::{ball, Controller, Host, Kind, SpriteFunction};
use ball::Services as BallServices;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    TryShiny,
    ShowHealthbox,
    ShowSubstitute,
    Sound,
}

/// Reads/writes the actual sprite, healthbox and sound owners. These calls
/// retain the native short-circuit and callback-install order.
pub(super) trait Services {
    fn tried_shiny(&self, b: u8) -> bool;
    fn ball_active(&self, b: u8) -> bool;
    fn controller_sprite_idle(&self, b: u8) -> bool;
    fn healthbox_idle(&self, b: u8) -> bool;
    fn shiny_finished(&self, b: u8) -> bool;
    fn behind_substitute(&self, b: u8) -> bool;
    fn special_active(&self, b: u8) -> bool;
    fn cry_playing(&mut self) -> bool;
    fn try_shiny(&mut self, b: u8);
    fn destroy_controller_sprite(&mut self, b: u8);
    fn update_healthbox(&mut self, b: u8);
    fn slide_healthbox(&mut self, b: u8);
    fn show_healthbox(&mut self, b: u8);
    fn copy_invisibility(&mut self, b: u8);
    fn clear_shiny_flags(&mut self, b: u8);
    fn free_shiny_graphics(&mut self);
    fn show_substitute(&mut self, b: u8);
    fn restore_bgm_volume(&mut self);
    fn low_hp_music(&mut self, b: u8);
    fn set_shadow(&mut self, b: u8);
    fn restart_mon_image(&mut self, b: u8);
    fn next(&mut self, b: u8, phase: Phase);
    fn complete(&mut self, b: u8);
}

pub(super) fn step(s: &mut impl Services, b: u8, kind: Kind, phase: Phase) {
    assert!(matches!(kind, Kind::Player | Kind::Opponent));
    match phase {
        Phase::TryShiny => {
            if !s.tried_shiny(b) && !s.ball_active(b) {
                s.try_shiny(b);
            }
            if s.controller_sprite_idle(b) && !s.ball_active(b) {
                s.destroy_controller_sprite(b);
                if kind == Kind::Player {
                    s.update_healthbox(b);
                    s.slide_healthbox(b);
                    s.show_healthbox(b);
                    s.copy_invisibility(b);
                } else {
                    s.set_shadow(b);
                }
                s.next(b, Phase::ShowHealthbox);
            }
        }
        Phase::ShowHealthbox if kind == Kind::Player => {
            if s.healthbox_idle(b) && s.shiny_finished(b) {
                s.clear_shiny_flags(b);
                s.free_shiny_graphics();
                if s.behind_substitute(b) {
                    s.show_substitute(b);
                }
                s.next(b, Phase::Sound);
            }
        }
        Phase::ShowHealthbox => {
            if s.shiny_finished(b) {
                s.clear_shiny_flags(b);
                s.free_shiny_graphics();
                s.restart_mon_image(b);
                s.update_healthbox(b);
                s.slide_healthbox(b);
                s.show_healthbox(b);
                s.copy_invisibility(b);
                s.next(b, Phase::ShowSubstitute);
            }
        }
        Phase::ShowSubstitute => {
            assert_eq!(kind, Kind::Opponent);
            if s.healthbox_idle(b) {
                if s.behind_substitute(b) {
                    s.show_substitute(b);
                }
                s.next(b, Phase::Sound);
            }
        }
        Phase::Sound => {
            if !s.special_active(b) && !s.cry_playing() {
                s.restore_bgm_volume();
                if kind == Kind::Player {
                    s.low_hp_music(b);
                }
                s.complete(b);
            }
        }
    }
}

impl Host<'_> {
    /// Cmd_switchinanim supplies dontClearSubstituteBit; only Baton Pass
    /// keeps the inherited doll through the real mon's ball animation.
    pub fn command_switch_in(&mut self, b: u8, party_index: u8, keep_substitute: bool) {
        let i = usize::from(b);
        self.state.active = b;
        let kind = self.state.kinds[i];
        assert!(matches!(kind, Kind::Player | Kind::Opponent));
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.buffer_party_indexes[i] = party_index;
        self.state.party_indexes[i] = party_index;
        if kind == Kind::Player {
            BallServices::clear_temp_species(self, b, keep_substitute);
            self.load_mon_picture(b);
        }
        ball::start_send_out(self, b, kind, keep_substitute);
        self.state.controllers[i] = Controller::SwitchIn(Phase::TryShiny);
    }

    /// Cmd_returntoball always emits TRUE: Roar already moved the target off
    /// screen. The ordinary shrinking recall is a different command argument.
    pub fn command_return_to_ball_immediate(&mut self, b: u8) {
        let i = usize::from(b);
        self.state.active = b;
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        let mon = self.state.mon_sprites[i];
        self.sprites.free_matrix(mon);
        self.sprites.destroy(mon);
        if self.state.kinds[i] == Kind::Opponent {
            let shadow = self.state.shadow_sprites[i];
            self.sprites.slot_mut(shadow).callback = SpriteFunction::SetInvisible;
        }
        self.hide_healthbox(b);
        self.buffer_exec_completed(b);
    }

    pub fn hide_healthbox(&mut self, b: u8) {
        let main = self.state.healthbox_sprites[usize::from(b)];
        let sprite = self.sprites.slot(main);
        let other = sprite.affine_param as u8;
        let bar = sprite.data[5] as u8;
        for id in [main, other, bar] {
            self.sprites.slot_mut(id).invisible = true;
        }
    }
}

impl Services for Host<'_> {
    fn tried_shiny(&self, b: u8) -> bool {
        self.state.health[usize::from(b)].tried_shiny
    }
    fn ball_active(&self, b: u8) -> bool {
        self.state.health[usize::from(b)].ball_active
    }
    fn controller_sprite_idle(&self, b: u8) -> bool {
        self.sprites
            .slot(self.state.controller_sprites[usize::from(b)])
            .callback
            == SpriteFunction::Dummy
    }
    fn healthbox_idle(&self, b: u8) -> bool {
        self.healthbox_callback_dummy(b)
    }
    fn shiny_finished(&self, b: u8) -> bool {
        self.state.health[usize::from(b)].finished_shiny
    }
    fn behind_substitute(&self, b: u8) -> bool {
        self.state.behind_substitute[usize::from(b)]
    }
    fn special_active(&self, b: u8) -> bool {
        self.state.health[usize::from(b)].special_active
    }
    fn cry_playing(&mut self) -> bool {
        self.sfx.native_cry_playing_or_clear_songs()
    }
    fn try_shiny(&mut self, b: u8) {
        Host::try_shiny(self, b);
    }
    fn destroy_controller_sprite(&mut self, b: u8) {
        self.sprites
            .destroy(self.state.controller_sprites[usize::from(b)]);
    }
    fn update_healthbox(&mut self, b: u8) {
        Host::update_healthbox(self, b);
    }
    fn slide_healthbox(&mut self, b: u8) {
        self.start_healthbox_slide(b);
    }
    fn show_healthbox(&mut self, b: u8) {
        Host::show_healthbox(self, b);
    }
    fn copy_invisibility(&mut self, b: u8) {
        let i = usize::from(b);
        self.state.battler_invisible[i] = self.sprites.slot(self.state.mon_sprites[i]).invisible;
    }
    fn clear_shiny_flags(&mut self, b: u8) {
        let health = &mut self.state.health[usize::from(b)];
        health.tried_shiny = false;
        health.finished_shiny = false;
    }
    fn free_shiny_graphics(&mut self) {
        self.free_sheet(10233);
        self.free_palette_tag(10233);
    }
    fn show_substitute(&mut self, b: u8) {
        self.start_recall_special(b, "Special_MonToSubstitute");
    }
    fn restore_bgm_volume(&mut self) {
        self.sfx.set_bgm_volume(256);
    }
    fn low_hp_music(&mut self, b: u8) {
        Host::low_hp_music(self, b);
    }
    fn set_shadow(&mut self, b: u8) {
        Host::set_shadow(self, b);
    }
    fn restart_mon_image(&mut self, b: u8) {
        let mon = self.state.mon_sprites[usize::from(b)];
        BallServices::start_image_anim(self, mon, 0);
    }
    fn next(&mut self, b: u8, phase: Phase) {
        self.state.controllers[usize::from(b)] = Controller::SwitchIn(phase);
    }
    fn complete(&mut self, b: u8) {
        self.buffer_exec_completed(b);
    }
}

#[cfg(test)]
#[path = "switch_in_tests.rs"]
mod tests;
