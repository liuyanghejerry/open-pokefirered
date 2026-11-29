//! Native Town Map and Fly Map use region_map.c layouts and cursor coordinates.
//! Authored worlds retain their separate Studio map; this owns the native maps.
use crate::fade::{FadeColor, PaletteFade};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use std::{collections::BTreeMap, sync::OnceLock};

const W: i16 = 22;
const H: i16 = 15;
const CANCEL: (i16, i16) = (21, 13);
macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/fly_map_native/", $name))
    };
}

#[derive(serde::Deserialize)]
struct Section {
    name: String,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
    region: usize,
    visit: Option<String>,
    dungeon_visit: Option<String>,
    description: Option<String>,
}
#[derive(serde::Deserialize)]
struct Data {
    grids: Vec<Vec<Vec<String>>>,
    sections: BTreeMap<String, Section>,
}
fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_slice(asset!("data.json")).expect("original region map data")
    })
}
fn raw_section(region: usize, layer: usize, x: i16, y: i16) -> &'static str {
    if !(0..W).contains(&x) || !(0..H).contains(&y) {
        return "NONE";
    }
    &data().grids[region][layer][(y * W + x) as usize]
}
pub(crate) fn region_of(section: &str) -> Option<usize> {
    data().sections.get(section).map(|s| s.region)
}
pub(crate) fn flag_names() -> impl Iterator<Item = &'static str> {
    data()
        .sections
        .values()
        .flat_map(|s| [s.visit.as_deref(), s.dungeon_visit.as_deref()])
        .flatten()
        .chain([
            "FLAG_SYS_CAN_LINK_WITH_RS",
            "FLAG_SYS_SEVII_MAP_123",
            "FLAG_SYS_SEVII_MAP_4567",
            "FLAG_WORLD_MAP_NAVEL_ROCK_EXTERIOR",
            "FLAG_WORLD_MAP_BIRTH_ISLAND_EXTERIOR",
        ])
}

#[derive(Clone, Debug)]
pub(crate) struct Cursor {
    pub x: i16,
    pub y: i16,
    pub sprite_x: i16,
    pub sprite_y: i16,
    pub dx: i16,
    pub dy: i16,
    pub remaining: u16,
    pub moving: bool,
    pub snap: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CursorInput {
    None,
    MoveStart,
    MoveCont,
    MoveEnd,
    A,
    Cancel,
}
impl Cursor {
    fn new(x: i16, y: i16) -> Self {
        Self {
            x,
            y,
            sprite_x: x * 8 + 36,
            sprite_y: y * 8 + 36,
            dx: 0,
            dy: 0,
            remaining: 0,
            moving: false,
            snap: 0,
        }
    }
    /// RunTasks, before AnimateSprites. The logical cell commits on the fifth
    /// callback; the sprite travels two pixels on each of the first four.
    fn input(&mut self, held: u16, new: u16, repeated: u16, player: (i16, i16)) -> CursorInput {
        use CursorInput::*;
        if self.moving {
            if self.remaining != 0 {
                return MoveCont;
            }
            self.x += self.dx.signum();
            self.y += self.dy.signum();
            self.moving = false;
            return MoveEnd;
        }
        self.dx = 0;
        self.dy = 0;
        let mut result = None;
        if held & 0x40 != 0 && self.y > 0 {
            self.dy = -2;
            result = MoveStart;
        }
        if held & 0x80 != 0 && self.y < H - 1 {
            self.dy = 2;
            result = MoveStart;
        }
        if held & 0x10 != 0 && self.x < W - 1 {
            self.dx = 2;
            result = MoveStart;
        }
        if held & 0x20 != 0 && self.x > 0 {
            self.dx = -2;
            result = MoveStart;
        }
        if new & 1 != 0 {
            result = if (self.x, self.y) == CANCEL {
                Cancel
            } else {
                A
            };
        } else if new & 2 != 0 {
            result = Cancel;
        } else if repeated & 8 != 0 {
            self.snap = (self.snap + 1) % 2;
            (self.x, self.y) = if self.snap == 0 { player } else { CANCEL };
            self.sprite_x = self.x * 8 + 36;
            self.sprite_y = self.y * 8 + 36;
            return MoveEnd;
        }
        if result == MoveStart {
            self.remaining = 4;
            self.moving = true;
        }
        result
    }
    fn animate(&mut self) {
        if self.remaining != 0 {
            self.sprite_x += self.dx;
            self.sprite_y += self.dy;
            self.remaining -= 1;
        } else {
            self.sprite_x = self.x * 8 + 36;
            self.sprite_y = self.y * 8 + 36;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Exit {
    Party,
    Bag,
    Field,
    Fly(&'static str),
}
#[derive(Clone, Copy, Debug)]
enum TownPanel {
    Map,
    Switch { previous: usize, age: u8 },
    Guide(u8),
    GuideClosing(u8),
}

#[derive(Clone, Copy, Debug)]
struct TownMap {
    home: usize,
    registered: bool,
    panel: TownPanel,
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Loading(u8),
    Icons(u8),
    Fold(town_map::Fold),
    Task(u8),
    Done,
}
pub(crate) struct FlyMap {
    town: Option<TownMap>,
    pub region: usize,
    pub cursor: Cursor,
    pub player: (i16, i16),
    pub party_slot: usize,
    female: bool,
    flags: Vec<String>,
    phase: Phase,
    selected: bool,
    visible: bool,
    names_visible: bool,
    top_right: u8, // 0 space, 1 OK, 2 CANCEL
    age: u32,
    fade: PaletteFade,
    start_repeat: u8,
}
impl FlyMap {
    pub fn new(
        section: &str,
        map: &str,
        tile: (i32, i32),
        dimensions: (usize, usize),
        female: bool,
        party_slot: usize,
        flags: Vec<String>,
    ) -> Option<Self> {
        let sec = data().sections.get(section)?;
        // GetPlayerPositionOnRegionMap uses the outdoor tile and dimensions
        // resolved by the field or by the saved entrance warp.
        let x = (tile.0.max(0) / (dimensions.0 as i32 / i32::from(sec.width.max(1))).max(1))
            .min(i32::from(sec.width - 1)) as i16
            + sec.x;
        let y = (tile.1.max(0) / (dimensions.1 as i32 / i32::from(sec.height.max(1))).max(1))
            .min(i32::from(sec.height - 1)) as i16
            + sec.y;
        let header = firered_data::dex_area::map_section(map)
            .and_then(|s| s.strip_prefix("MAPSEC_"))
            .unwrap_or(section);
        let player = Self::position_override(header, map).unwrap_or((x, y));
        Some(Self {
            town: None,
            region: sec.region,
            cursor: Cursor::new(player.0, player.1),
            player,
            party_slot,
            female,
            flags,
            phase: Phase::Loading(0),
            selected: false,
            visible: false,
            names_visible: false,
            top_right: 1,
            age: 0,
            start_repeat: 0,
            fade: PaletteFade::begin(0, 16, 0, FadeColor::Black, false),
        })
    }
    fn position_override(section: &str, map: &str) -> Option<(i16, i16)> {
        let map_number = firered_data::rom_maps::map_numeric_of(map).map(|id| id as u8);
        Some(match section {
            "KANTO_SAFARI_ZONE" => (12, 12),
            "SILPH_CO" => (14, 6),
            "POKEMON_MANSION" => (4, 14),
            "POKEMON_TOWER" => (18, 6),
            "POWER_PLANT" => (18, 4),
            "S_S_ANNE" => (14, 9),
            "POKEMON_LEAGUE" => (2, 3),
            "ROCKET_HIDEOUT" => (11, 6),
            "UNDERGROUND_PATH" => {
                if map == "UndergroundPath_NorthEntrance" {
                    (14, 5)
                } else {
                    (14, 7)
                }
            }
            "UNDERGROUND_PATH_2" => {
                if map == "UndergroundPath_EastEntrance" {
                    (15, 6)
                } else {
                    (12, 6)
                }
            }
            "DILFORD_CHAMBER" | "LIPTOO_CHAMBER" | "MONEAN_CHAMBER" | "RIXY_CHAMBER"
            | "SCUFIB_CHAMBER" | "TANOBY_CHAMBERS" | "VIAPOIS_CHAMBER" | "WEEPTH_CHAMBER" => {
                (9, 12)
            }
            "BIRTH_ISLAND" => (18, 13),
            "NAVEL_ROCK" => (10, 8),
            "TRAINER_TOWER_2" => (5, 6),
            "MT_EMBER" => (2, 3),
            "BERRY_FOREST" => (14, 12),
            "PATTERN_BUSH" => (17, 3),
            "ROCKET_WAREHOUSE" => (17, 11),
            "DOTTED_HOLE" => (16, 8),
            "VIRIDIAN_FOREST" => (4, 6),
            // RegionMap reads the number within the group for the route gates.
            "ROUTE_2" if map_number == Some(0) => (4, 7),
            "ROUTE_2" if map_number == Some(3) => (4, 5),
            "ROUTE_5" if map_number == Some(1) => (14, 5),
            "ROUTE_6" if map_number == Some(0) => (14, 7),
            "ROUTE_7" if map_number == Some(0) => (13, 6),
            "ROUTE_8" if map_number == Some(0) => (15, 6),
            "ROUTE_21" if map == "Route21_North" => (4, 12),
            "ROUTE_21" if map == "Route21_South" => (4, 13),
            _ => return None,
        })
    }
    pub fn browse(&mut self, home: usize, registered: bool) {
        self.region = home;
        self.town = Some(TownMap {
            home,
            registered,
            panel: TownPanel::Map,
        });
        self.top_right = 0;
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
    fn visited(&self, id: &str, dungeon: bool) -> bool {
        data()
            .sections
            .get(id)
            .and_then(|s| {
                if dungeon {
                    s.dungeon_visit.as_deref()
                } else {
                    s.visit.as_deref()
                }
            })
            .is_some_and(|f| self.flag(f))
    }
    fn map_type(&self, id: &str) -> u8 {
        if id == "NONE" {
            0
        } else if data().sections.get(id).is_some_and(|s| s.visit.is_some()) {
            if self.visited(id, false) {
                2
            } else {
                3
            }
        } else {
            1
        }
    }
    pub fn section(&self) -> &'static str {
        let id = raw_section(self.region, 0, self.cursor.x, self.cursor.y);
        // Preserve the original GetMapsecUnderCursor gate, including its shared
        // NAVEL_ROCK flag for the two event-island names.
        if matches!(id, "NAVEL_ROCK" | "BIRTH_ISLAND")
            && !self.flag("FLAG_WORLD_MAP_NAVEL_ROCK_EXTERIOR")
        {
            "NONE"
        } else {
            id
        }
    }
    fn dungeon(&self, x: i16, y: i16) -> &'static str {
        let id = raw_section(self.region, 1, x, y);
        if id == "CERULEAN_CAVE" && !self.flag("FLAG_SYS_CAN_LINK_WITH_RS") {
            "NONE"
        } else {
            id
        }
    }
    pub fn ready(&self) -> bool {
        matches!(self.phase, Phase::Task(4))
    }
    pub(crate) fn is_female(&self) -> bool {
        self.female
    }
    pub fn tick(&mut self, input: &InputState, sfx: &mut crate::sfx::SfxBus) -> Option<Exit> {
        let mut held = 0;
        let mut new = 0;
        for (button, bit) in [
            (GbButton::A, 1),
            (GbButton::B, 2),
            (GbButton::Select, 4),
            (GbButton::Start, 8),
            (GbButton::Right, 16),
            (GbButton::Left, 32),
            (GbButton::Up, 64),
            (GbButton::Down, 128),
        ] {
            if input.is_held(button) {
                held |= bit;
            }
            if input.is_just_pressed(button) {
                new |= bit;
            }
        }
        let mut repeated = new;
        if held & 8 == 0 {
            self.start_repeat = 0;
        } else if new & 8 != 0 {
            self.start_repeat = 40;
        } else if self.start_repeat > 1 {
            self.start_repeat -= 1;
        } else {
            self.start_repeat = 5;
            repeated |= 8;
        }
        let mut result = None;
        match self.phase {
            Phase::Loading(n) => {
                if n == 18 {
                    self.phase = Phase::Task(0);
                } else {
                    self.phase = Phase::Loading(n + 1);
                }
                return None;
            }
            Phase::Icons(n) => {
                if n == 3 {
                    self.fade =
                        PaletteFade::begin_native_unstepped(0, 16, 0, FadeColor::Black, false);
                }
                self.phase = if n == 5 && self.town.is_some() {
                    Phase::Fold(town_map::Fold::opening())
                } else if n == 5 {
                    Phase::Task(1)
                } else {
                    Phase::Icons(n + 1)
                };
            }
            Phase::Fold(mut fold) => {
                self.phase = fold.tick(self, sfx);
            }
            Phase::Task(0) => {
                self.phase = Phase::Icons(0);
                self.fade = PaletteFade::begin_native_unstepped(0, 16, 0, FadeColor::Black, false);
            }
            Phase::Task(1) => {
                self.visible = true;
                self.phase = Phase::Task(2);
            }
            Phase::Task(2) => {
                self.top_right = if self.town.is_some() {
                    self.town_hint()
                } else {
                    1
                };
                self.phase = Phase::Task(3);
            }
            Phase::Task(3) => {
                if !self.fade.active() {
                    self.names_visible = true;
                    self.phase = Phase::Task(4);
                }
            }
            Phase::Task(4) if self.town.is_some() => self.town_input(held, new, repeated, sfx),
            Phase::Task(4) => {
                let event = self.cursor.input(held, new, repeated, self.player);
                match event {
                    CursorInput::Cancel => {
                        if new & 1 != 0 {
                            sfx.play(240);
                        }
                        self.phase = Phase::Task(6);
                    }
                    CursorInput::MoveEnd => {
                        let id = raw_section(self.region, 0, self.cursor.x, self.cursor.y);
                        let ty = self.map_type(id);
                        if ty == 2 {
                            sfx.play(102);
                        } else if id != "ROUTE_4_POKECENTER" {
                            if ty == 3 || self.dungeon(self.cursor.x, self.cursor.y) != "NONE" {
                                sfx.play(101);
                            }
                            if (self.cursor.x, self.cursor.y) == CANCEL {
                                sfx.play(225);
                            }
                        }
                        self.cursor.snap = 0; // Task_FlyMap resets after ALL MOVE_ENDs.
                        self.top_right = if (self.cursor.x, self.cursor.y) == CANCEL {
                            sfx.play(225);
                            2
                        } else if ty == 2 {
                            1
                        } else {
                            0
                        };
                    }
                    CursorInput::A => {
                        if self.map_type(raw_section(self.region, 0, self.cursor.x, self.cursor.y))
                            == 2
                        {
                            sfx.play(1);
                            self.selected = true;
                            self.phase = Phase::Task(5);
                        }
                    }
                    _ => (),
                }
            }
            Phase::Task(5) => self.phase = Phase::Task(6),
            Phase::Task(6) => {
                self.fade = PaletteFade::begin_native_unstepped(0, 0, 16, FadeColor::Black, false);
                self.phase = Phase::Task(7);
            }
            Phase::Task(_) => {
                if !self.fade.active() {
                    result = Some(if let Some(town) = self.town {
                        if town.registered {
                            Exit::Field
                        } else {
                            Exit::Bag
                        }
                    } else if self.selected {
                        Exit::Fly(self.section())
                    } else {
                        Exit::Party
                    });
                    self.phase = Phase::Done;
                }
            }
            Phase::Done => (),
        }
        self.cursor.animate();
        self.age = self.age.wrapping_add(1);
        self.fade.tick();
        result
    }
    fn color(&self, raw: u16, obj: bool, dark: bool) -> Rgba {
        let fade = if obj {
            self.fade.obj_coeff()
        } else {
            self.fade.bg_coeff()
        } as i32;
        let channel = |index: u32| {
            let mut c = i32::from((raw >> (index * 5)) & 31u16);
            // WIN0/WIN1 apply BLDY=6 to BG0/OBJ before LCD presentation.
            // Software palette fade changes the palette before that blend.
            c += (-c * fade) >> 4;
            if dark && self.town.is_some() {
                let expanded = ((c << 3) | (c >> 2)) as u32;
                return crate::fade::blend_byte(expanded, index * 8, false, 6) as u8;
            }
            if dark {
                c -= c * 6 / 16;
            }
            ((c << 3) | (c >> 2)) as u8
        };
        Rgba::rgb(channel(0), channel(1), channel(2))
    }
    fn name_window(&self, x: i32, y: i32) -> bool {
        self.names_visible
            && (24..144).contains(&x)
            && (((16..32).contains(&y) && self.section() != "NONE")
                || (self.dungeon(self.cursor.x, self.cursor.y) != "NONE" && (32..48).contains(&y)))
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        if let Phase::Fold(fold) = self.phase {
            if fold.draw_paper(self, fb) {
                return;
            }
        }
        if !self.visible {
            fb.clear(Rgba::BLACK);
            return;
        }
        let mut palette: Vec<u16> = asset!("region_map.pal")
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        for c in &mut palette[32..47] {
            let tint = |shift| ((((((*c >> shift) & 31u16) as u32) << 8) / 100) * 95) >> 8;
            *c = (tint(0) | tint(5) << 5 | tint(10) << 10) as u16;
        }
        for bank in 0..5 {
            palette[bank * 16] = pal(asset!("top_bar.pal"), 15);
        }
        let map: &[u8] = match self.region {
            0 => asset!("kanto.map"),
            1 => asset!("sevii_123.map"),
            2 => asset!("sevii_45.map"),
            _ => asset!("sevii_67.map"),
        };
        for y in 0..160 {
            for x in 0..240 {
                let window = self.name_window(x, y);
                let tile_x = x as usize / 8;
                let tile_y = y as usize / 8;
                let mut entry = u16::from_le_bytes([
                    map[(tile_y * 30 + tile_x) * 2],
                    map[(tile_y * 30 + tile_x) * 2 + 1],
                ]);
                if (self.region == 2
                    && !self.flag("FLAG_WORLD_MAP_NAVEL_ROCK_EXTERIOR")
                    && (13..16).contains(&tile_x)
                    && (11..13).contains(&tile_y))
                    || (self.region == 3
                        && !self.flag("FLAG_WORLD_MAP_BIRTH_ISLAND_EXTERIOR")
                        && (21..24).contains(&tile_x)
                        && (16..19).contains(&tile_y))
                {
                    entry = 3;
                }
                if self.town.is_some()
                    && self.flag("FLAG_SYS_SEVII_MAP_123")
                    && (24..27).contains(&tile_x)
                    && (14..17).contains(&tile_y)
                {
                    entry = 0x30f0 + (tile_y as u16 - 14) * 16 + tile_x as u16 - 24;
                }
                let index = tile_pixel(
                    asset!("region_map.tiles"),
                    entry,
                    x as usize % 8,
                    y as usize % 8,
                );
                let color = if index != 0 {
                    self.color(
                        palette[(entry >> 12) as usize * 16 + index as usize],
                        false,
                        window,
                    )
                } else if window {
                    self.color(palette[0], false, false)
                } else {
                    let at = (tile_y * 30 + tile_x) * 2;
                    let (bg, tiles): (&[u8], &[u8]) = if self.town.is_some() {
                        (asset!("map_edge.map"), asset!("map_edge.tiles"))
                    } else {
                        (asset!("background.map"), asset!("background.tiles"))
                    };
                    let mut e = u16::from_le_bytes([bg[at], bg[at + 1]]);
                    if self.town.is_some() && tile_y == 1 {
                        e = 0x2000
                            + match tile_x {
                                0 => 2,
                                1 => 3,
                                28 => 0x3e,
                                29 => 0x3f,
                                _ => 0x3d,
                            };
                    }
                    let q = tile_pixel(tiles, e, x as usize % 8, y as usize % 8);
                    self.color(
                        palette[if q == 0 {
                            0
                        } else {
                            (e >> 12) as usize * 16 + q as usize
                        }],
                        false,
                        false,
                    )
                };
                fb.set_pixel(x as u32, y as u32, color);
            }
        }
        // Original OBJ subpriorities: dungeon 3, player 2, fly 1, cursor 0.
        for y in 0..H {
            for x in 0..W {
                let d = self.dungeon(x, y);
                if d == "NONE" {
                    continue;
                }
                let sec = raw_section(self.region, 0, x, y);
                let off = if matches!(self.map_type(sec), 2 | 3) && sec != "ROUTE_10_POKECENTER" {
                    2
                } else {
                    0
                };
                self.sprite(
                    fb,
                    asset!("dungeon_icon.tiles"),
                    asset!("misc_icon.pal"),
                    8,
                    usize::from(self.visited(d, true)),
                    x * 8 + 36 + off,
                    y * 8 + 36 + off,
                );
            }
        }
        if self.town.is_none_or(|t| t.home == self.region) {
            self.sprite(
                fb,
                if self.female {
                    asset!("player_icon_leaf.tiles")
                } else {
                    asset!("player_icon_red.tiles")
                },
                if self.female {
                    asset!("player_icon_leaf.pal")
                } else {
                    asset!("player_icon_red.pal")
                },
                16,
                0,
                self.player.0 * 8 + 36,
                self.player.1 * 8 + 36,
            );
        }
        for y in 0..H {
            for x in 0..W {
                if self.town.is_none() && self.visited(raw_section(self.region, 0, x, y), false) {
                    self.sprite(
                        fb,
                        asset!("fly_icon.tiles"),
                        asset!("misc_icon.pal"),
                        16,
                        usize::from(self.age.saturating_sub(4) % 90 >= 30) * 4,
                        x * 8 + 36,
                        y * 8 + 36,
                    );
                }
            }
        }
        self.sprite(
            fb,
            asset!("cursor.tiles"),
            asset!("cursor.pal"),
            16,
            ((self.age.saturating_sub(1) / 20) % 2) as usize * 4,
            self.cursor.sprite_x,
            self.cursor.sprite_y,
        );
        if self.names_visible {
            if let Some(s) = data().sections.get(self.section()) {
                self.text(fb, &s.name, 26, 18, 2, 1, 144, 32);
            }
            let id = self.dungeon(self.cursor.x, self.cursor.y);
            if let Some(s) = data().sections.get(id) {
                self.text(
                    fb,
                    &s.name,
                    36,
                    34,
                    2,
                    if self.visited(id, true) { 7 } else { 10 },
                    144,
                    48,
                );
            }
        }
        if let Phase::Fold(fold) = self.phase {
            fold.draw_light(self, fb);
            return;
        }
        if self.draw_town_panel(fb, &palette) {
            return;
        }
        self.top_text(fb, 144, Some(12), "MOVE");
        self.top_text(
            fb,
            192,
            if self.top_right == 0 { None } else { Some(0) },
            match self.top_right {
                1 => "OK",
                2 => "CANCEL",
                3 => "SWITCH",
                4 => "GUIDE",
                _ => " ",
            },
        );
    }
    fn sprite(
        &self,
        fb: &mut FrameBuffer,
        tiles: &[u8],
        palette: &[u8],
        size: usize,
        tile: usize,
        cx: i16,
        cy: i16,
    ) {
        for y in 0..size {
            for x in 0..size {
                let q =
                    tiles[tile * 64 + ((y / 8) * (size / 8) + x / 8) * 64 + (y % 8) * 8 + x % 8];
                if q == 0 {
                    continue;
                }
                let xx = i32::from(cx) - size as i32 / 2 + x as i32;
                let yy = i32::from(cy) - size as i32 / 2 + y as i32;
                if !(0..240).contains(&xx) || !(0..160).contains(&yy) {
                    continue;
                }
                fb.set_pixel(
                    xx as u32,
                    yy as u32,
                    self.color(pal(palette, q as usize), true, self.name_window(xx, yy)),
                );
            }
        }
    }
    fn text(
        &self,
        fb: &mut FrameBuffer,
        text: &str,
        x: i32,
        y: i32,
        font: u8,
        fg: u8,
        right: i32,
        bottom: i32,
    ) {
        self.print(fb, &encode(text), x, y, font, [0, fg, 2], right, bottom);
    }
    fn print(
        &self,
        fb: &mut FrameBuffer,
        raw: &[u8],
        x: i32,
        y: i32,
        font: u8,
        colors: [u8; 3],
        right: i32,
        bottom: i32,
    ) {
        crate::native_menu_text::walk_text(raw, font, colors, |xx, yy, q| {
            let (xx, yy) = (x + xx, y + yy);
            if xx < right && yy < bottom && xx >= x && yy >= y {
                fb.set_pixel(
                    xx as u32,
                    yy as u32,
                    self.color(pal(asset!("top_bar.pal"), q as usize), false, false),
                );
            }
        })
        .expect("original region map text");
    }
    fn top_text(&self, fb: &mut FrameBuffer, x: i32, icon: Option<u8>, text: &str) {
        if self.town.is_none() {
            for yy in 0..16 {
                for xx in x..x + 40 {
                    fb.set_pixel(
                        xx as u32,
                        yy,
                        self.color(pal(asset!("top_bar.pal"), 15), false, false),
                    );
                }
            }
        }
        let mut raw = Vec::new();
        if let Some(icon) = icon {
            raw.extend([0xf8, icon]);
        }
        raw.extend(encode(text));
        self.print(fb, &raw, x, 0, 0, [15, 1, 2], x + 40, 16);
    }
}
fn encode(text: &str) -> Vec<u8> {
    let mut raw = Vec::new();
    for c in firered_data::font::LatinFont::expand_codes(text) {
        if c > 255 {
            raw.extend([0xf9, c as u8]);
        } else {
            raw.push(c as u8);
        }
    }
    raw.push(255);
    raw
}
fn pal(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}
fn tile_pixel(tiles: &[u8], entry: u16, x: usize, y: usize) -> u8 {
    let xx = if entry & 0x400 != 0 { 7 - x } else { x };
    let yy = if entry & 0x800 != 0 { 7 - y } else { y };
    tiles[(entry as usize & 0x3ff) * 64 + yy * 8 + xx]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(b: GbButton) -> InputState {
        let mut i = InputState::new();
        i.press(b);
        i
    }
    fn ready(map: &mut FlyMap, sfx: &mut crate::sfx::SfxBus) {
        for _ in 0..90 {
            if map.ready() {
                return;
            }
            assert_eq!(map.tick(&InputState::new(), sfx), None);
        }
        panic!("map did not finish opening");
    }
    #[test]
    fn cursor_matches_30497_executed_original_c_callbacks() {
        let mut cursor = Cursor::new(7, 6);
        for (index, bytes) in asset!("original/cursor-cases.bin")
            .chunks_exact(32)
            .enumerate()
        {
            let r: Vec<i16> = bytes
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]))
                .collect();
            if r[0] != 0 {
                cursor = Cursor::new(r[1], r[2]);
            }
            let event = cursor.input(r[3] as u16, r[4] as u16, r[5] as u16, (7, 6));
            cursor.animate();
            let event = match event {
                CursorInput::None => 0,
                CursorInput::MoveStart => 1,
                CursorInput::MoveCont => 2,
                CursorInput::MoveEnd => 3,
                CursorInput::A => 4,
                CursorInput::Cancel => 6,
            };
            assert_eq!(
                [
                    event,
                    cursor.x,
                    cursor.y,
                    cursor.sprite_x,
                    cursor.sprite_y,
                    cursor.dx,
                    cursor.dy,
                    cursor.remaining as i16,
                    i16::from(cursor.moving),
                    i16::from(cursor.snap)
                ],
                r[6..],
                "original row {index}"
            );
        }
    }
    #[test]
    fn original_regions_positions_and_native_visit_gates() {
        for (section, map, tile, size, region, position) in [
            ("ROUTE_16", "Route16", (10, 6), (40, 20), 0, (8, 6)),
            ("ROUTE_21", "Route21_North", (8, 40), (20, 50), 0, (4, 12)),
            ("ROUTE_21", "Route21_South", (8, 1), (20, 50), 0, (4, 13)),
            ("ONE_ISLAND", "OneIsland", (14, 6), (30, 30), 1, (1, 8)),
            (
                "MT_EMBER",
                "MtEmber_Exterior",
                (12, 25),
                (30, 60),
                1,
                (2, 3),
            ),
            ("FOUR_ISLAND", "FourIsland", (18, 21), (30, 40), 2, (3, 4)),
            ("SIX_ISLAND", "SixIsland", (11, 12), (30, 30), 3, (17, 5)),
            (
                "NAVEL_ROCK",
                "NavelRock_Exterior",
                (8, 8),
                (20, 20),
                2,
                (10, 8),
            ),
        ] {
            let m = FlyMap::new(section, map, tile, size, false, 4, Vec::new()).unwrap();
            assert_eq!((m.region, m.player), (region, position), "{map}");
        }
        let m = FlyMap::new(
            "PALLET_TOWN",
            "PalletTown",
            (6, 8),
            (24, 24),
            false,
            4,
            vec![
                "FLAG_WORLD_MAP_PALLET_TOWN".into(),
                "FLAG_WORLD_MAP_ONE_ISLAND".into(),
            ],
        )
        .unwrap();
        assert_eq!(m.map_type("PALLET_TOWN"), 2);
        assert_eq!(m.map_type("VIRIDIAN_CITY"), 3);
        assert_eq!(m.map_type("ROUTE_1"), 1);
        assert_eq!(m.map_type("NONE"), 0);
        assert_eq!(region_of("ONE_ISLAND"), Some(1));
        assert_eq!(m.region, 0);
    }
    #[test]
    fn start_snaps_to_cancel_and_b_waits_for_exit_fade() {
        let mut m = FlyMap::new(
            "PALLET_TOWN",
            "PalletTown",
            (6, 8),
            (24, 24),
            false,
            4,
            Vec::new(),
        )
        .unwrap();
        let mut sfx = crate::sfx::SfxBus::new();
        // Opening absorbs A/B; neither can select nor cancel through the fade.
        for _ in 0..5 {
            assert_eq!(m.tick(&press(GbButton::B), &mut sfx), None);
        }
        ready(&mut m, &mut sfx);
        assert_eq!(m.tick(&press(GbButton::A), &mut sfx), None);
        assert!(m.ready());
        assert_eq!(m.tick(&press(GbButton::Start), &mut sfx), None);
        assert_eq!((m.cursor.x, m.cursor.y), CANCEL);
        assert!(m.ready());
        assert_eq!(m.tick(&press(GbButton::A), &mut sfx), None);
        assert_eq!(m.tick(&InputState::new(), &mut sfx), None);
        let mut exit = None;
        for _ in 0..40 {
            let value = m.tick(&InputState::new(), &mut sfx);
            if value.is_some() {
                exit = value;
                break;
            }
        }
        assert_eq!(exit, Some(Exit::Party));
        assert_eq!(m.fade.bg_coeff(), 16);
        assert_eq!(m.fade.obj_coeff(), 16);
    }
    #[test]
    fn confirm_on_a_visited_cell_waits_for_fade_and_keeps_party_slot() {
        let mut m = FlyMap::new(
            "PALLET_TOWN",
            "PalletTown",
            (6, 8),
            (24, 24),
            true,
            4,
            vec!["FLAG_WORLD_MAP_PALLET_TOWN".into()],
        )
        .unwrap();
        let mut sfx = crate::sfx::SfxBus::new();
        ready(&mut m, &mut sfx);
        assert_eq!(m.tick(&press(GbButton::A), &mut sfx), None);
        assert_eq!(m.party_slot, 4);
        let mut exit = None;
        for _ in 0..40 {
            let value = m.tick(&InputState::new(), &mut sfx);
            if value.is_some() {
                exit = value;
                break;
            }
        }
        assert_eq!(exit, Some(Exit::Fly("PALLET_TOWN")));
    }
    #[test]
    fn all_four_native_maps_and_both_player_icons_render() {
        use dotzuki_engine::render_config::RenderConfig;
        for female in [false, true] {
            for section in ["PALLET_TOWN", "ONE_ISLAND", "FOUR_ISLAND", "SIX_ISLAND"] {
                let mut m = FlyMap::new(
                    section,
                    "",
                    (0, 0),
                    (1, 1),
                    female,
                    4,
                    flag_names().map(str::to_owned).collect(),
                )
                .unwrap();
                let mut sfx = crate::sfx::SfxBus::new();
                ready(&mut m, &mut sfx);
                let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                m.draw(&mut fb);
                if let Ok(out) = std::env::var("FLY_MAP_OUTPUT") {
                    let p = std::path::Path::new(&out);
                    std::fs::create_dir_all(p).unwrap();
                    fb.save_png(&p.join(format!(
                        "{section}-{}.png",
                        if female { "leaf" } else { "red" }
                    )))
                    .unwrap();
                }
            }
        }
    }
    #[test]
    fn settled_frames_match_original_c_map_icon_and_window_calls() {
        use dotzuki_engine::render_config::RenderConfig;
        let oracle = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fly_map_native/original/render");
        let cases: serde_json::Value =
            serde_json::from_slice(&std::fs::read(oracle.join("cases.json")).unwrap()).unwrap();
        let mut expected = Vec::new();
        for run in std::fs::read(oracle.join("frames.rgba.rle"))
            .unwrap()
            .chunks_exact(8)
        {
            let count = u32::from_le_bytes(run[..4].try_into().unwrap());
            for _ in 0..count {
                expected.extend_from_slice(&run[4..]);
            }
        }
        let cases = cases.as_array().unwrap();
        assert_eq!(expected.len(), cases.len() * 240 * 160 * 4);
        let mut failures = Vec::new();
        for (i, c) in cases.iter().enumerate() {
            let mut m = FlyMap::new(
                "PALLET_TOWN",
                "",
                (0, 0),
                (1, 1),
                c["female"] == 1,
                4,
                if c["flags"] == 1 {
                    flag_names().map(str::to_owned).collect()
                } else {
                    Vec::new()
                },
            )
            .unwrap();
            m.region = c["region"].as_u64().unwrap() as usize;
            m.cursor = Cursor::new(
                c["x"].as_i64().unwrap() as i16,
                c["y"].as_i64().unwrap() as i16,
            );
            m.player = (m.cursor.x, m.cursor.y);
            m.visible = true;
            m.names_visible = true;
            m.age = c["age"].as_u64().unwrap() as u32;
            for _ in 0..32 {
                m.fade.tick();
            }
            let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            m.draw(&mut fb);
            let mut differences = 0;
            for y in 0..160 {
                for x in 0..240 {
                    let at = (i * 240 * 160 + y * 240 + x) * 4;
                    let p = fb.get_pixel(x as u32, y as u32).unwrap();
                    if [p.r, p.g, p.b, p.a] != expected[at..at + 4] {
                        differences += 1;
                    }
                }
            }
            if differences != 0 {
                failures.push((i, differences));
                if let Ok(out) = std::env::var("FLY_MAP_OUTPUT") {
                    fb.save_png(&std::path::Path::new(&out).join(format!("actual-{i:02}.png")))
                        .unwrap();
                }
            }
        }
        assert!(
            failures.is_empty(),
            "original render differences: {failures:?}"
        );
    }
}

#[path = "town_map.rs"]
mod town_map;
