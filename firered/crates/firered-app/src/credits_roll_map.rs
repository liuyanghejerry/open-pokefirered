//! Credits-only overworld camera and BGs. No field object events or script input
//! are spawned by MapLdr_Credits; the large walking OBJ belongs to credits.c.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::events::MapEvents;
use firered_data::maps::{GameMap, TileEntry};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
pub(crate) struct MapSpec {
    pub name: &'static str,
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

// Verbatim operands of sOverworldCmd_* in original src/credits.c.
pub(crate) const MAPS: [MapSpec; 13] = [
    MapSpec {
        name: "Route23",
        x: 11,
        y: 107,
        dx: 0,
        dy: 1,
    },
    MapSpec {
        name: "ViridianCity",
        x: 30,
        y: 34,
        dx: 0,
        dy: -1,
    },
    MapSpec {
        name: "PewterCity",
        x: 20,
        y: 26,
        dx: 0,
        dy: -1,
    },
    MapSpec {
        name: "CeruleanCity",
        x: 8,
        y: 6,
        dx: 1,
        dy: 1,
    },
    MapSpec {
        name: "Route25",
        x: 25,
        y: 6,
        dx: 1,
        dy: 0,
    },
    MapSpec {
        name: "VermilionCity",
        x: 9,
        y: 7,
        dx: 1,
        dy: 1,
    },
    MapSpec {
        name: "Route10",
        x: 11,
        y: 68,
        dx: 0,
        dy: 1,
    },
    MapSpec {
        name: "CeladonCity",
        x: 48,
        y: 16,
        dx: -1,
        dy: 0,
    },
    MapSpec {
        name: "SaffronCity",
        x: 39,
        y: 5,
        dx: 0,
        dy: 1,
    },
    MapSpec {
        name: "Route17",
        x: 7,
        y: 43,
        dx: 0,
        dy: 1,
    },
    MapSpec {
        name: "FuchsiaCity",
        x: 28,
        y: 5,
        dx: 0,
        dy: 1,
    },
    MapSpec {
        name: "CinnabarIsland",
        x: 13,
        y: 17,
        dx: 0,
        dy: -1,
    },
    MapSpec {
        name: "Route21_North",
        x: 8,
        y: 20,
        dx: 0,
        dy: -1,
    },
];

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LoadStep {
    pub done: bool,
    /// Original MapLdr_Credits state8 calls FadeSelectedPals(FROM_BLACK).
    pub start_fade: bool,
    /// State2 restores normal overworld graphics registers before the credits
    /// window/darken registers are installed at outer-state3 completion.
    pub reset_gpu: bool,
}

pub(crate) struct CreditsMapScene {
    map: GameMap,
    events: MapEvents,
    neighbours: HashMap<String, GameMap>,
    which: Option<u8>,
    loader: u8,
    visible: bool,
    camera_active: bool,
    camera_wait: u16,
    scroll_remaining: u16,
    camera_x: i32,
    camera_y: i32,
    field_updates: u64,
    pan_pixels: u16,
    anim_counters: [u16; 2],
    anim_keys: [String; 2],
}

fn animations() -> &'static firered_data::tileset_anims::Anims {
    static ANIMS: OnceLock<firered_data::tileset_anims::Anims> = OnceLock::new();
    ANIMS.get_or_init(firered_data::tileset_anims::Anims::load)
}

impl CreditsMapScene {
    pub(crate) fn new(initial_map: GameMap, camera_x: i32, camera_y: i32) -> Self {
        let events =
            MapEvents::parse(initial_map.events_json()).expect("credits initial map events");
        let (primary, secondary) = initial_map.tileset_keys();
        let mut scene = Self {
            map: initial_map,
            events,
            neighbours: HashMap::new(),
            which: None,
            loader: 0,
            visible: true,
            camera_active: false,
            camera_wait: 0,
            scroll_remaining: 0,
            camera_x,
            camera_y,
            field_updates: 0,
            pan_pixels: 0,
            anim_counters: [0; 2],
            anim_keys: [primary, secondary],
        };
        scene.load_neighbours();
        scene
    }

    fn load_neighbours(&mut self) {
        self.neighbours.clear();
        for name in self
            .events
            .connections
            .iter()
            .filter_map(|c| c.map_name.as_ref())
        {
            if let Some(map) = GameMap::load(name) {
                self.neighbours.insert(name.clone(), map);
            }
        }
    }

    /// One call of SetUpScrollSceneForCredits. MAP calls this in its original
    /// synchronous loop; MAPNEXT calls once per outer credits callback.
    pub(crate) fn load_step(&mut self, which: u8, outer: &mut u8) -> LoadStep {
        let mut event = LoadStep::default();
        match *outer {
            0 => {
                self.which = Some(which);
                self.camera_active = false;
                self.camera_wait = 1;
                self.scroll_remaining = 0;
                self.pan_pixels = 0;
                self.field_updates = 0;
                *outer = 1;
            }
            1 => {
                // WarpIntoMap changes the logical header here; native palette
                // transfer remains disabled until loader8. Previous BG VRAM is
                // already black from MAPNEXT/MON's completed palette fade.
                self.loader = 0;
                *outer = 2;
            }
            2 => match self.loader {
                0 => {
                    let spec = MAPS[usize::from(which)];
                    self.map = GameMap::load(spec.name).expect("original credits panorama exists");
                    self.events =
                        MapEvents::parse(self.map.events_json()).expect("credits map events");
                    self.load_neighbours();
                    self.visible = false;
                    // Backup grid has7 left/top cells; native vertical pan32
                    // plus the BG VOFS8 exposes40 pixels below that origin.
                    self.camera_x = spec.x * 16 - 112;
                    self.camera_y = spec.y * 16 - 72;
                    let (primary, secondary) = self.map.tileset_keys();
                    self.anim_keys = [primary, secondary];
                    self.loader = 1;
                }
                1 => {
                    self.loader = 2;
                }
                2 => {
                    self.loader = 3;
                    event.reset_gpu = true;
                }
                3..=6 => {
                    // The software asset load is synchronous. There is no
                    // in-flight DMA in this host; original state6's busy leaf
                    // is therefore false. The state/caller loop is retained.
                    self.loader += 1;
                }
                7 => {
                    self.visible = true;
                    self.loader = 8;
                }
                8 => {
                    self.anim_counters = [0; 2];
                    self.loader = 9;
                    event.start_fade = true;
                }
                _ => {
                    *outer = 3;
                }
            },
            3 => {
                self.camera_active = true;
                *outer = 0;
                event.done = true;
            }
            _ => unreachable!("original credits map outer state"),
        }
        event
    }

    /// Called after RollCredits; only original ret1/odd callbacks drive the
    /// camera and tilesets. The controller owns the odd/even byte itself.
    pub(crate) fn tick(&mut self, allow_overworld_cb: bool) {
        if !allow_overworld_cb {
            return;
        }
        self.field_updates += 1;
        if self.camera_active {
            if self.camera_wait != 0 {
                self.camera_wait -= 1;
            } else if self.scroll_remaining == 0 && self.pan_pixels != 0 {
                // The following END command stops on its own update.
                self.camera_active = false;
            } else {
                if self.scroll_remaining == 0 {
                    self.scroll_remaining = 0x500;
                }
                let spec = MAPS[usize::from(self.which.expect("credits camera map"))];
                self.camera_x += spec.dx;
                self.camera_y += spec.dy;
                self.scroll_remaining -= 1;
                self.pan_pixels += 1;
            }
        }
        for i in 0..2 {
            let key = &self.anim_keys[i];
            let cycle = animations().cycle(key);
            if cycle == 0 {
                continue;
            }
            self.anim_counters[i] = (self.anim_counters[i] + 1) % cycle;
            animations().apply(key, self.anim_counters[i], &mut |index, pixels| {
                self.map.set_tile(index, pixels)
            });
        }
    }

    fn block_at(&self, x: i32, y: i32) -> u16 {
        if x >= 0 && y >= 0 && x < self.map.map_width() as i32 && y < self.map.map_height() as i32 {
            return self.map.block_at(x, y);
        }
        let dims = |name: &str| {
            self.neighbours
                .get(name)
                .map(|m| (m.map_width() as i32, m.map_height() as i32))
        };
        if let Some((name, nx, ny)) = firered_data::events::resolve_connection_view(
            &self.events,
            self.map.map_width() as i32,
            self.map.map_height() as i32,
            x,
            y,
            &dims,
        ) {
            if let Some(neighbour) = self.neighbours.get(&name) {
                return neighbour.block_at(nx, ny);
            }
        }
        self.map.block_at(x, y)
    }

    pub(crate) fn draw_raw(&self, fb: &mut FrameBuffer) {
        self.draw_impl(fb, None);
    }

    pub(crate) fn draw_raw_with_banks(&self, fb: &mut FrameBuffer, banks: &mut [u8]) {
        assert_eq!(banks.len(), 240 * 160);
        banks.fill(0);
        self.draw_impl(fb, Some(banks));
    }

    fn draw_impl(&self, fb: &mut FrameBuffer, mut banks: Option<&mut [u8]>) {
        fb.clear(Rgba::BLACK);
        if !self.visible {
            return;
        }
        let expand = |c: u8| {
            let q = c >> 3;
            (q << 3) | (q >> 2)
        };
        let palettes: [[Rgba; 16]; 13] = std::array::from_fn(|bank| {
            self.map
                .palette(bank as u8)
                .map(|c| Rgba::new(expand(c.r), expand(c.g), expand(c.b), 255))
        });
        fb.clear(palettes[0][0]);
        let (mx0, my0) = (self.camera_x.div_euclid(16), self.camera_y.div_euclid(16));
        let (mx1, my1) = (
            (self.camera_x + 239).div_euclid(16),
            (self.camera_y + 159).div_euclid(16),
        );
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                let Some(metatile) = self
                    .map
                    .metatile(GameMap::block_metatile_id(self.block_at(mx, my)))
                else {
                    continue;
                };
                // Lower BG3 first, then BG2/BG1. Transparent index0 leaves the
                // lower plane (or backdrop), so equal BG priority is never guessed.
                for plane in metatile.layer.bg_entries(&metatile.entries).iter().rev() {
                    for (quadrant, &word) in plane.iter().enumerate() {
                        let entry = TileEntry::decode(word);
                        let Some(tile) = self.map.tile(entry.tile) else {
                            continue;
                        };
                        let ox = mx * 16 - self.camera_x + (quadrant % 2) as i32 * 8;
                        let oy = my * 16 - self.camera_y + (quadrant / 2) as i32 * 8;
                        for y in 0..8usize {
                            for x in 0..8usize {
                                let (sx, sy) = (ox + x as i32, oy + y as i32);
                                if !(0..240).contains(&sx) || !(0..160).contains(&sy) {
                                    continue;
                                }
                                let tx = if entry.hflip { 7 - x } else { x };
                                let ty = if entry.vflip { 7 - y } else { y };
                                let index = tile[ty * 8 + tx];
                                if index == 0 {
                                    continue;
                                }
                                fb.set_pixel(
                                    sx as u32,
                                    sy as u32,
                                    palettes[usize::from(entry.pal).min(12)][usize::from(index)],
                                );
                                if let Some(output) = banks.as_deref_mut() {
                                    output[(sy * 240 + sx) as usize] = entry.pal;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"map":self.map.name(),"which":self.which,"loader":self.loader,
            "visible":self.visible,"camera":[self.camera_x,self.camera_y],"field_updates":self.field_updates,
            "camera_active":self.camera_active,"camera_wait":self.camera_wait,
            "scroll_remaining":self.scroll_remaining,"pan_pixels":self.pan_pixels,"anim_counters":self.anim_counters})
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-credits-roll/oracle/credits_roll_map_tests.rs"]
mod original_rom_tests;
