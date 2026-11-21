//! REGIONMAP_TYPE_NORMAL shares the native cursor, palettes and map layouts with FLY.
use super::*;

const SWITCH: (i16, i16) = (21, 11);

impl FlyMap {
    pub(super) fn town_hint(&self) -> u8 {
        let p = (self.cursor.x, self.cursor.y);
        if p == CANCEL {
            2
        } else if p == SWITCH && self.flag("FLAG_SYS_SEVII_MAP_123") {
            3
        } else if self.visited(self.dungeon(p.0, p.1), true) {
            4
        } else {
            0
        }
    }

    pub(super) fn town_input(
        &mut self,
        held: u16,
        new: u16,
        repeated: u16,
        sfx: &mut crate::sfx::SfxBus,
    ) {
        let town = self.town.unwrap();
        match town.panel {
            TownPanel::Switch { previous, age } => {
                // Six setup callbacks, nine alpha steps, seven dimming steps and five cursor loads.
                if age < 27 {
                    self.town.as_mut().unwrap().panel = TownPanel::Switch {
                        previous,
                        age: age + 1,
                    };
                    return;
                }
                let max = if self.flag("FLAG_SYS_SEVII_MAP_4567") {
                    3
                } else {
                    1
                };
                let old = self.region;
                if new & 64 != 0 {
                    self.region = self.region.saturating_sub(1);
                }
                if new & 128 != 0 {
                    self.region = (self.region + 1).min(max);
                }
                if self.region != old {
                    sfx.play(firered_data::sfx::SE_BAG_CURSOR);
                }
                if new & 3 != 0 {
                    if new & 1 != 0 {
                        sfx.play(199);
                    } else {
                        self.region = previous;
                    }
                    self.town.as_mut().unwrap().panel = TownPanel::Map;
                    self.names_visible = true;
                    self.top_right = 3;
                }
                return;
            }
            TownPanel::Guide(age) => {
                self.town.as_mut().unwrap().panel = if age >= 91 && new & 3 != 0 {
                    TownPanel::GuideClosing(8)
                } else {
                    TownPanel::Guide(age.saturating_add(1))
                };
                return;
            }
            TownPanel::GuideClosing(step) => {
                self.town.as_mut().unwrap().panel = if step == 0 {
                    self.names_visible = true;
                    TownPanel::Map
                } else {
                    TownPanel::GuideClosing(step - 1)
                };
                return;
            }
            TownPanel::Map => (),
        }
        let switch = self.flag("FLAG_SYS_SEVII_MAP_123");
        let old_snap = self.cursor.snap;
        let moving = self.cursor.moving;
        let event = self.cursor.input(held, new, repeated, self.player);
        match event {
            CursorInput::MoveStart => self.cursor.snap = 0,
            CursorInput::MoveEnd => {
                if !moving && repeated & 8 != 0 && switch {
                    let mut snap = (old_snap + 1) % 3;
                    if snap == 0 && self.region != town.home {
                        snap = 1;
                    }
                    let p = [self.player, SWITCH, CANCEL][usize::from(snap)];
                    self.cursor = Cursor::new(p.0, p.1);
                    self.cursor.snap = snap;
                }
                self.top_right = self.town_hint();
                let section = self.section();
                if section != "ROUTE_4_POKECENTER" {
                    if self.map_type(section) >= 2
                        || self.dungeon(self.cursor.x, self.cursor.y) != "NONE"
                    {
                        sfx.play(101);
                    }
                    if matches!(self.top_right, 2 | 3) {
                        sfx.play(225);
                    }
                }
            }
            CursorInput::A if self.town_hint() == 3 => {
                sfx.play(240);
                self.names_visible = false;
                self.town.as_mut().unwrap().panel = TownPanel::Switch {
                    previous: self.region,
                    age: 0,
                };
            }
            CursorInput::A if self.town_hint() == 4 => {
                self.names_visible = false;
                self.town.as_mut().unwrap().panel = TownPanel::Guide(0);
            }
            CursorInput::Cancel => {
                if new & 1 != 0 {
                    sfx.play(240);
                }
                self.phase = Phase::Fold(Fold::closing());
            }
            _ if !moving && new & 4 != 0 && town.registered => {
                self.phase = Phase::Fold(Fold::closing())
            }
            _ => (),
        }
    }

    pub(super) fn draw_town_panel(&self, fb: &mut FrameBuffer, palette: &[u16]) -> bool {
        let Some(town) = self.town else { return false };
        match town.panel {
            TownPanel::Map => return false,
            TownPanel::Switch { age, .. } => {
                let all = self.flag("FLAG_SYS_SEVII_MAP_4567");
                let top = (if all { 3 } else { 6 } + 4 * self.region) * 8;
                let map = if all {
                    asset!("switch_map_kanto_sevii_all.map")
                } else {
                    asset!("switch_map_kanto_sevii_123.map")
                };
                for y in 16..160 {
                    for x in 0..240 {
                        let at = (y / 8 * 30 + x / 8) * 2;
                        let e = u16::from_le_bytes([map[at], map[at + 1]]);
                        let q = tile_pixel(asset!("switch_map_menu.tiles"), e, x % 8, y % 8);
                        let dark = !(72..168).contains(&x) || !(top..top + 32).contains(&y);
                        if q != 0 {
                            fb.set_pixel(
                                x as u32,
                                y as u32,
                                self.color(
                                    palette[(e >> 12) as usize * 16 + q as usize],
                                    false,
                                    dark,
                                ),
                            );
                        } else if dark {
                            let c = fb.get_pixel(x as u32, y as u32).unwrap();
                            let raw = u16::from(c.r >> 3)
                                | u16::from(c.g >> 3) << 5
                                | u16::from(c.b >> 3) << 10;
                            fb.set_pixel(x as u32, y as u32, self.color(raw, false, true));
                        }
                    }
                }
                let frame = (self.age as usize / 20 % 2) * 16;
                if age >= 26 {
                    self.sprite(
                        fb,
                        asset!("switch_map_cursor_left.tiles"),
                        asset!("switch_map_cursor.pal"),
                        32,
                        frame,
                        88,
                        top as i16 + 16,
                    );
                    self.sprite(
                        fb,
                        asset!("switch_map_cursor_right.tiles"),
                        asset!("switch_map_cursor.pal"),
                        32,
                        frame,
                        152,
                        top as i16 + 16,
                    );
                }
                self.top_text(fb, 144, Some(10), "PICK");
                self.top_text(fb, 192, Some(0), "OK");
            }
            TownPanel::Guide(age) | TownPanel::GuideClosing(age) => {
                let closing = matches!(town.panel, TownPanel::GuideClosing(_));
                let id = self.dungeon(self.cursor.x, self.cursor.y);
                let lookup = if id == "TANOBY_CHAMBERS" {
                    "MONEAN_CHAMBER"
                } else {
                    id
                };
                let screens = firered_data::map_preview::screens();
                let screen = screens
                    .iter()
                    .find(|s| s.map_section.strip_prefix("MAPSEC_") == Some(lookup))
                    .or_else(|| {
                        screens
                            .iter()
                            .find(|s| s.map_section == "MAPSEC_ROCK_TUNNEL")
                    })
                    .unwrap();
                let art = screen.graphics();
                let step = if closing {
                    age
                } else {
                    age.saturating_sub(10).min(8)
                };
                let left = 8 * self.cursor.x + 32;
                let top = 8 * self.cursor.y + 24;
                let extent =
                    |start: i16, end: i16| (start + (end - start) / 8 * i16::from(step)) as usize;
                let tint = if closing {
                    5
                } else {
                    age.saturating_sub(84).min(5)
                };
                if step > 0 {
                    for y in extent(top, 32)..extent(top + 8, 136) {
                        for x in extent(left, 16)..extent(left + 8, 224) {
                            if let Some(mut color) = art.pixel_rgb555(x, y) {
                                if tint != 0 {
                                    let gray = ((color & 31) * 76
                                        + ((color >> 5) & 31) * 151
                                        + ((color >> 10) & 31) * 29)
                                        >> 8;
                                    let t = u16::from(tint);
                                    let ch = |tone: u16| ((gray * tone) >> 8u16).min(31u16);
                                    color = ch(307 - 6 * t)
                                        | ch(256 - 5 * t) << 5
                                        | ch(240 - 5 * t) << 10;
                                }
                                fb.set_pixel(x as u32, y as u32, self.color(color, false, false));
                            }
                        }
                    }
                }
                if !closing && age >= 90 {
                    if let Some(section) = data().sections.get(id) {
                        self.text(fb, &section.name, 28, 48, 2, 7, 224, 136);
                        for (i, line) in section
                            .description
                            .as_deref()
                            .unwrap_or("")
                            .lines()
                            .enumerate()
                        {
                            self.text(fb, line, 26, 62 + 16 * i as i32, 2, 1, 224, 136);
                        }
                    }
                }
                self.top_text(fb, 192, Some(0), "CANCEL");
            }
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Fold {
    closing: bool,
    stage: FoldStage,
    edge_x: u8,
}
#[derive(Clone, Copy, Debug)]
enum FoldStage {
    Load(u8),
    FadeIn,
    Travel(u8),
    Light(u8),
    FadeOut,
}

impl Fold {
    pub(super) fn opening() -> Self {
        Self {
            closing: false,
            stage: FoldStage::Load(0),
            edge_x: 104,
        }
    }
    fn closing() -> Self {
        Self {
            closing: true,
            stage: FoldStage::Light(0),
            edge_x: 0,
        }
    }

    pub(super) fn tick(&mut self, map: &mut FlyMap, sfx: &mut crate::sfx::SfxBus) -> Phase {
        self.stage = match self.stage {
            FoldStage::Load(12) => {
                map.fade = PaletteFade::begin_native_unstepped(0, 16, 0, FadeColor::Black, false);
                FoldStage::FadeIn
            }
            FoldStage::Load(n) => FoldStage::Load(n + 1),
            FoldStage::FadeOut if map.fade.active() => FoldStage::FadeOut,
            FoldStage::FadeOut => {
                map.visible = false;
                return Phase::Task(7);
            }
            FoldStage::FadeIn if !map.fade.active() => {
                sfx.play(244);
                FoldStage::Travel(0)
            }
            FoldStage::FadeIn => FoldStage::FadeIn,
            FoldStage::Travel(_) if self.closing && self.edge_x == 104 => {
                map.fade = PaletteFade::begin_native_unstepped(0, 0, 16, FadeColor::Black, false);
                FoldStage::FadeOut
            }
            FoldStage::Travel(_) if !self.closing && self.edge_x == 0 => {
                map.visible = true;
                sfx.play(42);
                FoldStage::Light(15)
            }
            FoldStage::Travel(step) => {
                let speed = match step {
                    0..=6 => 8,
                    7..=10 => 5,
                    11..=14 => 3,
                    15..=17 => 2,
                    _ => 1,
                };
                if self.closing {
                    self.edge_x += speed;
                } else {
                    self.edge_x -= speed;
                }
                FoldStage::Travel(step + 1)
            }
            FoldStage::Light(15) if self.closing => {
                sfx.play(243);
                FoldStage::Travel(0)
            }
            FoldStage::Light(2) if !self.closing => {
                map.names_visible = true;
                map.top_right = map.town_hint();
                return Phase::Task(4);
            }
            FoldStage::Light(n) => FoldStage::Light(if self.closing { n + 1 } else { n - 1 }),
        };
        Phase::Fold(*self)
    }

    pub(super) fn draw_paper(self, map: &FlyMap, fb: &mut FrameBuffer) -> bool {
        if matches!(self.stage, FoldStage::Light(_)) {
            return false;
        }
        fb.clear(Rgba::BLACK);
        if matches!(self.stage, FoldStage::Load(_)) {
            return true;
        }
        let edge = i32::from(self.edge_x);
        for y in 16..160 {
            for x in edge..240 - edge {
                let at = 2 * ((y / 8) * 30 + (x / 8)) as usize;
                let bytes = asset!("map_edge.map");
                let e = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
                let q = tile_pixel(asset!("map_edge.tiles"), e, x as usize % 8, y as usize % 8);
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    map.color(
                        pal(
                            asset!("region_map.pal"),
                            usize::from(e >> 12) * 16 + usize::from(q),
                        ),
                        false,
                        false,
                    ),
                );
            }
        }
        self.edges(map, fb);
        true
    }

    pub(super) fn draw_light(self, map: &FlyMap, fb: &mut FrameBuffer) {
        let FoldStage::Light(amount) = self.stage else {
            return;
        };
        for y in 16..160 {
            for x in 16..224 {
                let offset = (y * 240 + x) * 4;
                for (channel, c) in fb.data[offset..offset + 3].iter_mut().enumerate() {
                    *c = crate::fade::blend_byte(
                        u32::from(*c),
                        channel as u32 * 8,
                        true,
                        u32::from(amount),
                    ) as u8;
                }
            }
        }
        self.edges(map, fb);
    }

    fn edges(self, map: &FlyMap, fb: &mut FrameBuffer) {
        let tiles: [&[u8]; 6] = [
            asset!("map_edge_top_left.tiles"),
            asset!("map_edge_mid_left.tiles"),
            asset!("map_edge_bottom_left.tiles"),
            asset!("map_edge_top_right.tiles"),
            asset!("map_edge_mid_right.tiles"),
            asset!("map_edge_bottom_right.tiles"),
        ];
        for (i, tiles) in tiles.into_iter().enumerate() {
            let left = if i < 3 {
                i32::from(self.edge_x) - 16
            } else {
                224 - i32::from(self.edge_x)
            };
            let top = 8 + (i % 3) as i32 * 64;
            for y in 0..64.min(160 - top) {
                for x in 0.max(-left)..32.min(240 - left) {
                    let texel = (y / 8 * 4 + x / 8) * 64 + y % 8 * 8 + x % 8;
                    let q = tiles[texel as usize];
                    if q != 0 {
                        fb.set_pixel(
                            (left + x) as u32,
                            (top + y) as u32,
                            map.color(pal(asset!("map_edge.pal"), usize::from(q)), true, false),
                        );
                    }
                }
            }
        }
    }
}
