use super::*;

/// The three priority-8 tasks from src/ss_anne.c. Sprite callbacks have
/// independent lifetimes and belong to the shared field sprite array.
#[derive(Debug, Clone)]
pub struct SsAnneDeparture {
    pub hold: u32,
    pub slide: u32,
    pub smoke: u32,
    pub finishing: bool,
    pub boat_px: Option<f32>,
}

impl SsAnneDeparture {
    pub const HOLD: u32 = 50;
    pub const TAIL: u32 = 40;
    pub const SMOKE_EVERY: u32 = 70;
    pub const OFF_SCREEN: f32 = -120.0;
    pub const WAKE_STEPS: u32 = 22;
    pub const SMOKE_STEPS: [(usize, u32); 4] = [(0, 10), (1, 20), (2, 20), (3, 30)];
    /// END is observed by SmokeSpriteCallback on the following sprite pass.
    pub const SMOKE_LIFE: u32 = 82;

    pub fn boat_x2(&self) -> f32 { -((self.slide / 5) as f32) }
    pub fn puff_x2(age: u32) -> f32 { (age / 4) as f32 }

    /// Age counts completed callbacks, including the birth frame's BeginAnim.
    pub fn puff_art(age: u32) -> Option<usize> {
        match age {
            0..=10 => Some(0), 11..=30 => Some(1),
            31..=50 => Some(2), 51..=81 => Some(3), _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind { Wake, Smoke }

#[derive(Debug, Clone)]
pub(super) struct DepartureSprite {
    pub sprite_id: u8,
    pub kind: Kind,
    /// Screen centre captured by CreateSprite, before the hull's x2 write.
    pub x: i16,
    pub age: u32,
}

impl DepartureSprite {
    pub(super) fn x2(&self) -> i16 {
        match self.kind {
            Kind::Wake => (self.age / 6).min(SsAnneDeparture::WAKE_STEPS) as i16,
            Kind::Smoke => (self.age / 4) as i16,
        }
    }
    pub(super) fn y(&self) -> i32 { if self.kind == Kind::Wake {109} else {78} }
    pub(super) fn priority(&self) -> u8 { if self.kind == Kind::Wake {2} else {0} }
    pub(super) fn subpriority(&self) -> i32 { if self.kind == Kind::Wake {255} else {8} }
    pub(super) fn bounds(&self) -> (i32, i32, i32, i32) {
        let height = if self.kind == Kind::Wake {32} else {16};
        (i32::from(self.x) + i32::from(self.x2()) - 8, self.y() - height / 2, 16, height)
    }
    /// (command index, delay, tile offset, animEnded), after AnimateSprite.
    pub(super) fn animation(&self) -> (u32, u32, u32, bool) {
        if self.kind == Kind::Wake {
            let t = self.age.saturating_sub(1) % 24;
            (t / 12, 11 - t % 12, (t / 12) * 8, false)
        } else {
            let cmd = SsAnneDeparture::puff_art(self.age).unwrap_or(3) as u32;
            let end = [10u32, 30, 50, 80][cmd as usize];
            (cmd, end.saturating_sub(self.age), cmd * 4, self.age >= 81)
        }
    }
    /// Original sprite callback precedes its image-animation interpreter.
    pub(super) fn callback(&mut self, hull: i16) -> bool {
        self.age += 1;
        match self.kind {
            Kind::Wake => {
                self.x = hull.wrapping_add(80);
                i32::from(self.x) + i32::from(self.x2()) >= -18
            }
            Kind::Smoke => self.age < SsAnneDeparture::SMOKE_LIFE,
        }
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        let (cmd, delay, tile, ended) = self.animation();
        let (x, y, _, _) = self.bounds();
        let data0 = if self.kind == Kind::Wake {self.age.min(132)} else {self.age};
        serde_json::json!([self.sprite_id, if self.kind == Kind::Wake {1} else {2},
            self.x, self.y(), self.x2(), 0, data0, cmd, delay, tile, u8::from(ended),
            self.priority(), 10, self.subpriority(), x, y])
    }
}

impl FireRedGame {
    fn ss_anne_hull(&self) -> Option<(usize, i16)> {
        let (i, n) = self.npcs.iter().enumerate().find(|(_, n)| n.sprite_name == "ss_anne")?;
        Some((i, (n.px.round() as i32 + 8 + i32::from(n.sprite_x2)
            - self.camera.position.x.round() as i32) as i16))
    }

    pub(super) fn start_ss_anne_departure(&mut self) {
        let Some((i, _)) = self.ss_anne_hull() else {
            self.note_script_gap("ss_anne_missing_hull");
            return;
        };
        self.sfx.play(firered_data::sfx::SE_SS_ANNE_HORN);
        self.ss_anne = Some(SsAnneDeparture {hold: 50, slide: 0, smoke: 0,
            finishing: false, boat_px: Some(self.npcs[i].px)});
    }

    fn create_ss_anne_sprite(&mut self, kind: Kind, x: i16) {
        if kind == Kind::Smoke && x < -32 {return;}
        let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::SsAnne, false) else {
            if kind == Kind::Wake {self.note_script_gap("ss_anne_wake_sprite_pool_full");}
            return;
        };
        self.ss_anne_sprites.push(DepartureSprite {sprite_id, kind, x, age: 0});
    }

    pub(super) fn tick_ss_anne_task(&mut self) {
        let Some(mut task) = self.ss_anne.take() else {return;};
        if task.finishing {
            task.hold -= 1;
            if task.hold == 0 {return;} // DestroyTask + ScriptContext_Enable
        } else if task.hold != 0 {
            task.hold -= 1;
            if task.hold == 0 {
                if let Some((_, hull)) = self.ss_anne_hull() {
                    self.create_ss_anne_sprite(Kind::Wake, hull.wrapping_add(80));
                }
            }
        } else if let Some((i, hull)) = self.ss_anne_hull() {
            task.slide += 1;
            task.smoke += 1;
            if task.smoke == SsAnneDeparture::SMOKE_EVERY {
                task.smoke = 0;
                self.create_ss_anne_sprite(Kind::Smoke, hull.wrapping_add(49));
            }
            // Both smoke creation and the threshold read the previous x2.
            if hull < -120 {
                self.sfx.play(firered_data::sfx::SE_SS_ANNE_HORN);
                task.finishing = true;
                task.hold = SsAnneDeparture::TAIL;
            } else {
                self.npcs[i].sprite_x2 = task.boat_x2() as i16;
            }
        }
        self.ss_anne = Some(task);
    }

    pub(super) fn tick_ss_anne_sprite(&mut self, sprite_id: u8) {
        let hull = self.ss_anne_hull().map_or(0, |(_, x)| x);
        if let Some(i) = self.ss_anne_sprites.iter().position(|s| s.sprite_id == sprite_id) {
            if !self.ss_anne_sprites[i].callback(hull) {
                self.ss_anne_sprites.remove(i);
                self.release_field_effect_sprite(sprite_id, FieldSpriteOwner::SsAnne);
            }
        }
    }

    pub(super) fn draw_ss_anne_sprite(&self, fb: &mut FrameBuffer, i: usize) {
        let s = &self.ss_anne_sprites[i];
        let (x0, y0, w, h) = s.bounds();
        let (gfx, pal) = if s.kind == Kind::Wake {
            (firered_data::ss_anne_gen::WAKE_TILES, &firered_data::ss_anne_gen::WAKE_PALETTE)
        } else {(firered_data::ss_anne_gen::SMOKE_TILES, &firered_data::ss_anne_gen::SMOKE_PALETTE)};
        let base = s.animation().2 as usize * 32;
        for y in 0..h {for x in 0..w {
            let (px, py) = (x0 + x, y0 + y);
            if !(0..SCREEN_W).contains(&px) || !(0..SCREEN_H).contains(&py) {continue;}
            let byte = gfx[base + (y * w + x) as usize / 2];
            let index = if x % 2 == 0 {byte >> 4} else {byte & 15};
            if index != 0 {
                let c = pal[index as usize];
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }}
    }
}

#[cfg(test)]
mod tests;
