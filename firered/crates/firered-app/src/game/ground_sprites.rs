//! Ground-effect sprites created by ObjectEvent spawn and step callbacks.
use super::*;
use firered_data::object_ground::Phase;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Image {
    Footprint { bike: bool, direction: u8 },
    Reflection { owner: ObjectSlotOwner, ice: bool },
    Spring(ObjectSlotOwner),
}

#[derive(Clone, Copy)]
pub(super) struct GroundSprite {
    image: Image,
    pub sprite_id: u8,
    tile: (i32, i32),
    age: u8,
    pub priority: u8,
}

#[derive(Default)]
pub(super) struct GroundSprites {
    pub sprites: Vec<GroundSprite>,
    callbacks: u64,
    previous_step: [Option<u8>; 16],
    pub water_frame: u8,
}

impl GroundSprites {
    pub fn begin_frame(&mut self) {
        self.callbacks = 0;
    }
    pub fn mark(&mut self, id: u8) {
        self.callbacks |= 1u64 << id;
    }
}

impl FireRedGame {
    fn ground_graphics(&self, owner: ObjectSlotOwner) -> u8 {
        match owner {
            ObjectSlotOwner::Player => self.player_graphics_id(),
            ObjectSlotOwner::Npc(i) => self.npcs[i].graphics_id.unwrap_or(16),
            ObjectSlotOwner::Camera(_) => 18,
        }
    }

    fn add_ground_sprite(&mut self, image: Image, tile: (i32, i32), priority: u8) {
        if let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::Ground, true) {
            self.ground_sprites.sprites.push(GroundSprite {
                image,
                sprite_id,
                tile,
                priority,
                age: 0,
            });
        }
    }

    pub(super) fn update_ground_sprites(
        &mut self,
        owner: ObjectSlotOwner,
        slot: usize,
        phase: Phase,
        current: (i32, i32),
        previous: (i32, i32),
        previous_behavior: u8,
    ) {
        if matches!(owner, ObjectSlotOwner::Camera(_)) {
            return;
        }
        if phase != Phase::Finish {
            // The FireRed footprint probe is one column wide and two rows deep.
            let surface = (1..=2)
                .flat_map(|dy| [current, previous].map(|(x, y)| (x, y + dy)))
                .map(|(x, y)| {
                    virtual_grid_behavior(&self.map, &self.events, &self.registry, x, y) as u8
                })
                .find(|b| matches!(b, 0x10 | 0x16 | 0x1a | 0x1b | 0x23));
            let reflected = self
                .ground_sprites
                .sprites
                .iter()
                .position(|s| matches!(s.image, Image::Reflection {owner: o,..} if o == owner));
            match (surface, reflected) {
                (Some(b), None) => self.add_ground_sprite(
                    Image::Reflection {
                        owner,
                        ice: b == 0x23,
                    },
                    current,
                    3,
                ),
                (None, Some(i)) => self.remove_ground_sprite(i),
                _ => (),
            }
        }
        let spring = self
            .ground_sprites
            .sprites
            .iter()
            .position(|s| s.image == Image::Spring(owner));
        match (self.object_ground[slot].in_hot_springs, spring) {
            (true, None) => {
                self.add_ground_sprite(Image::Spring(owner), current, self.object_priority(owner))
            }
            (false, Some(i)) => self.remove_ground_sprite(i),
            _ => (),
        }
        if phase == Phase::Begin {
            let direction = match owner {
                ObjectSlotOwner::Player => self.player_animation_direction(),
                ObjectSlotOwner::Npc(i) => self.npcs[i].animation_direction(),
                ObjectSlotOwner::Camera(_) => return,
            };
            let last = self.ground_sprites.previous_step[slot]
                .replace(direction)
                .unwrap_or(direction);
            if matches!(previous_behavior, 0x21 | 0x2b) {
                let id = firered_data::object_graphics::ObjectGraphics::shared()
                    .info_id(self.ground_graphics(owner), &self.vars);
                let tracks =
                    include_bytes!("../../../../assets/field_effects/tracks_by_graphics.bin")
                        [usize::from(id)];
                if tracks == 1 {
                    self.add_ground_sprite(
                        Image::Footprint {
                            bike: false,
                            direction: direction + 1,
                        },
                        previous,
                        2,
                    );
                } else if tracks == 2 && current != previous {
                    let turns = [[1, 2, 7, 8], [1, 2, 6, 5], [5, 8, 3, 4], [6, 7, 3, 4]];
                    self.add_ground_sprite(
                        Image::Footprint {
                            bike: true,
                            direction: turns[last as usize][direction as usize],
                        },
                        previous,
                        2,
                    );
                }
            }
        }
    }

    fn remove_ground_sprite(&mut self, i: usize) {
        let s = self.ground_sprites.sprites.swap_remove(i);
        self.release_field_effect_sprite(s.sprite_id, FieldSpriteOwner::Ground);
    }

    pub(super) fn tick_ground_sprite(&mut self, id: u8) {
        if self.ground_sprites.callbacks & (1u64 << id) != 0 {
            return;
        }
        self.ground_sprites.mark(id);
        let Some(i) = self
            .ground_sprites
            .sprites
            .iter()
            .position(|s| s.sprite_id == id)
        else {
            return;
        };
        match self.ground_sprites.sprites[i].image {
            Image::Footprint { .. } => {
                self.ground_sprites.sprites[i].age += 1;
                if self.ground_sprites.sprites[i].age > 56 {
                    self.remove_ground_sprite(i);
                }
            }
            Image::Spring(owner) | Image::Reflection { owner, .. } => {
                if self.object_sprite_id(owner).is_none() {
                    self.remove_ground_sprite(i);
                }
            }
        }
    }

    pub(super) fn tick_pending_ground_sprites(&mut self) {
        self.ground_sprites.water_frame = (self.ground_sprites.water_frame + 1) % 48;
        if self.ground_sprites.sprites.is_empty() {
            return;
        }
        for i in 0..64 {
            if self.field_sprite_slots[i] == Some(FieldSpriteOwner::Ground) {
                self.tick_ground_sprite(i as u8);
            }
        }
    }

    pub(super) fn ground_sprite_geometry(&self, s: GroundSprite) -> (i32, i32, i32, i32) {
        match s.image {
            Image::Footprint { .. } => (s.tile.0 * 16, s.tile.1 * 16, 16, 16),
            Image::Spring(owner) => {
                let (x, y) = self.shadow_owner_position(owner);
                (
                    x - 8,
                    y + i32::from(self.shadow_graphics_info(owner).height) / 2 - 16,
                    16,
                    16,
                )
            }
            Image::Reflection { owner, .. } => {
                let (x, y) = self.shadow_owner_position(owner);
                let (w, h) = firered_data::object_graphics::ObjectGraphics::shared()
                    .dimensions(self.ground_graphics(owner), &self.vars);
                let (dx, dy) = match owner {
                    ObjectSlotOwner::Player => (
                        0,
                        self.player_jump_z + i32::from(self.player_sprite_y_offset),
                    ),
                    ObjectSlotOwner::Npc(i) => {
                        (i32::from(self.npcs[i].sprite_x2), self.npcs[i].jump_z)
                    }
                    ObjectSlotOwner::Camera(_) => (0, 0),
                };
                (
                    x + dx - i32::from(w) / 2,
                    y + i32::from(h) / 2 - 2 - dy,
                    i32::from(w),
                    i32::from(h),
                )
            }
        }
    }

    pub(super) fn ground_sprite_rank(&self, s: GroundSprite, cam_y: i32) -> i32 {
        match s.image {
            Image::Footprint { .. } => 149,
            Image::Reflection { .. } => 0x98,
            Image::Spring(o) => {
                self.object_subpriority(o, self.object_pixel_position(o).1, cam_y) - 1
            }
        }
    }

    pub(super) fn ground_sprite_palette(&self, s: GroundSprite) -> u8 {
        match s.image {
            Image::Reflection { owner, .. } => {
                let bank = firered_data::object_graphics::ObjectGraphics::shared()
                    .palette_slot(self.ground_graphics(owner), &self.vars);
                firered_data::object_palettes::reflection_slot(bank)
            }
            _ => 13,
        }
    }

    pub(super) fn draw_ground_sprite(
        &self,
        fb: &mut FrameBuffer,
        s: GroundSprite,
        cam_x: i32,
        cam_y: i32,
    ) {
        let (wx, wy, w, h) = self.ground_sprite_geometry(s);
        let (left, top) = (wx - cam_x, wy - cam_y);
        let paint = |fb: &mut FrameBuffer, x: i32, y: i32, c: u16| {
            let channel = |n: u32| {
                let v = ((c >> n) & 31) as u8;
                (v << 3) | (v >> 2)
            };
            fb.set_pixel(
                x as u32,
                y as u32,
                Rgba::rgb(channel(0), channel(5), channel(10)),
            );
        };
        if left >= SCREEN_W || top >= SCREEN_H || left + w <= 0 || top + h <= 0 {
            return;
        }
        if let Image::Reflection { owner, ice } = s.image {
            let (image, flip, hidden) = match owner {
                ObjectSlotOwner::Player => {
                    let (image, flip) = self.player_frame();
                    (
                        image as u16,
                        flip,
                        self.player_script_hidden
                            || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden()),
                    )
                }
                ObjectSlotOwner::Npc(i) => {
                    let n = &self.npcs[i];
                    (u16::from(n.animation.image), n.animation.h_flip, n.hidden)
                }
                ObjectSlotOwner::Camera(_) => return,
            };
            if hidden {
                return;
            }
            let id = self.ground_graphics(owner);
            let Some(pic) = firered_data::object_pictures::ObjectPictures::shared()
                .get_indexed(id, &self.vars, image)
            else {
                return;
            };
            let graphics = firered_data::object_graphics::ObjectGraphics::shared();
            let Some(pal) = firered_data::object_palettes::reflection_palette(
                graphics.palette_tag(id, &self.vars),
                graphics.palette_slot(id, &self.vars),
            ) else {
                return;
            };
            let t = i32::from(self.ground_sprites.water_frame);
            let stretch = match t {
                0..=3 => t + 1,
                4..=11 => 4,
                12..=15 => 15 - t,
                16..=23 => 0,
                24..=27 => 23 - t,
                28..=35 => -4,
                36..=39 => t - 39,
                _ => 0,
            };
            let scale = if ice { 256 } else { 65536 / (256 - stretch) };
            for y in 0.max(-top)..h.min(SCREEN_H - top) {
                for x in 0.max(-left)..w.min(SCREEN_W - left) {
                    let sx = if ice {
                        if flip {
                            w - 1 - x
                        } else {
                            x
                        }
                    } else {
                        w / 2 + (((x - w / 2) * if flip { -scale } else { scale }) >> 8)
                    };
                    let sy = if ice { h - 1 - y } else { h - y };
                    if !(0..pic.width as i32).contains(&sx) || !(0..pic.height as i32).contains(&sy)
                    {
                        continue;
                    }
                    let ink = pic.pixels[sy as usize * pic.width + sx as usize] as usize;
                    if ink != 0 {
                        paint(fb, left + x, top + y, pal[ink]);
                    }
                }
            }
            return;
        }
        let (pixels, frame, hflip, vflip, tag): (&[u8], usize, bool, bool, u16) = match s.image {
            Image::Footprint { bike, direction } => {
                if s.age > 40 && s.age % 2 == 0 {
                    return;
                }
                if bike {
                    (
                        include_bytes!("../../../../assets/field_effects/bike_tire_tracks.bin"),
                        [2, 2, 2, 1, 1, 0, 0, 3, 3][direction as usize],
                        matches!(direction, 6 | 7),
                        false,
                        0x1004,
                    )
                } else {
                    (
                        include_bytes!("../../../../assets/field_effects/sand_footprints.bin"),
                        usize::from(direction >= 3),
                        direction == 4,
                        direction == 1,
                        0x1004,
                    )
                }
            }
            Image::Spring(_) => (
                include_bytes!("../../../../assets/field_effects/hot_springs_water.bin"),
                0,
                false,
                false,
                0x1005,
            ),
            Image::Reflection { .. } => unreachable!(),
        };
        let pal = firered_data::object_palettes::field_effect_palette(tag).unwrap();
        for y in 0.max(-top)..16.min(SCREEN_H - top) {
            for x in 0.max(-left)..16.min(SCREEN_W - left) {
                let px = if hflip { 15 - x } else { x };
                let py = if vflip { 15 - y } else { y };
                let b = pixels[frame * 128 + (py * 8 + px / 2) as usize];
                let ink = if px % 2 == 0 { b >> 4 } else { b & 15 };
                if ink != 0 {
                    paint(fb, left + x, top + y, pal[usize::from(ink)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::game_on;
    use super::*;

    fn frames(game: &mut FireRedGame, button: Option<GbButton>, count: usize) {
        let mut input = InputState::new();
        if let Some(b) = button {
            input.press(b);
        }
        for _ in 0..count {
            game.update(&input);
        }
    }

    #[test]
    fn route19_steps_leave_two_eastward_prints_and_release_their_sprites() {
        let mut g = game_on("Route19", 8, 1);
        frames(&mut g, None, 120);
        frames(&mut g, Some(GbButton::Right), 1);
        frames(&mut g, None, 15);
        frames(&mut g, Some(GbButton::Right), 32);
        frames(&mut g, None, 2);
        let prints: Vec<_> = g
            .ground_sprites
            .sprites
            .iter()
            .filter(|s| {
                s.image
                    == Image::Footprint {
                        bike: false,
                        direction: 4,
                    }
            })
            .collect();
        assert_eq!(
            prints.iter().map(|s| s.tile).collect::<Vec<_>>(),
            [(8, 1), (9, 1)]
        );
        let ids = [prints[0].sprite_id, prints[1].sprite_id];
        frames(&mut g, None, 58);
        assert!(ids
            .iter()
            .all(|id| g.field_sprite_slots[usize::from(*id)] != Some(FieldSpriteOwner::Ground)));
    }

    #[test]
    fn reflections_and_spring_water_follow_the_owner_off_their_terrain() {
        let mut pond = game_on("ViridianCity", 14, 25);
        frames(&mut pond, None, 120);
        let reflection = |g: &FireRedGame| {
            g.ground_sprites.sprites.iter().any(|s| {
                matches!(
                    s.image,
                    Image::Reflection {
                        owner: ObjectSlotOwner::Player,
                        ..
                    }
                )
            })
        };
        assert!(reflection(&pond));
        frames(&mut pond, Some(GbButton::Up), 64);
        frames(&mut pond, None, 20);
        assert!(!reflection(&pond));

        let mut spa = game_on("OneIsland_KindleRoad_EmberSpa", 13, 12);
        frames(&mut spa, None, 120);
        let spring = |g: &FireRedGame| {
            g.ground_sprites
                .sprites
                .iter()
                .any(|s| s.image == Image::Spring(ObjectSlotOwner::Player))
        };
        assert!(spring(&spa));
        assert!(spa
            .ground_sprites
            .sprites
            .iter()
            .any(|s| matches!(s.image, Image::Spring(ObjectSlotOwner::Npc(_)))));
        // The open steps from the central pool are at (13,10).
        frames(&mut spa, Some(GbButton::Up), 80);
        frames(&mut spa, None, 20);
        assert!(!spring(&spa));
    }
}
