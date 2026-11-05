//! OpponentHandleLoadMonSprite, SpriteCB_EnemyMon and its live callbacks.
//! The same OBJ, palette, healthbox, cry and shiny owners serve later turns.
use super::{ball, ball_host, sprites::Slot, Controller, Host, SpriteFunction};
use crate::fade::FadeColor;
use firered_data::sprite_anims::AnimCmd;

#[cfg(test)]
#[path = "wild_intro_tests.rs"]
mod tests;

impl Host<'_> {
    pub fn command_load_wild_mon(&mut self, b: u8) {
        assert_eq!(self.side(b), 1);
        let i = usize::from(b);
        self.load_mon_picture(b);
        let species = self.mon(self.party_mon(b)).species_data().to_owned();
        let species_id = self.state.species_id(&species);
        let mut sprite = Slot::new(
            64,
            64,
            self.coord(b, ball::Coord::X2),
            self.coord(
                b,
                if self.state.flags.ghost() {
                    ball::Coord::Y // GetGhostSpriteDefault_Y
                } else {
                    ball::Coord::DefaultY
                },
            ),
            40,
        );
        sprite.using_sheet = false;
        sprite.frame_bytes = 2048;
        sprite.image_bank = Some(b);
        sprite.palette = b;
        sprite.priority = 2;
        sprite.matrix = Some(self.sprites.alloc_matrix());
        sprite.start_affine(ball_host::affine(ball::Affine::MonNormal), 0);
        sprite.start_image(vec![
            AnimCmd::frame(i16::from(self.state.forms[i]), 1),
            AnimCmd::End,
        ]);
        sprite.x2 = -240;
        sprite.data[0] = i16::from(b);
        sprite.data[2] = species_id as i16;
        sprite.callback = SpriteFunction::WildMonStart;
        self.state.mon_sprites[i] = self.sprites.create(sprite);
        if self.state.flags.ghost() {
            // OpponentHandleLoadMonSprite bypasses TryShinyAnimation, including
            // when the concealed party member happens to have a shiny PID.
            self.state.health[i].tried_shiny = true;
            self.state.health[i].finished_shiny = true;
        } else {
            self.set_shadow(b);
        }
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[i] = Controller::WildMonShiny;
    }

    pub(super) fn wild_intro_sprite(&mut self, id: u8) {
        match self.sprites.slot(id).callback {
            SpriteFunction::WildMonStart => {
                self.sprites.slot_mut(id).callback = SpriteFunction::WildMonSlide;
                // Battle starts in form0; the source's StartSpriteAnimIfDifferent(0)
                // does not restart an already selected image animation.
                self.palettes.begin_normal(
                    0x20000,
                    0,
                    10,
                    10,
                    FadeColor::Rgb555(8 | 8 << 5 | 8 << 10),
                );
            }
            SpriteFunction::WildMonSlide => {
                if self.state.intro_slide_active {
                    return;
                }
                let sprite = self.sprites.slot_mut(id);
                sprite.x2 = sprite.x2.wrapping_add(2);
                if sprite.x2 == 0 {
                    sprite.callback = SpriteFunction::WildMonHealthbox;
                    let species = self.state.species_name(sprite.data[2] as u16).to_owned();
                    self.sfx
                        .cry(&species, firered_data::cries::CryMode::Normal, 25);
                }
            }
            SpriteFunction::WildMonHealthbox => {
                if !self.sprites.slot(id).image.ended() {
                    return;
                }
                let b = self.sprites.slot(id).data[0] as u8;
                self.start_healthbox_slide(b);
                self.show_healthbox(b);
                self.sprites.slot_mut(id).callback = SpriteFunction::IdleMon;
                self.palettes.begin_normal(
                    0x20000,
                    0,
                    10,
                    0,
                    FadeColor::Rgb555(8 | 8 << 5 | 8 << 10),
                );
            }
            _ => unreachable!("wild intro sprite callback"),
        }
    }

    pub(super) fn wild_intro_controller(&mut self, b: u8) {
        let i = usize::from(b);
        let sprite = self.sprites.slot(self.state.mon_sprites[i]);
        if !sprite.image.ended() || sprite.x2 != 0 {
            return;
        }
        if !self.state.health[i].tried_shiny {
            self.try_shiny(b);
        } else if self.state.health[i].finished_shiny {
            self.state.health[i].tried_shiny = false;
            self.state.health[i].finished_shiny = false;
            self.free_sheet(10233);
            self.free_palette_tag(10233);
            self.buffer_exec_completed(b);
        }
    }
}
