//! The ghost scripts' ShakeMon2, StretchTargetUp, palette and sweat callbacks.
//! These callbacks mutate the actual battler sprites and shared task data.
use super::{ball::Coord, reaction::Reaction, sprites::Slot, Host, SpriteFunction, TaskFunction};
use crate::fade::FadeColor;
use firered_data::{
    move_anim_gfx::MoveAnimGfx, move_anims::AnimCmd, sprite_anims::AnimCmd as ImageCmd,
};

pub(super) const SWEAT: u16 = 10273;

impl Host<'_> {
    pub(super) fn fear_visual(&mut self, r: &mut Reaction, name: &str, cmd: &AnimCmd) {
        let task = self.create_task(
            match name {
                "AnimTask_ShakeMon2" => TaskFunction::ShakeMon,
                "AnimTask_StretchTargetUp" => TaskFunction::StretchMon,
                _ => unreachable!("registered fear task"),
            },
            cmd.arg(1) as u8,
        );
        if name == "AnimTask_ShakeMon2" {
            assert_eq!(cmd.arg(2), 1, "these scripts shake ANIM_TARGET");
            let id = self.state.mon_sprites[usize::from(self.state.animation_battlers[1])];
            let s = self.sprites.slot_mut(id);
            s.x2 = cmd.arg(3) as i16;
            s.y2 = cmd.arg(4) as i16;
            let d = &mut self.tasks.pool.slots[usize::from(task)].data;
            d[0] = i16::from(id);
            d[1] = cmd.arg(5) as i16;
            d[2] = cmd.arg(6) as i16;
            d[3] = d[2];
            d[4] = s.x2;
            d[5] = s.y2;
            // The initializer calls the step before Cmd increments visual.
            assert!(!self.shake_mon_step(task));
        } else {
            assert!(!self.stretch_mon_step(task));
        }
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn fear_sprite(
        &mut self,
        r: &mut Reaction,
        cmd: &AnimCmd,
        random: &mut dyn FnMut() -> u16,
    ) {
        let name = cmd.args()[0].sym().unwrap();
        let actor = if cmd.arg(1) == 0 {
            self.state.animation_battlers[0]
        } else {
            self.state.animation_battlers[1]
        };
        let base = self
            .sprites
            .slot(self.state.mon_sprites[usize::from(actor)])
            .subpriority;
        let delta = cmd.arg(2) as i16;
        let delta = if delta >= 64 { delta - 64 } else { -delta };
        let mut sprite = Slot::new(
            8,
            8,
            self.coord(actor, Coord::X2),
            self.coord(actor, Coord::YPictureOffset),
            (i16::from(base) + delta).max(3) as u8,
        );
        sprite.priority = 2;
        sprite.start_image(vec![ImageCmd::frame(0, 1), ImageCmd::End]);
        if name == "gSimplePaletteBlendSpriteTemplate" {
            let selector = cmd.arg(3);
            let mut mask = 0u32;
            if selector & 1 != 0 {
                // F_PAL_BG covers battle terrain / BG banks 1..=5.
                mask |= 0b0011_1110;
            }
            if selector & 2 != 0 {
                mask |= 1 << (16 + self.state.animation_battlers[0]);
            }
            if selector & 4 != 0 {
                mask |= 1 << (16 + self.state.animation_battlers[1]);
            }
            assert!(mask != 0, "unadmitted F_PAL selector {selector}");
            self.palettes.begin_normal(
                mask,
                cmd.arg(4) as i8,
                cmd.arg(5) as u8,
                cmd.arg(6) as u8,
                FadeColor::Rgb555(cmd.arg(7) as u16),
            );
            sprite.invisible = true;
            sprite.callback = SpriteFunction::SimplePaletteBlend;
        } else {
            assert_eq!(name, "gSprayWaterDropletSpriteTemplate");
            let template = MoveAnimGfx::shared().template(name).unwrap();
            assert_eq!((template.w, template.h), (8, 8));
            sprite.sheet_start = self.sheet(SWEAT).unwrap();
            sprite.tile_num = sprite.sheet_start;
            sprite.palette = (4..16)
                .find(|&i| self.state.palette_tags[i] == SWEAT)
                .unwrap() as u8;
            let v1 = (random() & 0x1ff) as i16;
            let v2 = (random() & 0x7f) as i16;
            sprite.data[0] = if v1 & 1 != 0 { 736 + v1 } else { 736 - v1 };
            sprite.data[1] = if v2 & 1 != 0 { 896 + v2 } else { 896 - v2 };
            sprite.data[2] = cmd.arg(3) as i16;
            let target = if cmd.arg(4) == 0 {
                self.state.animation_battlers[0]
            } else {
                self.state.animation_battlers[1]
            };
            sprite.x = self.coord(target, Coord::X);
            sprite.y = self.coord(target, Coord::Y) + 32;
            sprite.callback = SpriteFunction::SprayWaterDroplet;
        }
        let id = self.sprites.create(sprite);
        assert!(id < 64);
        // CreateSpriteAndAnimate initializes the image before the callback
        // writes matrixNum's non-affine horizontal-flip bit.
        self.sprites.animate_one(id);
        if name == "gSprayWaterDropletSpriteTemplate" && cmd.arg(3) != 0 {
            self.sprites.slot_mut(id).oam_hflip = true;
        }
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn fear_sprite_step(&mut self, id: u8) {
        let done = if self.sprites.slot(id).callback == SpriteFunction::SimplePaletteBlend {
            !self.palettes.active()
        } else {
            let s = self.sprites.slot_mut(id);
            let dx = s.data[0] >> 8;
            s.x2 = s.x2.wrapping_add(if s.data[2] == 0 { dx } else { -dx });
            s.y2 = s.y2.wrapping_sub(s.data[1] >> 8);
            s.data[1] = s.data[1].wrapping_sub(32);
            s.data[0] = s.data[0].max(0);
            s.data[3] = s.data[3].wrapping_add(1);
            s.data[3] == 31
        };
        if done {
            self.sprites.destroy(id);
            self.state.reaction.as_mut().unwrap().visual -= 1;
        }
    }

    pub(super) fn fear_task(&mut self, task: u8, function: TaskFunction) {
        let done = match function {
            TaskFunction::ShakeMon => self.shake_mon_step(task),
            TaskFunction::StretchMon => self.stretch_mon_step(task),
            _ => unreachable!("registered fear task"),
        };
        if done {
            self.tasks.pool.destroy(task);
            self.state.reaction.as_mut().unwrap().visual -= 1;
        }
    }

    fn shake_mon_step(&mut self, task: u8) -> bool {
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        if d[3] != 0 {
            d[3] = d[3].wrapping_sub(1);
            return false;
        }
        let s = self.sprites.slot_mut(d[0] as u8);
        s.x2 = if s.x2 == d[4] { -d[4] } else { d[4] };
        s.y2 = if s.y2 == d[5] { -d[5] } else { d[5] };
        d[3] = d[2];
        d[1] = d[1].wrapping_sub(1);
        if d[1] == 0 {
            s.x2 = 0;
            s.y2 = 0;
        }
        d[1] == 0
    }

    fn stretch_mon_step(&mut self, task: u8) -> bool {
        let actor = self.state.animation_battlers[1];
        let id = self.state.mon_sprites[usize::from(actor)];
        // GetBattlerYDeltaFromSpriteId uses the species table, including a
        // transformSpecies override, rather than the sprite's current Y.
        let mon = self.mon(self.party_mon(actor));
        let transformed = self.state.transform_species[usize::from(actor)];
        let species = if transformed == 0 {
            mon.species_data()
        } else {
            self.state.species_name(transformed)
        };
        let (coords, _) = firered_data::battle_bg::mon_coords(self.state.graphics_source(species));
        let height = 64
            - 2 * i32::from(if self.side(actor) == 0 {
                coords.back_y
            } else {
                coords.front_y
            });
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        d[0] = d[0].wrapping_add(1);
        let sprite = self.sprites.slot_mut(id);
        let matrix = usize::from(sprite.matrix.expect("battler affine matrix"));
        if d[0] == 1 {
            d[7] = 0;
            d[8] = 0;
            d[9] = 0;
            d[15] = i16::from(id);
            d[10] = 256;
            d[11] = 256;
            d[12] = 0;
            sprite.affine.as_mut().unwrap().paused = true;
            sprite.set_affine_double(true);
            sprite.semi_transparent = false;
            sprite.invisible = false;
            sprite.x2 = 4;
            return false;
        }
        sprite.x2 = -sprite.x2;
        if d[7] == 2 {
            sprite.x2 = 0;
            sprite.y2 = 0;
            sprite.set_affine_double(false);
            sprite.semi_transparent = false;
            sprite.affine.as_mut().unwrap().paused = false;
            self.sprites.matrices[matrix] = [256, 0, 0, 256];
            return true;
        }
        // sAffineAnims_StretchBattlerUp: (10,-13,0,10),(-10,13,0,10),END.
        let sign = if d[7] == 0 { 1 } else { -1 };
        d[10] += sign * 10;
        d[11] -= sign * 13;
        sprite.y2 = ((height - ((height << 8) / i32::from(d[11])).min(128)) / 2) as i16;
        self.sprites.matrices[matrix] = [d[10], 0, 0, d[11]];
        d[8] += 1;
        if d[8] >= 10 {
            d[8] = 0;
            d[7] += 1;
        }
        false
    }
}
