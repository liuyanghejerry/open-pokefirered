//! Shared native pool implementation for `General_HeldItemEffect` and the four
//! single-battle weather animations (`General_Rain`, `General_Sun`,
//! `General_Sandstorm`, `General_Hail`) on `battle_sendout::Host`.
use super::{ball::Coord, reaction::Reaction, sprites::Slot, Host, SpriteFunction, TaskFunction};
use firered_data::{
    move_anim_gfx::MoveAnimGfx,
    move_anims::AnimCmd,
    sprite_anims::AnimCmd as ImageCmd,
};

const TAG_BLUE_STAR: u16 = 10031;
const TAG_SPARKLE_2: u16 = 10049;
const TAG_RAIN_DROPS: u16 = 10115;
const TAG_ICE_CRYSTALS: u16 = 10141;
const TAG_ORBS: u16 = 10147;
const TAG_SUNLIGHT: u16 = 10157;
const TAG_THIN_RING: u16 = 10203;
const TAG_ITEM_BAG: u16 = 10224;
const TAG_FLYING_DIRT: u16 = 10261;
const TAG_HAIL: u16 = 10263;

const HAIL_COORDS: [(i16, i16, u8, i8); 10] = [
    (100, 120, 0, 2),
    (85, 120, 0, 0),
    (242, 120, 1, 1),
    (66, 120, 2, 1),
    (182, 120, 3, 0),
    (60, 120, 0, 2),
    (214, 120, 1, 0),
    (113, 120, 0, 1),
    (210, 120, 3, 1),
    (38, 120, 2, 0),
];

impl Host<'_> {
    fn template_slot(&mut self, name: &str, tag: u16, x: i16, y: i16, subpriority: u8) -> Slot {
        let t = MoveAnimGfx::shared().template(name).expect("held/weather sprite template");
        let mut s = Slot::new(t.w as u8, t.h as u8, x, y, subpriority);
        s.priority = 2;
        s.semi_transparent = t.blend;
        s.sheet_start = self.sheet(tag).expect("held/weather sheet loaded");
        s.tile_num = s.sheet_start;
        s.palette = (4..16)
            .find(|&i| self.state.palette_tags[i] == tag)
            .expect("held/weather palette loaded") as u8;
        let frames = &t.variants[0];
        let mut images: Vec<_> = frames
            .iter()
            .map(|f| ImageCmd::frame(f.off as i16, f.dur as u8))
            .collect();
        let mut flips: Vec<_> = frames.iter().map(|f| [f.hf, f.vf]).collect();
        if t.loops && !frames.is_empty() {
            images.push(ImageCmd::Jump { target: 0 });
            flips.push([false, false]);
        } else {
            images.push(ImageCmd::End);
            flips.push([false, false]);
        }
        s.start_image(images);
        if frames.iter().any(|f| f.hf || f.vf) {
            s.image_flips = flips;
        }
        if t.double_size {
            s.set_affine_double(true);
        }
        s
    }

    fn subpriority_for(&self, battler: u8, raw: i16) -> u8 {
        let mon_sp = self.state.mon_sprites[usize::from(battler)];
        let base = if mon_sp < 64 {
            i16::from(self.sprites.slot(mon_sp).subpriority)
        } else {
            30
        };
        let delta = if raw >= 64 { raw - 64 } else { -raw };
        (base + delta).max(3) as u8
    }

    pub(super) fn held_weather_visual(&mut self, r: &mut Reaction, name: &str, cmd: &AnimCmd) {
        match name {
            "AnimTask_BlendBattleAnimPal" => {
                let task = self.create_task(TaskFunction::BlendBattleAnimPal, cmd.arg(1) as u8);
                let selector = cmd.arg(2);
                let mut bg_mask = 0u16;
                if selector & 1 != 0 {
                    // F_PAL_BG covers battle terrain / BG banks 1..=5.
                    bg_mask |= 0b0011_1110;
                }
                let mut obj_mask = 0u16;
                for (bit, pos) in [(7, 0u8), (8, 2), (9, 1), (10, 3)] {
                    if selector & (1 << bit) != 0 {
                        if let Some(b) = (0..self.state.battler_count).find(|&b| self.position(b) == pos) {
                            let sp = self.state.mon_sprites[usize::from(b)];
                            if sp < 64 && self.sprites.slot(sp).in_use && !self.sprites.slot(sp).invisible {
                                obj_mask |= 1 << b;
                            }
                        }
                    }
                }
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                d[0] = bg_mask as i16;
                d[1] = obj_mask as i16;
                d[2] = cmd.arg(3).max(0) as i16; // delay
                d[3] = 0; // timer
                d[4] = cmd.arg(4) as i16; // cur coeff
                d[5] = cmd.arg(5) as i16; // target coeff
                d[6] = cmd.arg(6) as i16; // rgb555 color
                r.visual = r.visual.wrapping_add(1);
                // StartBlendAnimSpriteColor chains Step2 immediately.
                if self.blend_battle_anim_pal_step(task) {
                    self.tasks.pool.destroy(task);
                    r.visual = r.visual.wrapping_sub(1);
                }
            }
            "AnimTask_CreateRaindrops" => {
                let task = self.create_task(TaskFunction::Raindrops, cmd.arg(1) as u8);
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                d[0] = 0;
                d[1] = cmd.arg(2) as i16;
                d[2] = cmd.arg(3).max(1) as i16;
                d[3] = cmd.arg(4).max(1) as i16;
                r.visual = r.visual.wrapping_add(1);
            }
            "AnimTask_LoadSandstormBackground" => {
                let task = self.create_task(TaskFunction::SandstormBg, cmd.arg(1) as u8);
                let actor = self.state.animation_battlers[0];
                let reverse = cmd.arg(2) != 0 && self.side(actor) != 0;
                let gfx = MoveAnimGfx::shared();
                let bg = &mut self.state.backgrounds;
                bg.bldcnt = 0x3f42;
                bg.bldalpha = 0x1000;
                bg.planes[0].gpu.priority = 1;
                bg.planes[0].gpu.screen_size = 0;
                bg.planes[0].gpu.char_base = 1;
                bg.planes[0].enabled = true;
                bg.planes[0].scroll = [0, 0];
                bg.planes[0].live_scroll = [0, 0];
                bg.anim_tiles.fill(0);
                let mut tile_count = 0usize;
                while let Some(tile) = gfx.tile("ANIM_TAG_FLYING_DIRT", tile_count) {
                    if (tile_count + 1) * 32 > 0x2000 {
                        break;
                    }
                    for (row_idx, pair) in tile.chunks_exact(2).enumerate() {
                        bg.anim_tiles[tile_count * 32 + row_idx] = pair[0] | (pair[1] << 4);
                    }
                    tile_count += 1;
                }
                let denom = tile_count.max(1);
                for i in 0..1024usize {
                    bg.planes[0].cpu_map[i] = (8u16 << 12) | ((i % denom) as u16);
                }
                bg.queue_anim_tiles_from(0, 0x4000, tile_count * 32);
                bg.queue_anim_map(0, 1024);
                let words: Vec<u16> = gfx
                    .palette("ANIM_TAG_FLYING_DIRT")
                    .unwrap()
                    .iter()
                    .map(|&[cr, cg, cb]| {
                        u16::from(cr >> 3) | (u16::from(cg >> 3) << 5) | (u16::from(cb >> 3) << 10)
                    })
                    .collect();
                self.palettes.load(128, &words);
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                d[0] = i16::from(reverse);
                d[10] = 0;
                d[11] = 0;
                d[12] = 0;
                r.visual = r.visual.wrapping_add(1);
            }
            "AnimTask_Hail" => {
                let task = self.create_task(TaskFunction::Hail, cmd.arg(1) as u8);
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                *d = [0; 16];
                r.visual = r.visual.wrapping_add(1);
            }
            "AnimTask_SetAnimAttackerAndTargetForEffectAtk" => {
                // Immediate role swap for General_ItemSteal: the victim holds
                // the bag (anim attacker) and the thief receives it (anim target).
                let thief = self.state.animation_battlers[0];
                let task = self.create_task(TaskFunction::SafariReactionImmediate, cmd.arg(1) as u8);
                self.state.animation_battlers[0] = thief ^ 1;
                self.state.animation_battlers[1] = thief;
                self.tasks.pool.destroy(task);
            }
            "AnimTask_SetTargetToEffectBattler" => {
                let task = self.create_task(TaskFunction::SafariReactionImmediate, cmd.arg(1) as u8);
                self.tasks.pool.destroy(task);
            }
            _ => unreachable!("held/weather visual task {name}"),
        }
    }

    pub(super) fn held_weather_panse(&mut self, r: &mut Reaction, cmd: &AnimCmd) {
        let song = cmd.arg(0) as u16;
        let initial = cmd.arg(1) as i8;
        let target = cmd.arg(2) as i8;
        let inc = cmd.arg(3) as i8;
        let delay = cmd.arg(4).max(0) as i16;
        self.sfx.play_panned(song, initial);
        let task = self.create_task(TaskFunction::PanSe, 1);
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        d[0] = i16::from(initial);
        d[1] = i16::from(target);
        d[2] = i16::from(inc);
        d[3] = delay;
        d[4] = 0;
        r.sound = r.sound.wrapping_add(1);
    }

    pub(super) fn held_weather_sprite(&mut self, r: &mut Reaction, cmd: &AnimCmd) {
        let name = cmd.args()[0].sym().unwrap();
        let side_battler = if cmd.arg(1) == 0 {
            self.state.animation_battlers[0]
        } else {
            self.state.animation_battlers[1]
        };
        let subpriority = self.subpriority_for(side_battler, cmd.arg(2) as i16);
        match name {
            "gGrantingStarsSpriteTemplate" => {
                let actor = if cmd.arg(5) == 0 {
                    self.state.animation_battlers[0]
                } else {
                    self.state.animation_battlers[1]
                };
                let dx = if self.side(self.state.animation_battlers[0]) == 0 {
                    cmd.arg(3) as i16
                } else {
                    -(cmd.arg(3) as i16)
                };
                let x = self.coord(actor, Coord::X2) + dx;
                let y = self.coord(actor, Coord::YPictureOffset) + cmd.arg(4) as i16;
                let mut s = self.template_slot(name, TAG_SPARKLE_2, x, y, subpriority);
                s.data[0] = cmd.arg(8) as i16;
                s.data[1] = cmd.arg(6) as i16;
                s.data[2] = cmd.arg(7) as i16;
                s.callback = SpriteFunction::GrantingStar;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gThinRingExpandingSpriteTemplate" => {
                let actor = if cmd.arg(5) == 0 {
                    self.state.animation_battlers[0]
                } else {
                    self.state.animation_battlers[1]
                };
                let dx = if self.side(self.state.animation_battlers[0]) == 0 {
                    cmd.arg(3) as i16
                } else {
                    -(cmd.arg(3) as i16)
                };
                let base_y = if cmd.arg(6) == 0 {
                    self.coord(actor, Coord::YPictureOffset)
                } else {
                    self.coord(actor, Coord::Y)
                };
                let x = self.coord(actor, Coord::X2) + dx;
                let y = base_y + cmd.arg(4) as i16;
                let t = MoveAnimGfx::shared().template(name).unwrap();
                let mut s = self.template_slot(name, TAG_THIN_RING, x, y, subpriority);
                s.matrix = Some(self.sprites.alloc_matrix());
                s.start_affine(t.affine.as_ref().unwrap().variants[0].clone(), 0);
                s.callback = SpriteFunction::SafariAnger;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gSunlightRaySpriteTemplate" => {
                let t = MoveAnimGfx::shared().template(name).unwrap();
                let mut s = self.template_slot(name, TAG_SUNLIGHT, 0, 0, subpriority);
                s.matrix = Some(self.sprites.alloc_matrix());
                s.start_affine(t.affine.as_ref().unwrap().variants[0].clone(), 0);
                // StartAnimLinearTranslation from (0, 0) to (140, 80) over 60 steps.
                s.data[0] = 60;
                s.data[1] = ((140i32 << 8) / 60) as i16;
                s.data[2] = ((80i32 << 8) / 60) as i16;
                s.data[3] = 0;
                s.data[4] = 0;
                s.data[5] = 0;
                s.callback = SpriteFunction::SunlightRay;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gFlyingSandCrescentSpriteTemplate" => {
                let leftward = cmd.arg(6) != 0 && self.side(self.state.animation_battlers[0]) != 0;
                let x = if leftward { 304 } else { -64 };
                let y = cmd.arg(3) as i16;
                let vx = if leftward {
                    -(cmd.arg(4) as i16)
                } else {
                    cmd.arg(4) as i16
                };
                let vy = cmd.arg(5) as i16;
                let mut s = self.template_slot(name, TAG_FLYING_DIRT, x, y, subpriority);
                if leftward {
                    s.oam_hflip = true;
                }
                s.data[0] = 0;
                s.data[1] = vx;
                s.data[2] = vy;
                s.data[3] = 0;
                s.data[4] = 0;
                s.data[5] = i16::from(leftward);
                s.callback = SpriteFunction::FlyingSand;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gHealingBlueStarSpriteTemplate" => {
                let battler = if cmd.arg(5) == 0 {
                    self.state.animation_battlers[0]
                } else {
                    self.state.animation_battlers[1]
                };
                let dx = if self.side(self.state.animation_battlers[0]) == 0 {
                    cmd.arg(3) as i16
                } else {
                    -(cmd.arg(3) as i16)
                };
                let base_y = if cmd.arg(6) == 0 {
                    self.coord(battler, Coord::YPictureOffset)
                } else {
                    self.coord(battler, Coord::Y)
                };
                let x = self.coord(battler, Coord::X2) + dx;
                let y = base_y + cmd.arg(4) as i16;
                let mut s = self.template_slot(name, TAG_BLUE_STAR, x, y, subpriority);
                s.data[0] = 0;
                s.callback = SpriteFunction::HealingBlueStar;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gAbsorptionOrbSpriteTemplate" => {
                let attacker = self.state.animation_battlers[0];
                let target = self.state.animation_battlers[1];
                let dx = if self.side(attacker) == 0 {
                    cmd.arg(3) as i16
                } else {
                    -(cmd.arg(3) as i16)
                };
                let start_x = self.coord(target, Coord::X2) + dx;
                let start_y = self.coord(target, Coord::YPictureOffset) + cmd.arg(4) as i16;
                let dest_x = self.coord(attacker, Coord::X2);
                let dest_y = self.coord(attacker, Coord::YPictureOffset);
                let wave_amp = cmd.arg(5) as i16;
                let duration = cmd.arg(6).max(1) as i16;
                let t = MoveAnimGfx::shared().template(name).unwrap();
                let mut s = self.template_slot(name, TAG_ORBS, start_x, start_y, subpriority);
                if let Some(aff) = &t.affine {
                    s.matrix = Some(self.sprites.alloc_matrix());
                    s.start_affine(aff.variants[0].clone(), 0);
                }
                s.data[0] = duration;
                s.data[1] = start_x;
                s.data[2] = dest_x;
                s.data[3] = start_y;
                s.data[4] = dest_y;
                s.data[5] = wave_amp;
                s.data[6] = 0; // elapsed
                s.data[7] = 0; // phase (0 = flying, 1 = pending destroy)
                s.callback = SpriteFunction::AbsorptionOrb;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gItemStealSpriteTemplate" => {
                let source = self.state.animation_battlers[0];
                let dest = self.state.animation_battlers[1];
                let dx = if self.side(source) == 0 {
                    cmd.arg(3) as i16
                } else {
                    -(cmd.arg(3) as i16)
                };
                let start_x = self.coord(source, Coord::X2) + dx;
                let start_y = self.coord(source, Coord::Y) + cmd.arg(4) as i16;
                let end_x = self.coord(dest, Coord::X2);
                let end_y = self.coord(dest, Coord::Y) + 10;
                let t = MoveAnimGfx::shared().template(name).unwrap();
                let mut s = self.template_slot(name, TAG_ITEM_BAG, start_x, start_y, subpriority);
                if let Some(aff) = &t.affine {
                    s.matrix = Some(self.sprites.alloc_matrix());
                    s.start_affine(aff.variants[0].clone(), 0);
                }
                // battle_anim_effects_1.c:AnimItemSteal_Init packed state.
                s.data[0] = 0;
                s.data[1] = 0;
                s.data[2] = 0; // 0 = hopping, 1 = landed
                s.data[3] = 3; // hops
                s.data[4] = 60; // total flight frames
                s.data[5] = ((i32::from(start_x) << 8) | (i32::from(start_y) & 0xFF)) as i16;
                s.data[6] = ((i32::from(end_x) << 8) | (i32::from(end_y) & 0xFF)) as i16;
                s.data[7] = 60 << 8;
                s.callback = SpriteFunction::ItemSteal;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            "gKnockOffItemSpriteTemplate" => {
                let target = self.state.animation_battlers[1];
                let x = if self.side(target) == 0 { 120 } else { 70 };
                let y = self.coord(target, Coord::YPictureOffset);
                let t = MoveAnimGfx::shared().template(name).unwrap();
                let mut s = self.template_slot(name, TAG_ITEM_BAG, x, y, subpriority);
                if let Some(aff) = &t.affine {
                    s.matrix = Some(self.sprites.alloc_matrix());
                    s.start_affine(aff.variants[0].clone(), 0);
                }
                // BPRE 0x080A37BC..0x080A38B0: arc downward until y2 > 78,
                // then play landing wobble affine variant 1 until completion.
                s.data[2] = y;
                s.data[3] = 0; // state: 0 = falling, 1 = wobble
                s.data[4] = 20; // sine angle
                s.callback = SpriteFunction::ItemKnockoff;
                let id = self.sprites.create(s);
                assert!(id < 64);
                self.sprites.animate_one(id);
                r.visual = r.visual.wrapping_add(1);
            }
            _ => unreachable!("held/weather sprite {name}"),
        }
    }

    fn apply_blend_anim_pal(&mut self, bg_mask: u16, obj_mask: u16, coeff: u8, color: u16) {
        for pal in 0..16usize {
            if bg_mask & (1 << pal) != 0 {
                self.palettes.blend(pal * 16, 16, coeff, color);
            }
            if obj_mask & (1 << pal) != 0 {
                self.palettes.blend(256 + pal * 16, 16, coeff, color);
            }
        }
        self.palettes.transfer_pending = u32::from(bg_mask) | (u32::from(obj_mask) << 16);
    }

    fn blend_battle_anim_pal_step(&mut self, task: u8) -> bool {
        let mut d = self.tasks.pool.slots[usize::from(task)].data;
        if d[3] < d[2] {
            d[3] = d[3].wrapping_add(1);
            self.tasks.pool.slots[usize::from(task)].data = d;
            return false;
        }
        d[3] = 0;
        let bg_mask = d[0] as u16;
        let obj_mask = d[1] as u16;
        let cur = d[4];
        let target = d[5];
        let color = d[6] as u16;
        self.apply_blend_anim_pal(bg_mask, obj_mask, cur.clamp(0, 16) as u8, color);
        if cur == target {
            self.tasks.pool.slots[usize::from(task)].data = d;
            return true;
        }
        d[4] = if cur < target { cur + 1 } else { cur - 1 };
        self.tasks.pool.slots[usize::from(task)].data = d;
        false
    }

    pub fn raindrops_task(&mut self, task: u8, random: &mut dyn FnMut() -> u16) {
        let mut d = self.tasks.pool.slots[usize::from(task)].data;
        d[0] = d[0].wrapping_add(1);
        let spawn = d[2] > 0 && (d[0] % d[2]) == 1;
        let done = d[0] >= d[3];
        self.tasks.pool.slots[usize::from(task)].data = d;
        if spawn && self.sheet(TAG_RAIN_DROPS).is_some() {
            let x = (random() % 240) as i16;
            let y = (random() % 80) as i16;
            let mut s = self.template_slot("gRainDropSpriteTemplate", TAG_RAIN_DROPS, x, y, 4);
            s.callback = SpriteFunction::Raindrop;
            let _ = self.sprites.create(s);
        }
        if done {
            self.tasks.pool.destroy(task);
            if let Some(r) = self.state.reaction.as_mut() {
                r.visual = r.visual.wrapping_sub(1);
            }
        }
    }

    pub(super) fn held_weather_task(&mut self, task: u8, function: TaskFunction) {
        match function {
            TaskFunction::BlendBattleAnimPal => {
                if self.blend_battle_anim_pal_step(task) {
                    self.tasks.pool.destroy(task);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            TaskFunction::PanSe => {
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                if d[4] < d[3] {
                    d[4] = d[4].wrapping_add(1);
                    return;
                }
                d[4] = 0;
                d[0] = (d[0] + d[2]).clamp(-64, 63);
                if (d[2] >= 0 && d[0] >= d[1]) || (d[2] < 0 && d[0] <= d[1]) {
                    self.tasks.pool.destroy(task);
                    if let Some(r) = self.state.reaction.as_mut() {
                        r.sound = r.sound.wrapping_sub(1);
                    }
                }
            }
            TaskFunction::SandstormBg => {
                let mut d = self.tasks.pool.slots[usize::from(task)].data;
                let dx = if d[0] == 0 { -6i16 } else { 6i16 };
                let bg = &mut self.state.backgrounds;
                bg.planes[0].scroll[0] = bg.planes[0].scroll[0].wrapping_add(dx);
                bg.planes[0].scroll[1] = bg.planes[0].scroll[1].wrapping_sub(1);
                let mut destroy = false;
                match d[12] {
                    0 => {
                        d[10] += 1;
                        if d[10] == 4 {
                            d[10] = 0;
                            d[11] += 1;
                            bg.bldalpha = (d[11] as u16) | (((16 - d[11]) as u16) << 8);
                            if d[11] == 7 {
                                d[12] = 1;
                                d[11] = 0;
                            }
                        }
                    }
                    1 => {
                        d[11] += 1;
                        if d[11] == 101 {
                            d[11] = 7;
                            d[12] = 2;
                        }
                    }
                    2 => {
                        d[10] += 1;
                        if d[10] == 4 {
                            d[10] = 0;
                            d[11] -= 1;
                            bg.bldalpha = (d[11] as u16) | (((16 - d[11]) as u16) << 8);
                            if d[11] == 0 {
                                d[12] = 3;
                            }
                        }
                    }
                    3 => {
                        bg.anim_tiles.fill(0);
                        bg.queue_anim_tiles(0x4000, 0x2000);
                        bg.planes[0].cpu_map.fill(0);
                        bg.queue_anim_map(0, 1024);
                        d[12] = 4;
                    }
                    _ => {
                        bg.planes[0].gpu.char_base = 0;
                        bg.planes[0].gpu.priority = 1;
                        bg.planes[0].scroll = [0, 0];
                        bg.bldcnt = 0;
                        bg.bldalpha = 0;
                        destroy = true;
                    }
                }
                self.tasks.pool.slots[usize::from(task)].data = d;
                if destroy {
                    self.tasks.pool.destroy(task);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            TaskFunction::Hail => {
                let mut d = self.tasks.pool.slots[usize::from(task)].data;
                let mut spawn_req = None;
                let mut destroy = false;
                match d[0] {
                    0 => {
                        d[4] += 1;
                        if d[4] > 2 {
                            d[4] = 0;
                            d[5] = 0;
                            d[2] = 0;
                            d[0] = 1;
                        }
                    }
                    1 => {
                        if d[5] == 0 {
                            spawn_req = Some((d[3] as usize, d[2] as usize));
                            d[2] += 1;
                            if d[2] == 3 {
                                d[3] += 1;
                                d[0] = if d[3] == 10 { 2 } else { 0 };
                            } else {
                                d[5] = 1;
                            }
                        } else {
                            d[5] -= 1;
                        }
                    }
                    _ => {
                        if d[1] <= 0 {
                            destroy = true;
                        }
                    }
                }
                self.tasks.pool.slots[usize::from(task)].data = d;
                if let Some((hail_idx, aff_idx)) = spawn_req {
                    if self.spawn_hail_particle(hail_idx, aff_idx, task) {
                        self.tasks.pool.slots[usize::from(task)].data[1] += 1;
                    }
                }
                if destroy {
                    self.tasks.pool.destroy(task);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            _ => unreachable!("held/weather task {function:?}"),
        }
    }

    fn spawn_hail_particle(&mut self, hail_idx: usize, aff_idx: usize, task: u8) -> bool {
        if self.sheet(TAG_HAIL).is_none() || self.sprites.matrix_used == [true; 32] {
            return false;
        }
        let (def_x, def_y, b_pos, unk) = HAIL_COORDS[hail_idx % HAIL_COORDS.len()];
        let mut hit_mon = false;
        let (mut bx, mut by) = (def_x, def_y);
        if unk != 2 {
            if let Some(b) = (0..self.state.battler_count).find(|&b| self.position(b) == b_pos) {
                let sp = self.state.mon_sprites[usize::from(b)];
                if sp < 64 && self.sprites.slot(sp).in_use && !self.sprites.slot(sp).invisible {
                    hit_mon = true;
                    bx = self.coord(b, Coord::X2);
                    by = self.coord(b, Coord::YPictureOffset);
                    let mon = self.mon(self.party_mon(b));
                    let src = self.state.graphics_source(mon.species_data());
                    let (coords, _) = firered_data::battle_bg::mon_coords(src);
                    let (w, h) = if self.side(b) == 0 {
                        (coords.back_w as i16, coords.back_h as i16)
                    } else {
                        (coords.front_w as i16, coords.front_h as i16)
                    };
                    match unk {
                        0 => {
                            bx -= w / 6;
                            by -= h / 6;
                        }
                        1 => {
                            bx += w / 6;
                            by += h / 6;
                        }
                        _ => {}
                    }
                }
            }
        }
        let start_x = bx - ((by + 8) / 2);
        let t = MoveAnimGfx::shared()
            .template("sHailParticleSpriteTemplate")
            .expect("sHailParticleSpriteTemplate");
        let mut s = self.template_slot("sHailParticleSpriteTemplate", TAG_HAIL, start_x, -8, 18);
        s.matrix = Some(self.sprites.alloc_matrix());
        let variants = &t.affine.as_ref().unwrap().variants;
        let v_idx = aff_idx.min(variants.len().saturating_sub(1));
        s.start_affine(variants[v_idx].clone(), v_idx);
        s.data[0] = i16::from(hit_mon);
        s.data[3] = bx;
        s.data[4] = by;
        s.data[5] = aff_idx as i16;
        s.data[6] = i16::from(task);
        s.callback = SpriteFunction::HailParticle;
        let id = self.sprites.create(s);
        if id >= 64 {
            return false;
        }
        true
    }

    pub(super) fn held_weather_sprite_step(&mut self, id: u8, function: SpriteFunction) {
        match function {
            SpriteFunction::GrantingStar => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[0] > 0 {
                        s.data[0] -= 1;
                        s.data[3] = s.data[3].wrapping_add(s.data[1]);
                        s.data[4] = s.data[4].wrapping_add(s.data[2]);
                        s.x2 = s.data[3] >> 8;
                        s.y2 = s.data[4] >> 8;
                        false
                    } else if s.data[5] == 0 {
                        // Stored DestroyAnimSprite swaps in, then runs next pass.
                        s.data[5] = 1;
                        false
                    } else {
                        true
                    }
                };
                if done {
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::SunlightRay => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[5] == 0 {
                        // StartAnimLinearTranslation chains first TranslateAnimLinear step.
                        s.data[5] = 1;
                        s.data[0] -= 1;
                        s.data[3] = s.data[3].wrapping_add(s.data[1]);
                        s.data[4] = s.data[4].wrapping_add(s.data[2]);
                        s.x2 = s.data[3] >> 8;
                        s.y2 = s.data[4] >> 8;
                        false
                    } else if s.data[0] > 0 {
                        s.data[0] -= 1;
                        s.data[3] = s.data[3].wrapping_add(s.data[1]);
                        s.data[4] = s.data[4].wrapping_add(s.data[2]);
                        s.x2 = s.data[3] >> 8;
                        s.y2 = s.data[4] >> 8;
                        false
                    } else if s.data[5] == 1 {
                        s.data[5] = 2;
                        false
                    } else {
                        true
                    }
                };
                if done {
                    self.sprites.free_matrix(id);
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::FlyingSand => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[0] == 0 {
                        // Creation-frame ExecuteSpriteCallbacks pass only runs the init branch.
                        s.data[0] = 1;
                        false
                    } else if s.data[0] == 1 {
                        s.data[3] = s.data[3].wrapping_add(s.data[1]);
                        s.data[4] = s.data[4].wrapping_add(s.data[2]);
                        s.x2 = s.x2.wrapping_add(s.data[3] >> 8);
                        s.y2 = s.y2.wrapping_add(s.data[4] >> 8);
                        s.data[3] &= 0xFF;
                        s.data[4] &= 0xFF;
                        let sx = s.x + s.x2;
                        let out = if s.data[5] == 0 { sx > 272 } else { sx < -32 };
                        if out {
                            // Swaps callback to DestroyAnimSprite, which runs next pass.
                            s.data[0] = 2;
                        }
                        false
                    } else {
                        true
                    }
                };
                if done {
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::Raindrop => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    s.data[0] += 1;
                    if s.data[0] < 14 {
                        s.x2 += 1;
                        s.y2 += 4;
                    }
                    s.image.ended()
                };
                if done {
                    self.sprites.destroy(id);
                }
            }
            SpriteFunction::HailParticle => {
                let (reached, spawn_crystal, bx, by, subprio, task) = {
                    let s = self.sprites.slot_mut(id);
                    s.x += 4;
                    s.y += 8;
                    let reached = !(s.x < s.data[3] && s.y < s.data[4]);
                    (
                        reached,
                        s.data[0] == 1 && s.data[5] == 0,
                        s.data[3],
                        s.data[4],
                        s.subpriority,
                        s.data[6] as u8,
                    )
                };
                if !reached {
                    return;
                }
                self.sprites.free_matrix(id);
                self.sprites.destroy(id);
                let mut spawned = false;
                if spawn_crystal
                    && self.sheet(TAG_ICE_CRYSTALS).is_some()
                    && self.sprites.matrix_used != [true; 32]
                {
                    let t = MoveAnimGfx::shared()
                        .template("gIceCrystalHitLargeSpriteTemplate")
                        .unwrap();
                    let mut c = self.template_slot(
                        "gIceCrystalHitLargeSpriteTemplate",
                        TAG_ICE_CRYSTALS,
                        bx,
                        by,
                        subprio,
                    );
                    c.matrix = Some(self.sprites.alloc_matrix());
                    c.start_affine(t.affine.as_ref().unwrap().variants[0].clone(), 0);
                    c.data[0] = 0;
                    c.data[6] = i16::from(task);
                    c.callback = SpriteFunction::HailCrystal;
                    let cid = self.sprites.create(c);
                    if cid < 64 {
                        spawned = true;
                    }
                }
                if !spawned && usize::from(task) < self.tasks.pool.slots.len() {
                    self.tasks.pool.slots[usize::from(task)].data[1] -= 1;
                }
            }
            SpriteFunction::HailCrystal => {
                let (done, task) = {
                    let s = self.sprites.slot_mut(id);
                    s.data[0] += 1;
                    (s.data[0] >= 20, s.data[6] as u8)
                };
                if done {
                    self.sprites.free_matrix(id);
                    self.sprites.destroy(id);
                    if usize::from(task) < self.tasks.pool.slots.len() {
                        self.tasks.pool.slots[usize::from(task)].data[1] -= 1;
                    }
                }
            }
            SpriteFunction::HealingBlueStar => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    if s.image.ended() {
                        if s.data[0] == 0 {
                            s.data[0] = 1;
                            false
                        } else {
                            true
                        }
                    } else {
                        false
                    }
                };
                if done {
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::AbsorptionOrb => {
                let done = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[7] != 0 {
                        true
                    } else {
                        let dur = i32::from(s.data[0].max(1));
                        let t = i32::from(s.data[6]);
                        if t >= dur {
                            s.x2 = s.data[2] - s.data[1];
                            s.y2 = s.data[4] - s.data[3];
                            s.data[7] = 1;
                            false
                        } else {
                            let dx = i32::from(s.data[2] - s.data[1]) * t / dur;
                            let dy = i32::from(s.data[4] - s.data[3]) * t / dur;
                            let angle = ((t * 128) / dur) as u8;
                            let arc = firered_data::trig::sin_scaled(angle, i32::from(s.data[5]));
                            s.x2 = dx as i16;
                            s.y2 = (dy + arc) as i16;
                            s.data[6] += 1;
                            false
                        }
                    }
                };
                if done {
                    if self.sprites.slot(id).matrix.is_some() {
                        self.sprites.free_matrix(id);
                    }
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::ItemSteal => {
                let (done, restart_affine) = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[2] != 0 {
                        let restart = s.data[0] == 10;
                        s.data[0] += 1;
                        (s.data[0] > 50, restart)
                    } else {
                        s.data[0] += s.data[3] * 128 / s.data[4];
                        if s.data[0] >= 128 {
                            s.data[1] += 1;
                            s.data[0] = 0;
                        }
                        s.y2 = firered_data::trig::sin_scaled(
                            (s.data[0] + 128) as u8,
                            i32::from(30 - s.data[1] * 8),
                        ) as i16;
                        let start_x = i32::from((s.data[5] >> 8) as u8);
                        let start_y = i32::from(s.data[5] as u8);
                        let end_x = i32::from((s.data[6] >> 8) as u8);
                        let end_y = i32::from(s.data[6] as u8);
                        let total = i32::from(s.data[7] >> 8);
                        let current = i32::from(s.data[7] & 255);
                        s.x = ((end_x - start_x) * current / total + start_x) as i16;
                        s.y = ((end_y - start_y) * current / total + start_y) as i16;
                        if current + 1 == total {
                            s.y2 = 0;
                            s.data[0] = 0;
                            s.data[2] = 1;
                        } else {
                            s.data[7] = ((total << 8) | (current + 1)) as i16;
                        }
                        (false, false)
                    }
                };
                if restart_affine {
                    if let Some(aff) = MoveAnimGfx::shared()
                        .template("gItemStealSpriteTemplate")
                        .and_then(|t| t.affine.as_ref())
                    {
                        if let Some(variant) = aff.variants.get(1) {
                            self.sprites.slot_mut(id).start_affine(variant.clone(), 1);
                        }
                    }
                }
                if done {
                    if self.sprites.slot(id).matrix.is_some() {
                        self.sprites.free_matrix(id);
                    }
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            SpriteFunction::ItemKnockoff => {
                let (done, start_wobble) = {
                    let s = self.sprites.slot_mut(id);
                    if s.data[3] == 0 {
                        if s.data[2] > 78 {
                            s.data[3] = 1;
                            (false, true)
                        } else {
                            let step = firered_data::trig::sin_scaled(s.data[4] as u8, 10) as i16;
                            s.data[2] = s.data[2].wrapping_add(step.max(2));
                            s.y = s.data[2];
                            s.data[4] = s.data[4].wrapping_add(3);
                            (false, false)
                        }
                    } else {
                        (s.affine.as_ref().is_none_or(|a| a.ended), false)
                    }
                };
                if start_wobble {
                    if let Some(aff) = MoveAnimGfx::shared()
                        .template("gKnockOffItemSpriteTemplate")
                        .and_then(|t| t.affine.as_ref())
                    {
                        if let Some(variant) = aff.variants.get(1) {
                            self.sprites.slot_mut(id).start_affine(variant.clone(), 1);
                        }
                    }
                }
                if done {
                    if self.sprites.slot(id).matrix.is_some() {
                        self.sprites.free_matrix(id);
                    }
                    self.sprites.destroy(id);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
            }
            _ => unreachable!("held/weather sprite {function:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        BattlerHandoff, GeneralAnimation, Host, LiveParty, NativeFlags, Opening, SpriteFunction,
        TaskFunction,
    };
    use crate::{
        field_tasks::{FieldTasks, Function},
        move_anim::MoveAnim,
        sfx::SfxBus,
    };
    use firered_data::{move_anims::MoveAnimsDb, EncounterRng, Mon, Pokedex};

    fn seed_live_battlers(h: &mut Host<'_>) {
        let battlers: Vec<_> = (0..2)
            .map(|b| BattlerHandoff {
                health: h.mon(h.party_mon(b)).clone(),
                picture: h.request_picture(b),
                substitute: false,
                transformed: false,
                sprite_present: true,
                visible: true,
                healthbox_visible: true,
                hp_numbers: false,
            })
            .collect();
        h.seed_replacement(&battlers);
        h.cb2_sprites_and_oam();
        h.state.backgrounds.vblank_registers();
        h.sprites.vblank();
        h.palettes.vblank_transfer();
        h.state.backgrounds.global_dma_tail();
    }

    fn run_frame(h: &mut Host<'_>, rng: &mut EncounterRng) {
        h.sfx.begin_frame();
        h.run_controllers();
        h.cb2_sprites_and_oam();
        h.palette_tail();
        let mut id = h.tasks.pool.first_active();
        while id < 16 {
            let i = usize::from(id);
            let next_before = h.tasks.pool.slots[i].next;
            if h.tasks.pool.slots[i].active {
                if let Function::Battle(f) = h.tasks.pool.slots[i].function {
                    match f {
                        TaskFunction::SafariReactionScript => {
                            h.safari_reaction_script(id, &mut || rng.next(65536) as u16);
                        }
                        TaskFunction::Raindrops => {
                            h.raindrops_task(id, &mut || rng.next(65536) as u16);
                        }
                        other => h.task_callback(id, other),
                    }
                }
            }
            id = if h.tasks.pool.slots[i].active {
                h.tasks.pool.slots[i].next
            } else {
                next_before
            };
        }
        h.state.backgrounds.vblank_registers();
        h.sprites.vblank();
        h.palettes.vblank_transfer();
        h.state.backgrounds.global_dma_tail();
        h.sfx.finish_frame();
    }

    #[test]
    fn move_anim_raindrops_spawns_uncounted_raindrop_sprites_and_cleans_up() {
        let db = MoveAnimsDb::shared();
        let mut anim = MoveAnim::new(db, "RAIN_DANCE", true, false, 0).expect("Move_RAIN_DANCE");
        anim.species = ["SQUIRTLE".into(), "CHARMANDER".into()];
        let mut rng = EncounterRng::from_native_state(0x1234_5678);
        let mut max_raindrops = 0usize;
        let mut guard = 0usize;
        while !anim.is_done() && guard < 600 {
            anim.tick_shared(&mut rng);
            let drops = anim
                .sprites
                .iter()
                .filter(|s| s.template == "gRainDropSpriteTemplate" && !s.counted)
                .count();
            max_raindrops = max_raindrops.max(drops);
            guard += 1;
        }
        assert!(anim.is_done(), "RAIN_DANCE completed within budget");
        assert!(max_raindrops >= 4, "expected active uncounted raindrop sprites, saw {max_raindrops}");
    }

    #[test]
    fn native_held_item_and_all_four_weather_animations_run_and_release_shared_pools() {
        let dex = Pokedex::shared();
        let growth = dex.growth();
        let player = Mon::new(dex, "SQUIRTLE", 25, &["TACKLE"]);
        let enemy = Mon::new(dex, "CHARMANDER", 25, &["SCRATCH"]);

        let cases = [
            (0u8, GeneralAnimation::HeldItemEffect),
            (1u8, GeneralAnimation::HeldItemEffect),
            (0u8, GeneralAnimation::ItemSteal),
            (1u8, GeneralAnimation::ItemSteal),
            (0u8, GeneralAnimation::ItemKnockoff),
            (1u8, GeneralAnimation::ItemKnockoff),
            (0u8, GeneralAnimation::IngrainHeal),
            (1u8, GeneralAnimation::IngrainHeal),
            (0u8, GeneralAnimation::WishHeal),
            (1u8, GeneralAnimation::WishHeal),
            (0u8, GeneralAnimation::Rain),
            (1u8, GeneralAnimation::Rain),
            (0u8, GeneralAnimation::Sun),
            (0u8, GeneralAnimation::Sandstorm),
            (1u8, GeneralAnimation::Sandstorm),
            (0u8, GeneralAnimation::Hail),
        ];

        for (actor, anim) in cases {
            let mut o = Opening::new(NativeFlags(0), [0, 1, 2, 3], [0; 4], 0);
            let mut tasks = FieldTasks::default();
            let mut sfx = SfxBus::new();
            let mut rng = EncounterRng::from_native_state(0xCAFE_BABE);
            let mut h = Host {
                state: &mut o.state,
                sprites: &mut o.sprites,
                palettes: &mut o.palettes,
                tasks: &mut tasks,
                sfx: &mut sfx,
                mons: LiveParty {
                    player: vec![&player],
                    enemy: vec![&enemy],
                },
                growth: &growth,
                dex_seen: &[],
                dex_caught: &[],
            };
            seed_live_battlers(&mut h);
            let baseline_in_use = h.sprites.slots.iter().filter(|s| s.in_use).count();
            let baseline_matrices = h.sprites.matrix_used;
            let baseline_sheet_tags = h
                .state
                .sheet_tags
                .map(|s| s.map(|sh| (sh.tag, sh.start, sh.count)));
            let baseline_palette_tags = h.state.palette_tags;

            h.command_general_animation(actor, anim);
            let mut saw_effect = false;
            let mut completed = false;
            for _ in 0..900 {
                run_frame(&mut h, &mut rng);
                saw_effect |= match anim {
                    GeneralAnimation::HeldItemEffect => h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::GrantingStar),
                    GeneralAnimation::ItemSteal => h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::ItemSteal),
                    GeneralAnimation::ItemKnockoff => h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::ItemKnockoff),
                    GeneralAnimation::IngrainHeal => h.sprites.slots.iter().any(|s| {
                        s.in_use
                            && matches!(
                                s.callback,
                                SpriteFunction::AbsorptionOrb | SpriteFunction::HealingBlueStar
                            )
                    }),
                    GeneralAnimation::WishHeal => h.sprites.slots.iter().any(|s| {
                        s.in_use
                            && matches!(
                                s.callback,
                                SpriteFunction::GrantingStar | SpriteFunction::HealingBlueStar
                            )
                    }),
                    GeneralAnimation::Rain => h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::Raindrop),
                    GeneralAnimation::Sun => h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::SunlightRay),
                    GeneralAnimation::Sandstorm => {
                        h.sprites
                            .slots
                            .iter()
                            .any(|s| s.in_use && s.callback == SpriteFunction::FlyingSand)
                            && h.state.backgrounds.planes[0].scroll != [0, 0]
                    }
                    GeneralAnimation::Hail => h.sprites.slots.iter().any(|s| {
                        s.in_use
                            && matches!(
                                s.callback,
                                SpriteFunction::HailParticle | SpriteFunction::HailCrystal
                            )
                    }),
                    _ => false,
                };
                if h.state.exec_mask == 0 {
                    completed = true;
                    break;
                }
            }
            assert!(completed, "{anim:?} actor {actor} did not complete");
            assert!(saw_effect, "{anim:?} actor {actor} never spawned its native VFX");

            // Drain any trailing uncounted raindrops (4 frames after Cmd_end).
            for _ in 0..24 {
                run_frame(&mut h, &mut rng);
            }

            let r = h.state.reaction.as_ref().unwrap();
            assert!(!r.active);
            assert_eq!((r.visual, r.sound, r.loaded, r.monbg_task), (0, 0, false, None));
            assert!(!h.tasks.pool.slots.iter().any(|t| t.active), "{anim:?} leaked tasks");
            assert_eq!(
                h.sprites.matrix_used, baseline_matrices,
                "{anim:?} leaked OAM matrices"
            );
            assert_eq!(
                h.sprites.slots.iter().filter(|s| s.in_use).count(),
                baseline_in_use,
                "{anim:?} leaked OBJ slots"
            );
            assert_eq!(
                h.state
                    .sheet_tags
                    .map(|s| s.map(|sh| (sh.tag, sh.start, sh.count))),
                baseline_sheet_tags,
                "{anim:?} leaked sheet tags"
            );
            assert_eq!(
                h.state.palette_tags, baseline_palette_tags,
                "{anim:?} leaked OBJ palette tags"
            );
            assert_eq!(h.state.backgrounds.bldcnt, 0, "{anim:?} left bldcnt set");
            assert_eq!(h.state.backgrounds.bldalpha, 0, "{anim:?} left bldalpha set");
        }
    }

    #[test]
    fn substitute_skips_held_item_effect_but_never_skips_weather_on_native_sendout() {
        let dex = Pokedex::shared();
        let growth = dex.growth();
        let player = Mon::new(dex, "SQUIRTLE", 25, &["TACKLE"]);
        let enemy = Mon::new(dex, "CHARMANDER", 25, &["SCRATCH"]);
        let mut o = Opening::new(NativeFlags(0), [0, 1, 2, 3], [0; 4], 0);
        let mut tasks = FieldTasks::default();
        let mut sfx = SfxBus::new();
        let mut h = Host {
            state: &mut o.state,
            sprites: &mut o.sprites,
            palettes: &mut o.palettes,
            tasks: &mut tasks,
            sfx: &mut sfx,
            mons: LiveParty {
                player: vec![&player],
                enemy: vec![&enemy],
            },
            growth: &growth,
            dex_seen: &[],
            dex_caught: &[],
        };
        seed_live_battlers(&mut h);
        h.state.behind_substitute[0] = true;

        h.command_general_animation(0, GeneralAnimation::HeldItemEffect);
        assert_eq!(h.state.exec_mask, 0, "HeldItemEffect behind Substitute completes immediately");
        assert!(h.state.reaction.is_none());

        h.command_general_animation(0, GeneralAnimation::Rain);
        assert_ne!(h.state.exec_mask, 0, "Weather ignores Substitute and runs");
        assert!(h.state.reaction.as_ref().is_some_and(|r| r.active));
    }
}
