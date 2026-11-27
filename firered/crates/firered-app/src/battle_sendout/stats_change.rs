//! Shared `AnimTask_StatsChange` / `StatsChangeAnimation_Step1..3` owner on
//! `battle_sendout`'s native task pool, `BG1`, `ST_OAM_OBJ_WINDOW`, and `SfxBus`.
use super::{reaction::Reaction, sprites::Slot, Host, TaskFunction};

const SE_M_STAT_INCREASE: u16 = 232;
const SE_M_STAT_DECREASE: u16 = 238;
const STAT_ANIM_PALETTE_IDS: [u8; 7] = [0, 1, 3, 5, 6, 2, 4];

pub(super) fn decode_stats_change_arg(arg: u8) -> Option<(bool, u8, bool)> {
    match arg {
        15..=21 => Some((false, STAT_ANIM_PALETTE_IDS[usize::from(arg - 15)], false)),
        22..=28 => Some((true, STAT_ANIM_PALETTE_IDS[usize::from(arg - 22)], false)),
        39..=45 => Some((false, STAT_ANIM_PALETTE_IDS[usize::from(arg - 39)], true)),
        46..=52 => Some((true, STAT_ANIM_PALETTE_IDS[usize::from(arg - 46)], true)),
        55 => Some((false, 0xFF, false)),
        56 => Some((false, 0xFF, true)),
        57 => Some((true, 0xFF, false)),
        58 => Some((true, 0xFF, true)),
        _ => None,
    }
}

impl Host<'_> {
    pub(super) fn begin_stats_change(&mut self, r: &mut Reaction, priority: u8) {
        let Some((goes_down, anim_stat_id, sharply)) = decode_stats_change_arg(r.chooser) else {
            return;
        };
        let id = self.create_task(TaskFunction::StatsChange(1), priority);
        let d = &mut self.tasks.pool.slots[usize::from(id)].data;
        d[8] = i16::from(goes_down);
        d[9] = i16::from(anim_stat_id);
        d[13] = i16::from(sharply);
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn stats_change_task(&mut self, task: u8, step: u8) {
        match step {
            1 => {
                let battler1 = self.state.animation_battlers[0];
                let battler2 = battler1 ^ 2;
                let partner_sprite = if usize::from(battler2) < self.state.mon_sprites.len() {
                    self.state.mon_sprites[usize::from(battler2)]
                } else {
                    64
                };
                let mut higher_priority = 0i16;
                let bg = &mut self.state.backgrounds;
                bg.window_registers[0] = 0;
                bg.window_registers[1] = 0;
                bg.winin = 0x3f3f;
                bg.winout = 0x3f3d;
                bg.dispcnt |= 0x8000;
                bg.bldcnt = 0x3f42;
                bg.bldalpha = 0x1000;
                bg.planes[0].gpu.priority = 0;
                bg.planes[0].gpu.screen_size = 0;
                bg.planes[0].gpu.char_base = 1;
                bg.planes[0].enabled = true;
                if self.state.flags.double()
                    && matches!(self.position(battler1), 0 | 3)
                    && partner_sprite < 64
                    && self.sprites.slot(partner_sprite).in_use
                    && !self.sprites.slot(partner_sprite).invisible
                {
                    let cur = self.sprites.slot(partner_sprite).priority;
                    self.sprites.slot_mut(partner_sprite).priority = cur.saturating_sub(1);
                    self.state.backgrounds.planes[0].gpu.priority = 1;
                    higher_priority = 1;
                }
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                d[6] = higher_priority;
                d[7] = i16::from(partner_sprite);
                d[14] = i16::from(battler1);
                self.set_task_function(task, TaskFunction::StatsChange(2));
            }
            2 => {
                let (goes_down, anim_stat_id, sharply, battler1) = {
                    let d = &self.tasks.pool.slots[usize::from(task)].data;
                    (d[8] != 0, d[9] as u8, d[13] != 0, d[14] as u8)
                };
                let parent_id = self.state.mon_sprites[usize::from(battler1)];
                let copy_id = if parent_id < 64 && self.sprites.slot(parent_id).in_use {
                    let p = self.sprites.slot(parent_id).clone();
                    let mut copy = Slot::new(p.width, p.height, p.x, p.y, p.subpriority);
                    copy.x2 = p.x2;
                    copy.y2 = p.y2;
                    copy.center_x = p.center_x;
                    copy.center_y = p.center_y;
                    copy.priority = p.priority;
                    copy.hflip = p.hflip;
                    copy.vflip = p.vflip;
                    copy.oam_hflip = p.oam_hflip;
                    copy.oam_vflip = p.oam_vflip;
                    copy.coord_offset = p.coord_offset;
                    copy.affine_double = p.affine_double;
                    copy.matrix = p.matrix;
                    copy.using_sheet = true;
                    copy.sheet_start = p.tile_num;
                    copy.tile_num = p.tile_num;
                    copy.image_paused = true;
                    copy.obj_window = true;
                    copy.invisible = false;
                    self.sprites.create(copy)
                } else {
                    64
                };
                let mut unique_tiles: Vec<[u8; 32]> = vec![[0u8; 32]];
                let mut map_entries = [0u16; 1024];
                for ty in 0..32usize {
                    for tx in 0..32usize {
                        let mut tile = [0u8; 32];
                        for yy in 0..8usize {
                            for xx in 0..8usize {
                                let q = firered_data::battle_bg::stat_change_mask_index(
                                    goes_down,
                                    tx * 8 + xx,
                                    ty * 8 + yy,
                                ) & 15;
                                tile[yy * 4 + xx / 2] |= q << ((xx & 1) * 4);
                            }
                        }
                        let idx = if let Some(pos) = unique_tiles.iter().position(|t| t == &tile) {
                            pos
                        } else {
                            let pos = unique_tiles.len();
                            unique_tiles.push(tile);
                            pos
                        };
                        map_entries[ty * 32 + tx] = (8u16 << 12) | (idx as u16);
                    }
                }
                let bg = &mut self.state.backgrounds;
                bg.anim_tiles.fill(0);
                for (i, tile) in unique_tiles.iter().enumerate() {
                    bg.anim_tiles[i * 32..(i + 1) * 32].copy_from_slice(tile);
                }
                bg.planes[0].cpu_map[..1024].copy_from_slice(&map_entries);
                bg.planes[0].scroll = [if goes_down { 64 } else { 0 }, 0];
                bg.queue_anim_tiles_from(0, 0x4000, unique_tiles.len() * 32);
                bg.queue_anim_map(0, 1024);
                let pal = firered_data::battle_bg::stat_change_mask_palette(anim_stat_id);
                self.palettes.load(128, &pal);
                let se = if goes_down { SE_M_STAT_DECREASE } else { SE_M_STAT_INCREASE };
                let pan = self.general_panning(-64);
                self.sfx.play_panned(se, pan);
                let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                d[0] = i16::from(copy_id);
                d[1] = if goes_down { -3 } else { 3 };
                d[2] = 0;
                d[3] = 0;
                d[4] = if sharply { 13 } else { 10 };
                d[5] = if sharply { 30 } else { 20 };
                d[10] = 0;
                d[11] = 0;
                d[12] = 0;
                d[15] = 0;
                self.set_task_function(task, TaskFunction::StatsChange(3));
            }
            3 => {
                let mut finish = false;
                let mut reset_bg = false;
                let mut alpha_reg = None;
                let (copy_id, higher_priority, partner_sprite, scroll_step) = {
                    let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                    let scroll_step = d[1];
                    match d[15] {
                        0 => {
                            let prev = d[11];
                            d[11] = d[11].wrapping_add(1);
                            if prev > 0 {
                                d[11] = 0;
                                d[12] = d[12].wrapping_add(1);
                                alpha_reg = Some((d[12] as u16) | (((16 - d[12]) as u16) << 8));
                                if d[12] == d[4] {
                                    d[15] += 1;
                                }
                            }
                        }
                        1 => {
                            d[10] = d[10].wrapping_add(1);
                            if d[10] == d[5] {
                                d[15] += 1;
                            }
                        }
                        2 => {
                            let prev = d[11];
                            d[11] = d[11].wrapping_add(1);
                            if prev > 0 {
                                d[11] = 0;
                                d[12] = d[12].wrapping_sub(1);
                                alpha_reg = Some((d[12] as u16) | (((16 - d[12]) as u16) << 8));
                                if d[12] == 0 {
                                    reset_bg = true;
                                    d[15] += 1;
                                }
                            }
                        }
                        _ => {
                            finish = true;
                        }
                    }
                    (d[0] as u8, d[6], d[7] as u8, scroll_step)
                };
                let bg = &mut self.state.backgrounds;
                bg.planes[0].scroll[1] = bg.planes[0].scroll[1].wrapping_add(scroll_step);
                if let Some(alpha) = alpha_reg {
                    bg.bldalpha = alpha;
                }
                if reset_bg {
                    bg.anim_tiles.fill(0);
                    bg.queue_anim_tiles(0x4000, 0x2000);
                    bg.planes[0].cpu_map.fill(0);
                    bg.queue_anim_map(0, 0x800);
                    bg.planes[0].scroll = [0, 0];
                }
                if finish {
                    bg.window_registers[0] = 0;
                    bg.window_registers[1] = 0;
                    bg.winin = 0x3f3f;
                    bg.winout = 0x3f3f;
                    bg.planes[0].gpu.char_base = 0;
                    bg.planes[0].gpu.priority = bg.planes[0].priority;
                    bg.planes[0].gpu.screen_size = bg.planes[0].screen_size;
                    bg.dispcnt &= !0x8000;
                    bg.bldcnt = 0;
                    bg.bldalpha = 0;
                    if copy_id < 64 {
                        self.sprites.destroy(copy_id);
                    }
                    if higher_priority == 1 && partner_sprite < 64 && self.sprites.slot(partner_sprite).in_use {
                        self.sprites.slot_mut(partner_sprite).priority =
                            self.sprites.slot(partner_sprite).priority.wrapping_add(1);
                    }
                    self.tasks.pool.destroy(task);
                    if let Some(r) = self.state.reaction.as_mut() {
                        r.visual = r.visual.wrapping_sub(1);
                    }
                }
            }
            _ => unreachable!("StatsChange step {step}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use dotzuki_engine::{render::{FrameBuffer, Rgba}, render_config::RenderConfig};
    use firered_data::{Mon, Pokedex};

    fn run_tasks(h: &mut Host<'_>) {
        let mut id = h.tasks.pool.first_active();
        while id < 16 {
            let i = usize::from(id);
            let next = h.tasks.pool.slots[i].next;
            if h.tasks.pool.slots[i].active {
                if let crate::field_tasks::Function::Battle(f) = h.tasks.pool.slots[i].function {
                    h.task_callback(id, f);
                }
            }
            id = next;
        }
    }

    #[test]
    fn stats_change_general_clips_bg1_to_objwin_plays_se_and_releases_shared_pool() {
        let dex = Pokedex::shared();
        let growth = dex.growth();
        let player = Mon::new(dex, "GYARADOS", 30, &["TACKLE"]);
        let enemy = Mon::new(dex, "RATTATA", 30, &["TACKLE"]);
        let mut o = Opening::new(NativeFlags(0), [0, 1, 2, 3], [0; 4], 0);
        o.state.backgrounds.load_battle_terrain(o.state.terrain, &mut o.palettes).unwrap();
        let mut tasks = crate::field_tasks::FieldTasks::default();
        let mut sfx = crate::sfx::SfxBus::new();
        sfx.enable_external_audio();
        let mut h = Host {
            state: &mut o.state,
            sprites: &mut o.sprites,
            palettes: &mut o.palettes,
            tasks: &mut tasks,
            sfx: &mut sfx,
            mons: LiveParty { player: vec![&player], enemy: vec![&enemy] },
            growth: &growth,
            dex_seen: &[],
            dex_caught: &[],
        };
        let battlers: Vec<_> = (0..2)
            .map(|b| BattlerHandoff {
                health: h.mon(h.party_mon(b)).clone(),
                picture: h.request_picture(b),
                substitute: false,
                transformed: false,
                sprite_present: true,
                visible: true,
                healthbox_visible: true,
                hp_numbers: b == 0,
            })
            .collect();
        h.seed_replacement(&battlers);
        h.cb2_sprites_and_oam();
        h.state.backgrounds.vblank_registers();
        h.sprites.vblank();
        h.palettes.vblank_transfer();
        h.state.backgrounds.global_dma_tail();

        let base_slots = h.sprites.slots.iter().filter(|s| s.in_use).count();
        let mut baseline_fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        h.sprites.draw_composited(&mut baseline_fb, h.palettes, &h.state.backgrounds);

        // Intimidate Attack -1 (`STAT_ANIM_MINUS1 + STAT_ATK - 1` = 22) on opponent (battler 1).
        h.command_general_animation(1, GeneralAnimation::StatsChange(22));
        let mut saw_objwin = false;
        let mut saw_blended_mon_pixels = false;
        let mut saw_stat_decrease_se = false;
        let mut completed = false;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);

        for _ in 0..240 {
            h.state.backgrounds.vblank_registers();
            h.sprites.vblank();
            h.palettes.vblank_transfer();
            h.state.backgrounds.global_dma_tail();
            h.sfx.begin_frame();
            h.run_controllers();
            h.cb2_sprites_and_oam();
            h.palette_tail();
            run_tasks(&mut h);
            let cmds = h.sfx.take_audio_commands();
            if cmds.iter().any(|c| format!("{c:?}").contains("238")) {
                saw_stat_decrease_se = true;
            }
            h.sfx.finish_frame();
            if h.sprites.published_oam.iter().any(|o| o.obj_window) {
                saw_objwin = true;
                h.sprites.draw_composited(&mut fb, h.palettes, &h.state.backgrounds);
                // Outside the opponent's 64x64 sprite box (144..208, 0..80), BG1 mask must be clipped!
                let mut outside_diff = 0usize;
                let mut inside_diff = 0usize;
                for y in 0..160usize {
                    for x in 0..240usize {
                        let i = (y * 240 + x) * 4;
                        if fb.data[i..i + 3] != baseline_fb.data[i..i + 3] {
                            if (144..208).contains(&x) && y < 80 {
                                inside_diff += 1;
                            } else {
                                outside_diff += 1;
                            }
                        }
                    }
                }
                assert_eq!(outside_diff, 0, "OBJWIN clips BG1 stat mask strictly to opponent silhouette");
                if inside_diff > 0 {
                    saw_blended_mon_pixels = true;
                }
            }
            if h.state.exec_mask == 0 && h.state.completed_mask & 2 != 0 {
                completed = true;
                break;
            }
        }
        assert!(completed, "General_StatsChange completed on shared NativeSendout controller");
        assert!(saw_objwin, "published ST_OAM_OBJ_WINDOW sprite copy");
        assert!(saw_blended_mon_pixels, "BG1 stat mask blended over opponent sprite pixels");
        assert!(saw_stat_decrease_se, "played SE_M_STAT_DECREASE");
        assert_eq!(
            h.sprites.slots.iter().filter(|s| s.in_use).count(),
            base_slots,
            "destroyed temporary OBJWIN copy cleanly"
        );
        assert_eq!(h.state.backgrounds.dispcnt & 0x8000, 0, "cleared DISPCNT_OBJWIN_ON");
        assert_eq!(h.state.backgrounds.bldcnt, 0, "cleared BLDCNT");
    }

    #[test]
    fn single_battle_entry_intimidate_runs_on_shared_native_sendout_pool() {
        use dotzuki_renderer::input::{GbButton, InputState};
        let dex = Pokedex::shared();
        let chart = firered_data::TypeChart::load();
        let growth = dex.growth();
        let mut lead = Mon::new(dex, "GYARADOS", 30, &["TACKLE"]);
        lead.ability = Some("INTIMIDATE".into());
        let mut b = crate::battle::Battle::new(dex, vec![lead], "RATTATA", 5, 42);
        assert!(b.connect_native_wild_opening(0, 0, NativeFlags(4)));

        let mut tasks = crate::field_tasks::FieldTasks::default();
        let mut sfx = crate::sfx::SfxBus::new();
        let mut saw_native_stats_change = false;
        let mut reached_menu = false;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);

        for f in 0..1500 {
            b.native_sendout_vblank();
            sfx.begin_frame();
            let mut input = InputState::new();
            input.begin_frame();
            if f % 8 == 0 && !b.debug_phase_is_menu() {
                input.press(GbButton::A);
            }
            if !b.native_single_opening_startup(&mut tasks, &mut sfx, dex, &[], &[])
                && !b.single_replacement_frame(dex, &input, &mut tasks, &mut sfx, &[], &[])
            {
                if !b.native_sendout_main(&mut tasks, &mut sfx, &growth, &[], &[]) {
                    b.update_main_callback(dex, &chart, &input);
                }
                b.native_capture_controllers(&mut tasks, &mut sfx, &growth, &[], &[]);
                b.native_sendout_sprite_tail(&mut tasks, &mut sfx, &growth, &[], &[]);
                b.native_text_printer(&input, sfx.native_se_playing());
                b.native_sendout_palette_tail();
                let mut id = tasks.pool.first_active();
                while id < 16 {
                    let i = usize::from(id);
                    let next = tasks.pool.slots[i].next;
                    if tasks.pool.slots[i].active {
                        if let crate::field_tasks::Function::Battle(func) = tasks.pool.slots[i].function {
                            b.native_sendout_task(id, func, &mut tasks, &mut sfx, &growth, &[], &[]);
                        }
                    }
                    id = next;
                }
                b.native_sendout_record_task_tail(&tasks);
            }
            sfx.finish_frame();
            b.draw(&mut fb);
            if let Some(dbg) = b.native_sendout_debug() {
                if dbg["reaction"]["label"] == "General_StatsChange" && dbg["reaction"]["active"] == true {
                    saw_native_stats_change = true;
                }
            }
            if b.debug_phase_is_menu() {
                reached_menu = true;
                break;
            }
        }
        assert!(saw_native_stats_change, "entry Intimidate executed General_StatsChange on NativeSendout");
        assert!(reached_menu, "single battle reached action menu cleanly after shared stat-change anim");
    }
}
