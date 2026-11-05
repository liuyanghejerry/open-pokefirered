//! General_GhostGetOut's BG transitions, scary-face overlay and HBlank wave.
//! GPU BGCNT edits stay separate from the BG manager's saved char-base config.
use super::{reaction::Reaction, scanline::Scanline, Host, TaskFunction};
use crate::field_tasks::Function;

const GHOST_TILES: &[u8] = include_bytes!("../../../../assets/battle_anim_native/ghost.4bpp");
const GHOST_MAP: &[u8] = include_bytes!("../../../../assets/battle_anim_native/ghost.bin");
const GHOST_PAL: &[u8] = include_bytes!("../../../../assets/battle_anim_native/ghost.gbapal");
const FACE_TILES: &[u8] = include_bytes!("../../../../assets/battle_anim_native/scary_face.4bpp");
const FACE_MAP: &[u8] = include_bytes!("../../../../assets/battle_anim_native/scary_face.bin");
const FACE_PAL: &[u8] = include_bytes!("../../../../assets/battle_anim_native/scary_face.gbapal");
const BLUE: u16 = (23 << 5) | (25 << 10);

fn palette(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .collect()
}

impl Host<'_> {
    pub(super) fn begin_background_fade(&mut self, r: &mut Reaction, background: i16) {
        assert!(
            background == -1 || background == 2,
            "original BG_GHOST or restorebg"
        );
        let task = self.create_task(TaskFunction::FadeToBackground, 5);
        self.tasks.pool.slots[usize::from(task)].data[0] = background;
        r.background_fade = 1;
    }

    pub(super) fn fade_to_background(&mut self, task: u8) {
        let d = self.tasks.pool.slots[usize::from(task)].data;
        if d[10] == 0 {
            self.palettes.begin_hardware(0xe8, 0, 0, 16, 0);
            self.tasks.pool.slots[usize::from(task)].data[10] = 1;
            return;
        }
        if self.palettes.active() {
            return;
        }
        match d[10] {
            1 => {
                self.tasks.pool.slots[usize::from(task)].data[10] = 2;
                self.state.reaction.as_mut().unwrap().background_fade = 2;
            }
            2 => {
                let bg = &mut self.state.backgrounds;
                if d[0] == -1 {
                    bg.load_battle_terrain(self.state.terrain, self.palettes)
                        .unwrap();
                } else {
                    bg.vram[0x8000..0x8000 + GHOST_TILES.len()].copy_from_slice(GHOST_TILES);
                    bg.vram[0xd000..0xd000 + GHOST_MAP.len()].copy_from_slice(GHOST_MAP);
                    self.palettes.load(32, &palette(GHOST_PAL));
                }
                self.palettes.begin_hardware(0xe8, 0, 16, 0, 1);
                self.tasks.pool.slots[usize::from(task)].data[10] = 3;
            }
            3 => {
                self.tasks.pool.destroy(task);
                self.state.reaction.as_mut().unwrap().background_fade = 0;
            }
            _ => unreachable!("Task_FadeToBg state"),
        }
    }

    pub(super) fn begin_ghost_get_out(&mut self, r: &mut Reaction, priority: u8) {
        assert_eq!((self.state.animation_battlers[0], self.state.animation_battlers[1]), (1, 0));
        assert!(!self.state.flags.double());
        let task = self.create_task(TaskFunction::GhostGetOut(0), priority);
        self.ghost_get_out(task, 0);
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn ghost_get_out(&mut self, task: u8, phase: u8) {
        let mut d = self.tasks.pool.slots[usize::from(task)].data;
        let mut advance = true;
        if phase == 0 {
            match d[15] {
                0 => {
                    self.bg_priorities(2, 1);
                    d[1] = 0;
                    d[2] = 0;
                    d[3] = 16;
                    let id = self.state.mon_sprites[usize::from(self.state.animation_battlers[0])];
                    let sprite = self.sprites.slot_mut(id);
                    d[4] = i16::from(id);
                    d[5] = i16::from(sprite.priority);
                    d[6] = 256 + 16 * i16::from(sprite.palette);
                    sprite.semi_transparent = true;
                    sprite.priority = 3;
                    d[7] = 128;
                }
                1 => {
                    d[1] += 1;
                    if d[1] & 1 != 0 {
                        advance = false;
                    } else {
                        self.blend_ghost(&d, d[2] as u8);
                        if d[2] <= 11 {
                            d[2] += 1;
                            advance = false;
                        } else {
                            d[1] = 0;
                            d[2] = 0;
                            self.ghost_blend(0x3f44, 0, 16);
                        }
                    }
                }
                2 => {
                    let bg = &mut self.state.backgrounds;
                    bg.planes[1].gpu.char_base = 1;
                    bg.planes[1].gpu.screen_size = 0;
                    bg.planes[1].scroll = [0; 2];
                    bg.planes[1].live_scroll = [0; 2];
                    bg.anim_tiles.fill(0);
                    bg.anim_tiles[..FACE_TILES.len()].copy_from_slice(FACE_TILES);
                    // LoadBgTiles uses saved char-base 0 and offset 0x300.
                    // Hardware char-base 1 sees it as tile 0x100.
                    bg.queue_anim_tiles(0x6000, 0x2000);
                    self.palettes.load(144, &palette(FACE_PAL));
                }
                3 => {
                    let bg = &mut self.state.backgrounds;
                    for (i, bytes) in FACE_MAP.chunks_exact(2).enumerate() {
                        let word = u16::from_le_bytes([bytes[0], bytes[1]]);
                        bg.planes[1].cpu_map[i] = ((word & 0xfff) + 256) | 0x9000;
                    }
                    bg.queue_anim_map(1, 0x800);
                }
                4 => {
                    d[1] += 1;
                    if d[1] & 1 != 0 {
                        advance = false;
                    } else {
                        d[2] += 1;
                        d[3] -= 1;
                        self.ghost_blend(0x3f44, d[2], d[3]);
                        if d[3] != 0 {
                            advance = false;
                        } else {
                            d[1] = 0;
                            d[2] = 0;
                            d[3] = 16;
                            self.ghost_blend(0x3f42, 0, 16);
                            self.bg_priorities(1, 2);
                        }
                    }
                }
                5 => self.ghost_bg1_enabled(false),
                6 => {
                    let sprite = self.sprites.slot(d[4] as u8);
                    let y = (sprite.y + sprite.y2 - 32).max(0) as u8;
                    d[10] = i16::from(self.begin_ghost_wave(y));
                }
                7 => {
                    self.palettes
                        .blend(d[7] as usize, 16, 12, 31 | (31 << 5) | (29 << 10));
                    self.ghost_bg1_enabled(true);
                    self.tasks.pool.slots[usize::from(task)].function =
                        Function::Battle(TaskFunction::GhostGetOut(1));
                    d[15] = 0;
                }
                _ => unreachable!("GhostGetOut Step1"),
            }
        } else if phase == 1 {
            d[1] += 1;
            d[8] = d[1] & 1;
            let sine = firered_data::trig::sine_table()[d[1] as usize] / 18;
            if d[8] == 0 {
                d[2] = sine;
            } else {
                d[3] = 16 - sine;
            }
            self.state.backgrounds.bldalpha = d[2] as u16 | ((d[3] as u16) << 8);
            advance = false;
            if d[1] == 128 {
                d[15] = 0;
                self.tasks.pool.slots[usize::from(task)].data = d;
                self.tasks.pool.slots[usize::from(task)].function =
                    Function::Battle(TaskFunction::GhostGetOut(2));
                self.ghost_get_out(task, 2);
                return;
            }
        } else {
            match d[15] {
                0 => {
                    self.state.backgrounds.scanline.as_mut().unwrap().state = 3;
                    self.palettes.blend(d[7] as usize, 16, 12, BLUE);
                }
                1 => {
                    self.ghost_blend(0x3f44, 16, 0);
                    d[2] = 16;
                    d[3] = 0;
                }
                2 => {
                    d[2] -= 1;
                    d[3] += 1;
                    self.ghost_blend(0x3f44, d[2], d[3]);
                    if d[3] <= 15 {
                        advance = false;
                    } else {
                        self.bg_priorities(2, 2);
                    }
                }
                3 => {
                    let bg = &mut self.state.backgrounds;
                    bg.anim_tiles.fill(0);
                    bg.queue_anim_tiles(0x6000, 0x2000);
                    bg.planes[1].cpu_map.fill(0);
                    bg.queue_anim_map(1, 0x800);
                    self.palettes.load(144, &[0; 16]);
                    bg.planes[1].gpu.char_base = 0;
                    d[1] = 12;
                }
                4 => {
                    self.blend_ghost(&d, d[1] as u8);
                    if d[1] != 0 {
                        d[1] -= 1;
                        advance = false;
                    } else {
                        self.ghost_blend(0x3f44, 0, 16);
                    }
                }
                5 => {
                    let sprite = self.sprites.slot_mut(d[4] as u8);
                    sprite.priority = d[5] as u8;
                    sprite.semi_transparent = false;
                    self.bg_priorities(1, 1);
                    self.ghost_blend(0, 0, 0);
                    self.tasks.pool.destroy(task);
                    self.state.reaction.as_mut().unwrap().visual -= 1;
                }
                _ => unreachable!("GhostGetOut Step3"),
            }
        }
        if advance {
            d[15] += 1;
        }
        self.tasks.pool.slots[usize::from(task)].data = d;
    }

    fn bg_priorities(&mut self, bg1: u8, bg2: u8) {
        self.state.backgrounds.planes[0].gpu.priority = bg1;
        self.state.backgrounds.planes[1].gpu.priority = bg2;
    }
    fn ghost_blend(&mut self, control: u16, eva: i16, evb: i16) {
        self.state.backgrounds.bldcnt = control;
        self.state.backgrounds.bldalpha = eva as u16 | ((evb as u16) << 8);
    }
    fn blend_ghost(&mut self, d: &[i16; 16], coefficient: u8) {
        self.palettes.blend(d[6] as usize, 16, coefficient, BLUE);
        self.palettes.blend(d[7] as usize, 16, coefficient, BLUE);
    }
    fn ghost_bg1_enabled(&mut self, enabled: bool) {
        let bg = &mut self.state.backgrounds;
        bg.planes[0].enabled = enabled;
        if enabled {
            bg.dispcnt |= 0x200;
        } else {
            bg.dispcnt &= !0x200;
        }
    }

    fn begin_ghost_wave(&mut self, y: u8) -> u8 {
        assert!(
            usize::from(y) + 64 <= 160,
            "visible single ghost's wave bounds"
        );
        let wave =
            std::array::from_fn(|i| firered_data::trig::sine_table()[(i * 4) & 255] * 8 / 256);
        let mut rows = [0; 160];
        rows[usize::from(y)..usize::from(y) + 64].copy_from_slice(&wave[..64]);
        self.state.backgrounds.scanline = Some(Scanline {
            buffers: [rows; 2],
            source: 0,
            state: 1,
            win0v: 0,
            live: None,
            plane: 0,
            update_window: false,
            wave: Some(wave),
            stop_wave: false,
        });
        let task = self.create_task(TaskFunction::GhostWave, 0);
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        d[0] = i16::from(y);
        d[1] = i16::from(y) + 64;
        d[2] = 64;
        d[6] = 4;
        d[7] = 1;
        task
    }

    pub(super) fn ghost_wave_task(&mut self, task: u8) {
        let bg = &mut self.state.backgrounds;
        let scan = bg.scanline.as_mut().unwrap();
        if scan.stop_wave {
            self.tasks.pool.destroy(task);
            return;
        }
        let d = &mut self.tasks.pool.slots[usize::from(task)].data;
        let wave = scan.wave.as_ref().unwrap();
        for y in d[0]..d[1] {
            scan.buffers[scan.source][y as usize] =
                wave[(d[3] + y - d[0]) as usize].wrapping_add(bg.planes[0].scroll[0]);
        }
        if d[4] != 0 {
            d[4] -= 1;
        } else {
            d[4] = d[5];
            d[3] += 1;
            if d[3] == d[2] {
                d[3] = 0;
            }
        }
    }
}
