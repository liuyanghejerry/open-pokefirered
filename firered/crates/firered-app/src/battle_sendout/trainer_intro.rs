//! DrawTrainerPic and SpriteCB_TrainerSlideIn for ordinary non-link trainers.
//! Background-transition setup remains a separate admission boundary; the
//! sprite callback still observes the original intro-slide gate.
use super::{assets, ball, ball_host, sprites::Slot, Controller, Host, SpriteFunction};
use firered_data::sprite_anims::AnimCmd;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
struct Trainer {
    id: u16,
    key: String,
    size: u8,
}
fn trainers() -> &'static BTreeMap<String, Trainer> {
    static TABLE: OnceLock<BTreeMap<String, Trainer>> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../assets/battle_sendout_native/trainers.json"
        ))
        .expect("native trainer identity table")
    })
}

#[cfg(test)]
#[path = "trainer_intro_tests.rs"]
mod tests;

impl Host<'_> {
    pub fn seed_double_intro(&mut self) {
        assert!(self.state.flags.trainer() && !self.state.flags.multi());
        self.seed_double_interface();
        for b in 0..4 {
            self.create_healthbox(b);
            self.update_healthbox(b);
        }
        for b in [1, 3] {
            self.create_enemy_shadow(b);
        }
    }

    pub fn command_draw_trainer(&mut self, b: u8, front: Option<&str>) {
        let player = self.side(b) == 0;
        let mut sprite = Slot::new(
            64,
            64,
            if player { 80 } else { 176 },
            if player { 80 } else { 40 },
            if player { 30 } else { 40 },
        );
        sprite.using_sheet = false;
        sprite.frame_bytes = 2048;
        sprite.priority = 2;
        sprite.matrix = Some(self.sprites.alloc_matrix());
        sprite.start_affine(ball_host::affine(ball::Affine::MonNormal), 0);
        sprite.callback = SpriteFunction::TrainerSlideIn;
        sprite.x2 = if player { 240 } else { -240 };
        sprite.data[0] = if player { -2 } else { 2 };
        let front_tile = if player {
            let key = if self.state.player_gender == 0 {
                "trainer_back/red"
            } else {
                "trainer_back/leaf"
            };
            sprite.frames = assets::art(key)
                .chunks_exact(2048)
                .map(<[u8]>::to_vec)
                .collect();
            sprite.palette = b;
            sprite.start_image(vec![AnimCmd::frame(0, 1), AnimCmd::End]);
            self.palettes
                .load(256 + usize::from(b) * 16, &assets::palette(key));
            None
        } else {
            let name = front.unwrap_or("TRAINER_PIC_YOUNGSTER");
            let (tag, size, tiles, palette) = if let Some(trainer) = trainers().get(name) {
                (
                    trainer.id,
                    trainer.size,
                    assets::art(&trainer.key).to_vec(),
                    assets::palette(&trainer.key),
                )
            } else {
                // Authored indexed portraits use the existing content owner.
                let picture = firered_data::battle_bg::trainer_pic(name).expect("trainer portrait");
                let art = assets::indexed_picture(picture.pixels);
                (0x8000, 8, art.frames[0].clone(), art.palette)
            };
            sprite.y = (8 - i16::from(size)) * 4 + 40;
            let tile = self.load_tagged_sheet(tag, &tiles);
            sprite.palette = self.load_palette(tag, &palette);
            sprite.affine_param = tag;
            Some(tile)
        };
        let id = self.sprites.create(sprite);
        if let Some(tile) = front_tile {
            let sprite = self.sprites.slot_mut(id);
            // The front uses a tagged sheet while retaining the template's
            // private allocation. FreeOpponent restores it before DestroySprite.
            sprite.data[5] = sprite.tile_num as i16;
            sprite.tile_num = tile;
        }
        self.state.mon_sprites[usize::from(b)] = id;
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[usize::from(b)] = Controller::TrainerSlide;
    }

    pub(super) fn trainer_slide_sprite(&mut self, id: u8) {
        if self.state.intro_slide_active {
            return;
        }
        let sprite = self.sprites.slot_mut(id);
        sprite.x2 = sprite.x2.wrapping_add(sprite.data[0]);
        if sprite.x2 == 0 {
            sprite.callback = SpriteFunction::Dummy;
        }
    }
}
