//! Single-battler monbg/clearmonbg on the shared BG1/BG2 video owner.
//! The same callbacks serve Safari, ghost scripts and Smoke Ball escape.
use super::{reaction::Reaction, Host, TaskFunction};

impl Host<'_> {
    pub(super) fn safari_monbg(&mut self, r: &mut Reaction, battler: u8) {
        assert!(r.monbg_task.is_none());
        let i = usize::from(battler);
        let sprite = self.state.mon_sprites[i];
        if sprite >= 64
            || self.mon(self.party_mon(battler)).hp == 0
            || (self.state.battler_invisible[i] && self.sprites.slot(sprite).invisible)
        {
            return;
        }
        let (sprite, x, y) = self.copy_monbg(battler);
        let task = self.create_task(TaskFunction::SafariMonBgUpdate, 10);
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        d[0] = i16::from(sprite);
        d[1] = x;
        d[2] = y;
        d[3] = 32 - x;
        d[4] = 32 - y;
        d[5] = i16::from(battler == 0);
        d[6] = i16::from(battler);
        r.monbg_task = Some(task);
    }

    pub(super) fn static_opponent_monbg(&mut self) {
        let (sprite, _, _) = self.copy_monbg(1);
        self.sprites.slot_mut(sprite).invisible = false;
    }

    fn copy_monbg(&mut self, battler: u8) -> (u8, i16, i16) {
        let sprite = self.state.mon_sprites[usize::from(battler)];
        let s = self.sprites.slot_mut(sprite);
        let (x, y) = (s.x + s.x2, s.y + s.y2);
        let bank = s.image_bank.expect("actual native picture bank") as usize;
        s.invisible = true;
        let form = self.state.forms[usize::from(battler)] as usize;
        let plane = usize::from(battler == 0);
        let source = plane * 0x1000;
        let tiles = 0x4000 + plane * 0x2000;
        let tile_number = 0x200 + plane * 0x100;
        let palette_index = 8 + plane;
        let bg = &mut self.state.backgrounds;
        bg.queue_fill(tiles, 0x2000);
        bg.queue_fill(0xe000 + plane * 0x1000, 0x1000);
        bg.anim_tiles[source..source + 0x1000].fill(0);
        bg.anim_tiles[source..source + 0x800]
            .copy_from_slice(&self.sprites.image_banks[bank][form][..0x800]);
        let p = &mut bg.planes[plane];
        p.cpu_map[..0x400].fill(0);
        for row in 0..8 {
            for col in 0..8 {
                p.cpu_map[row * 32 + col] =
                    ((palette_index << 12) | (tile_number + row * 8 + col)) as u16;
            }
        }
        p.gpu.priority = 2;
        p.gpu.screen_size = 1;
        p.scroll = [32 - x, 32 - y];
        p.live_scroll = p.scroll;
        bg.queue_anim_tiles_from(source, tiles, 0x1000);
        bg.queue_anim_map(plane, 0x400);
        let mut palette = [0u16; 16];
        let obj = 256 + usize::from(battler) * 16;
        let dest = palette_index * 16;
        palette.copy_from_slice(&self.palettes.unfaded[obj..obj + 16]);
        self.palettes.load(dest, &palette);
        self.palettes.published[dest..dest + 16].copy_from_slice(&palette);
        (sprite, x, y)
    }

    pub fn safari_monbg_update(&mut self, task: u8) {
        let d = self.tasks.pool.slots[usize::from(task)].data;
        let s = self.sprites.slot(d[0] as u8);
        let plane = d[5] as usize;
        self.state.backgrounds.planes[plane].scroll =
            [d[1] - (s.x + s.x2) + d[3], d[2] - (s.y + s.y2) + d[4]];
        let mut palette = [0u16; 16];
        let src = 256 + d[6] as usize * 16;
        let dest = 128 + plane * 16;
        palette.copy_from_slice(&self.palettes.faded[src..src + 16]);
        self.palettes.faded[dest..dest + 16].copy_from_slice(&palette);
    }

    pub(super) fn safari_clear_monbg(&mut self, r: &mut Reaction, battler: u8) {
        if r.monbg_task.is_some() {
            let sprite = self.state.mon_sprites[usize::from(battler)];
            self.sprites.slot_mut(sprite).invisible = false;
        }
        let task = self.create_task(TaskFunction::SafariMonBgClear, 5);
        self.tasks.pool.slots[usize::from(task)].data[2] = i16::from(battler);
    }

    pub fn safari_monbg_clear(&mut self, task: u8) {
        let t = &mut self.tasks.pool.slots[usize::from(task)];
        t.data[1] = t.data[1].wrapping_add(1);
        if t.data[1] == 1 {
            return;
        }
        let static_bg =
            t.function == crate::field_tasks::Function::Battle(TaskFunction::StaticMonBgClear);
        let plane = usize::from(!static_bg && t.data[2] == 0);
        let update = self.state.reaction.as_mut().unwrap().monbg_task.take();
        if update.is_some() || static_bg {
            let bg = &mut self.state.backgrounds;
            bg.anim_tiles.fill(0);
            bg.queue_anim_tiles(0x4000 + plane * 0x2000, 0x2000);
            bg.planes[plane].cpu_map.fill(0);
            bg.queue_anim_map(plane, 0x800);
            bg.planes[plane].scroll = [0; 2];
            if let Some(update) = update {
                self.tasks.pool.destroy(update);
            }
        }
        self.tasks.pool.destroy(task);
    }
}
