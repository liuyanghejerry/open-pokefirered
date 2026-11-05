//! General_SmokeballEscape's cloud sprites and AttackerFadeToInvisible task.
//! The imported script/affine tables run on the shared Sprite, BG and task pools.
use super::{ball::Coord, reaction::Reaction, sprites::Slot, Host, SpriteFunction, TaskFunction};
use firered_data::{
    move_anim_gfx::MoveAnimGfx, move_anims::AnimCmd, sprite_anims::AnimCmd as ImageCmd,
};

pub(super) const PINK_CLOUD: u16 = 10242;

impl Host<'_> {
    pub(super) fn smoke_cloud(&mut self, r: &mut Reaction, cmd: &AnimCmd) {
        let actor = self.state.animation_battlers[0];
        let reference = if cmd.arg(1) == 0 {
            actor
        } else {
            self.state.animation_battlers[1]
        };
        let reference = self.state.mon_sprites[usize::from(reference)];
        // A fainted battler can still be BS_ATTACKER at the use-next exit.
        // Its destroyed Sprite contributes sDummySprite's subpriority.
        let base = if reference < 64 {
            self.sprites.slot(reference).subpriority
        } else {
            255
        };
        let delta = cmd.arg(2) as i16;
        let delta = if delta >= 64 { delta - 64 } else { -delta };
        let template = MoveAnimGfx::shared()
            .template("gSmokeBallEscapeCloudSpriteTemplate")
            .unwrap();
        let mut s = Slot::new(
            template.w as u8,
            template.h as u8,
            self.coord(actor, Coord::X2),
            self.coord(actor, Coord::YPictureOffset),
            (i16::from(base) + delta).max(3) as u8,
        );
        s.priority = 2;
        s.sheet_start = self.sheet(PINK_CLOUD).unwrap();
        s.tile_num = s.sheet_start;
        s.palette = (4..16)
            .find(|&i| self.state.palette_tags[i] == PINK_CLOUD)
            .unwrap() as u8;
        s.matrix = Some(self.sprites.alloc_matrix());
        s.set_affine_double(true);
        // gDummySpriteAnimTable contains ANIM_END only (sprite.c).
        s.start_image(vec![ImageCmd::End]);
        let affine = &template.affine.as_ref().unwrap().variants;
        s.start_affine(affine[0].clone(), 0);
        let id = self.sprites.create(s);
        assert!(id < 64);
        self.sprites.animate_one(id); // CreateSpriteAndAnimate precedes the initializer.
        let dx = cmd.arg(4) as i16;
        let dx = if self.side(self.state.animation_battlers[1]) != 0 {
            dx.wrapping_neg()
        } else {
            dx
        };
        let s = self.sprites.slot_mut(id);
        s.data[0] = cmd.arg(6) as i16;
        let variant = cmd.arg(3) as usize;
        s.start_affine(affine[variant].clone(), variant);
        s.x = s.x.wrapping_add(dx);
        s.y = s.y.wrapping_add(cmd.arg(5) as i16);
        s.callback = SpriteFunction::SmokeCloud;
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn smoke_cloud_step(&mut self, id: u8) {
        let s = self.sprites.slot_mut(id);
        let before = s.data[0];
        s.data[0] = before.wrapping_sub(1);
        if before <= 0 {
            self.sprites.free_matrix(id);
            self.sprites.destroy(id);
            self.state.reaction.as_mut().unwrap().visual -= 1;
        }
    }

    pub(super) fn begin_attacker_fade(&mut self, r: &mut Reaction, priority: u8, delay: i16) {
        let task = self.create_task(TaskFunction::AttackerFade, priority);
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        d[0] = delay;
        d[1] = 16;
        self.state.backgrounds.bldalpha = 16;
        self.state.backgrounds.bldcnt = 0x3f40
            | if self.side(self.state.animation_battlers[0]) == 0 {
                4
            } else {
                2
            };
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn attacker_fade(&mut self, task: u8) {
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        if d[2] != i16::from(d[0] as u8) {
            d[2] = d[2].wrapping_add(1);
            return;
        }
        let blend_a = ((d[1] as u16 >> 8) as u8).wrapping_add(1);
        let blend_b = (d[1] as u8).wrapping_sub(1);
        d[1] = i16::from(blend_b) | (i16::from(blend_a) << 8);
        d[2] = 0;
        self.state.backgrounds.bldalpha = d[1] as u16;
        if blend_a == 16 {
            let id = self.state.mon_sprites[usize::from(self.state.animation_battlers[0])];
            if id < 64 {
                self.sprites.slot_mut(id).invisible = true;
            }
            self.tasks.pool.destroy(task);
            self.state.reaction.as_mut().unwrap().visual -= 1;
        }
    }
}
