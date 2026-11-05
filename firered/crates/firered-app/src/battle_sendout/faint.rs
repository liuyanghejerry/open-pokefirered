//! Native faint controllers and sprite callbacks. The script owns cry/pause
//! and party writes; this owner frees the actual mon OBJ and hides its box.
use super::{ball::Services, Controller, Host, SpriteFunction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    WaitSpecial,
    WaitSprite,
}

impl Host<'_> {
    pub fn command_faint_cry(&mut self, b: u8) {
        let species = self.mon(self.party_mon(b)).species.clone();
        self.sfx.cry(
            &species,
            firered_data::cries::CryMode::Faint,
            if self.side(b) == 0 { -25 } else { 25 },
        );
        self.buffer_exec_completed(b);
    }

    /// Player/OpponentHandleFaintAnimation state 0: restore the real mon
    /// from a passed substitute before the faint sprite callback can begin.
    pub fn command_faint(&mut self, b: u8) {
        if self.state.behind_substitute[usize::from(b)] {
            self.start_recall_special(b, "Special_SubstituteToMon");
        }
        self.state.controllers[usize::from(b)] = Controller::Faint(Phase::WaitSpecial);
    }

    pub(super) fn step_faint(&mut self, b: u8, phase: Phase) {
        let id = self.state.mon_sprites[usize::from(b)];
        match phase {
            Phase::WaitSpecial => {
                if self.state.health[usize::from(b)].special_active {
                    return;
                }
                let player = self.side(b) == 0;
                if player {
                    self.low_hp_music(b);
                }
                self.sfx
                    .play_panned(firered_data::sfx::SE_FAINT, if player { -64 } else { 63 });
                let sprite = self.sprites.slot_mut(id);
                if player {
                    sprite.data[1] = 0;
                    sprite.data[2] = 5;
                    sprite.callback = SpriteFunction::FaintPlayerSlide;
                } else {
                    sprite.callback = SpriteFunction::FaintOpponentStart;
                }
                self.state.controllers[usize::from(b)] = Controller::Faint(Phase::WaitSprite);
            }
            Phase::WaitSprite => {
                let sprite = self.sprites.slot(id);
                let done = if self.side(b) == 0 {
                    sprite.y.wrapping_add(sprite.y2) > 160
                } else {
                    !sprite.in_use
                };
                if !done {
                    return;
                }
                if self.side(b) == 0 {
                    self.sprites.free_matrix(id);
                    self.sprites.destroy(id);
                }
                self.hide_healthbox(b);
                self.buffer_exec_completed(b);
            }
        }
    }

    pub(super) fn faint_sprite(&mut self, id: u8) {
        let b = self.sprites.slot(id).data[0] as u8;
        match self.sprites.slot(id).callback {
            SpriteFunction::FaintPlayerSlide => {
                let sprite = self.sprites.slot_mut(id);
                sprite.x2 = sprite.x2.wrapping_add(sprite.data[1]);
                sprite.y2 = sprite.y2.wrapping_add(sprite.data[2]);
            }
            SpriteFunction::FaintOpponentStart => {
                let species = if self.state.transform_species[usize::from(b)] != 0 {
                    self.state.transform_species[usize::from(b)]
                } else {
                    self.sprites.slot(id).data[2] as u16
                };
                let name = self.state.species_name(species);
                let source = self.state.graphics_source(name);
                let offset = if source == "UNOWN" {
                    let pid = self.mon(self.party_mon(b)).personality;
                    let form = (((pid & 0x03000000) >> 18)
                        | ((pid & 0x00030000) >> 12)
                        | ((pid & 0x00000300) >> 6)
                        | (pid & 3))
                        % 28;
                    let key = match form {
                        0 => "UNOWN".into(),
                        26 => "UNOWN_EMARK".into(),
                        27 => "UNOWN_QMARK".into(),
                        n => format!("UNOWN_{}", char::from(b'A' + n as u8)),
                    };
                    firered_data::battle_bg::mon_coords(&key).0.front_y
                } else if source == "CASTFORM" {
                    [17, 9, 9, 8][usize::from(self.state.forms[usize::from(b)])]
                } else {
                    firered_data::battle_bg::mon_coords(source).0.front_y
                };
                let sprite = self.sprites.slot_mut(id);
                sprite.data[3] = 8 - offset as i16 / 8;
                sprite.data[4] = 1;
                sprite.callback = SpriteFunction::FaintOpponentErase;
            }
            SpriteFunction::FaintOpponentErase => {
                let sprite = self.sprites.slot_mut(id);
                sprite.data[4] = sprite.data[4].wrapping_sub(1);
                if sprite.data[4] != 0 {
                    return;
                }
                sprite.data[4] = 2;
                sprite.y2 = sprite.y2.wrapping_add(8);
                sprite.data[3] = sprite.data[3].wrapping_sub(1);
                if sprite.data[3] < 0 {
                    self.sprites.free_matrix(id);
                    self.sprites.destroy(id);
                } else {
                    let row = sprite.data[3] as usize;
                    let bank = usize::from(sprite.image_bank.expect("native mon image bank"));
                    let form = self.state.forms[usize::from(b)];
                    self.sprites.image_banks[bank][usize::from(form)][row * 256..(row + 1) * 256]
                        .fill(0);
                    self.start_image_anim(id, form);
                }
            }
            _ => unreachable!("faint sprite callback"),
        }
    }
}

#[cfg(test)]
#[path = "faint_tests.rs"]
mod tests;
