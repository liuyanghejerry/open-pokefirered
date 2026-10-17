//! Original Task_HandleWallpapers, AddWallpaperSetsMenu/AddWallpapersMenu and
//! DoWallpaperGfxChange. The storage owner commits the selected wallpaper;
//! the shared storage graphics owner performs load/title-color events.
use crate::fade::{FadeColor, PaletteFade};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "../../../../assets/recreation-input-platform/app-tests/storage_wallpaper_menu.rs"]
mod input_platform_wallpaper_menu_tests;

const THEMES: [&str; 4] = ["SCENERY 1", "SCENERY 2", "SCENERY 3", "ETCETERA"];
const WALLPAPERS: [[&str; 4]; 4] = [
    ["FOREST", "CITY", "DESERT", "SAVANNA"],
    ["CRAG", "VOLCANO", "SNOW", "CAVE"],
    ["BEACH", "SEAFLOOR", "RIVER", "SKY"],
    ["STARS", "POKéCENTER", "TILES", "SIMPLE"],
];
const NOTHING: i16 = -2;
const CANCEL: i16 = -1;
const SCENERY_FIRST: i16 = 18;
const WALLPAPER_FIRST: i16 = 22;

/// Applies only to the original wallpaper BG banks and box-title OBJ bank.
/// Retain this mask through the finishing tail: clearing selectedPalettes
/// stops further writes, but does not undo the colors already in faded RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaletteView {
    pub mask: u32,
    pub target_rgb555: u16,
    pub bg_coeff: u8,
    pub obj_coeff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WallpaperTick {
    pub select_sounds: u8,
    /// Source state4 SetWallpaperForCurrentBox: commit only this box's
    /// wallpaper field now, before the graphics change starts next callback.
    pub commit: Option<u8>,
    /// Source LoadWallpaperGfx(currentBox, 0): preserve the current bank,
    /// write unfaded palettes and replace that bank's tiles/tilemap.
    pub load_gfx: bool,
    pub cycle_title_color: bool,
    pub resume_arrows: bool,
    pub done: bool,
    /// Includes the original category-A duplicate RemoveMenu call.
    pub menu_remove_calls: u8,
}

pub(crate) struct WallpaperMenu {
    state: u8,
    set_id: i16,
    wallpaper_id: i16,
    rows: [&'static str; 4],
    first_text_id: i16,
    cursor: usize,
    menu_open: bool,
    message: &'static str,
    done: bool,
    palette_mask: u32,
    obj_first: bool,
    change_state: Option<u8>,
    fade: Option<PaletteFade>,
    transfer_pending: bool,
}

impl WallpaperMenu {
    /// Construction is SetPokeStorageTask's callback replacement, not task0.
    /// obj_first is the existing global palette toggle. Fresh storage Reset
    /// seeds BG first; a completed Reshow/Wallpaper fade also ends BG first.
    pub fn new(wallpaper_pal_bits: u32, obj_first: bool) -> Self {
        Self {
            state: 0,
            set_id: 0,
            wallpaper_id: 0,
            rows: THEMES,
            first_text_id: SCENERY_FIRST,
            cursor: 0,
            menu_open: false,
            message: "",
            done: false,
            palette_mask: wallpaper_pal_bits,
            obj_first,
            change_state: None,
            fade: None,
            transfer_pending: false,
        }
    }

    pub fn tick(&mut self, input: &InputState, dma_busy: bool) -> WallpaperTick {
        self.tick_raw(
            input.pressed_mask(),
            dma_busy,
        )
    }

    fn tick_raw(&mut self, keys: u16, dma_busy: bool) -> WallpaperTick {
        if self.done {
            return WallpaperTick::default();
        }
        let mut tick = WallpaperTick::default();
        match self.state {
            0 => {
                self.add_menu(THEMES, SCENERY_FIRST);
                self.message = "Please pick a theme.";
                self.state = 1;
            }
            1 => {
                // Original IsMenuLoading always FALSE. Unlike BoxOptions,
                // this case has a break and does not process input yet.
                self.state = 2;
            }
            2 => {
                self.set_id = self.handle_menu(keys, &mut tick);
                if self.set_id == CANCEL {
                    self.message = "";
                    self.finish(&mut tick);
                } else if (SCENERY_FIRST..SCENERY_FIRST + 4).contains(&self.set_id) {
                    tick.select_sounds += 1;
                    self.remove_menu(&mut tick);
                    self.set_id -= SCENERY_FIRST;
                    self.state = 3;
                }
            }
            3 => {
                if !dma_busy {
                    self.add_menu(
                        WALLPAPERS[self.set_id as usize],
                        WALLPAPER_FIRST + self.set_id * 4,
                    );
                    self.message = "Pick the wallpaper.";
                    self.state = 4;
                }
            }
            4 => {
                self.wallpaper_id = self.handle_menu(keys, &mut tick);
                match self.wallpaper_id {
                    NOTHING => {}
                    CANCEL => {
                        self.message = "";
                        self.state = 0;
                    }
                    _ => {
                        tick.select_sounds += 1;
                        self.message = "";
                        self.wallpaper_id -= WALLPAPER_FIRST;
                        tick.commit = Some(self.wallpaper_id as u8);
                        self.change_state = Some(0);
                        self.state = 5;
                    }
                }
            }
            5 => {
                if !self.change(dma_busy, &mut tick) {
                    self.finish(&mut tick);
                }
            }
            _ => unreachable!("original wallpaper task state"),
        }
        tick
    }

    fn add_menu(&mut self, rows: [&'static str; 4], first_text_id: i16) {
        self.rows = rows;
        self.first_text_id = first_text_id;
        self.cursor = 0;
        self.menu_open = true;
    }

    fn remove_menu(&mut self, tick: &mut WallpaperTick) {
        tick.menu_remove_calls += 1;
        self.menu_open = false;
    }

    fn handle_menu(&mut self, keys: u16, tick: &mut WallpaperTick) -> i16 {
        // Original HandleMenuInput uses JOY_NEW only. A breaks immediately;
        // B can still move the cursor and play another sound before removal.
        let mut answer = NOTHING;
        if keys & u16::from(GbButton::A.bit_mask()) != 0 {
            answer = self.first_text_id + self.cursor as i16;
        } else {
            if keys & u16::from(GbButton::B.bit_mask()) != 0 {
                answer = CANCEL;
                tick.select_sounds += 1;
            }
            if keys & u16::from(GbButton::Up.bit_mask()) != 0 {
                self.cursor = (self.cursor + 3) % 4;
                tick.select_sounds += 1;
            } else if keys & u16::from(GbButton::Down.bit_mask()) != 0 {
                self.cursor = (self.cursor + 1) % 4;
                tick.select_sounds += 1;
            }
        }
        if answer != NOTHING {
            self.remove_menu(tick);
        }
        answer
    }

    fn finish(&mut self, tick: &mut WallpaperTick) {
        self.done = true;
        // Original SetPokeStorageTask(Task_PokeStorageMain) resets state0.
        self.state = 0;
        tick.resume_arrows = true;
        tick.done = true;
    }

    fn begin_fade(&mut self, start: u8, target: u8) {
        let obj_first = self
            .fade
            .as_ref()
            .map_or(self.obj_first, |fade| !fade.next_is_bg());
        self.fade = Some(PaletteFade::begin(
            1,
            start,
            target,
            FadeColor::WhiteAlpha,
            obj_first,
        ));
        // BeginNormalPaletteFade performs an immediate Update, CPU upload and
        // then clears transferPending. Storage CB2 has no second fade update.
        self.transfer_pending = false;
    }

    fn update_fade(&mut self) -> u8 {
        if self.transfer_pending {
            return 0xff;
        }
        let Some(fade) = &mut self.fade else {
            return 0;
        };
        let was_finishing = fade.finishing();
        let applied = fade.tick();
        self.transfer_pending = !fade.finishing() && fade.active();
        if !fade.active() {
            0
        } else if applied.is_none() && !was_finishing {
            2
        } else {
            1
        }
    }

    fn change(&mut self, dma_busy: bool, tick: &mut WallpaperTick) -> bool {
        match self
            .change_state
            .expect("wallpaper owner initializes change")
        {
            0 => {
                self.begin_fade(0, 16);
                self.change_state = Some(1);
            }
            1 => {
                if self.update_fade() == 0 {
                    tick.load_gfx = true;
                    self.change_state = Some(2);
                }
            }
            2 => {
                if !dma_busy {
                    tick.cycle_title_color = true;
                    self.begin_fade(16, 0);
                    self.change_state = Some(3);
                }
            }
            3 => {
                if self.update_fade() == 0 {
                    self.change_state = Some(4);
                }
            }
            4 => return false,
            _ => unreachable!("original wallpaper graphics change state"),
        }
        true
    }

    /// Original CB2_PokeStorage does not call UpdatePaletteFade. The VBlank
    /// TransferPlttBuffer uploads the already faded colors and clears this
    /// gate. Call once after every storage callback, not as a second fade tick.
    pub fn end_callback(&mut self) {
        self.transfer_pending = false;
    }

    pub fn rows(&self) -> &[&'static str; 4] {
        &self.rows
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn is_open(&self) -> bool {
        self.menu_open
    }
    pub fn is_done(&self) -> bool {
        self.done
    }
    pub fn state(&self) -> u8 {
        self.state
    }
    pub fn change_state(&self) -> Option<u8> {
        self.change_state
    }
    pub fn message(&self) -> &'static str {
        self.message
    }
    pub fn next_is_bg(&self) -> bool {
        self.fade
            .as_ref()
            .map_or(!self.obj_first, PaletteFade::next_is_bg)
    }

    pub fn palette_view(&self) -> Option<PaletteView> {
        self.fade.as_ref().map(|fade| PaletteView {
            mask: self.palette_mask,
            // Original PaletteFadeControl's blendColor field is 15 bits:
            // RGB_WHITEALPHA (0xffff) is stored as 0x7fff.
            target_rgb555: 0x7fff,
            bg_coeff: fade.bg_coeff(),
            obj_coeff: fade.obj_coeff(),
        })
    }

    pub fn geometry(&self) -> (i32, i32, i32, i32) {
        menu_geometry(&self.rows)
    }

    /// Same original AddMenu frame/palette/Copy1 renderer as ActionPopup.
    /// The caller draws message() in storage window1; this draws window2 only.
    pub fn draw(&self, fb: &mut FrameBuffer, frame_type: u8) {
        if !self.menu_open {
            return;
        }
        draw_menu(fb, frame_type, &self.rows, self.cursor);
    }

    pub fn debug(&self) -> serde_json::Value {
        let (x, y, w, h) = self.geometry();
        serde_json::json!({"state":self.state,"done":self.done,"set_id":self.set_id,"wallpaper_id":self.wallpaper_id,
            "rows":self.rows,"first_text_id":self.first_text_id,"cursor":self.cursor,"open":self.menu_open,
            "message":self.message,"geometry":[x,y,w,h],"change_state":self.change_state,
            "palette_mask":self.palette_mask,"transfer_pending":self.transfer_pending,
            "fade_active":self.fade.as_ref().is_some_and(PaletteFade::active),
            "fade_y":self.fade.as_ref().map_or(0,PaletteFade::y),
            "bg_coeff":self.fade.as_ref().map_or(0,PaletteFade::bg_coeff),
            "obj_coeff":self.fade.as_ref().map_or(0,PaletteFade::obj_coeff),"next_is_bg":self.next_is_bg()})
    }
}

pub(crate) fn menu_geometry(rows: &[&str]) -> (i32, i32, i32, i32) {
    let width = rows
        .iter()
        .map(|text| text.chars().count())
        .max()
        .unwrap_or(0) as i32
        + 2;
    let height = rows.len() as i32 * 2;
    ((29 - width) * 8, (15 - height) * 8, width * 8, height * 8)
}

/// Original AddMenu's user frame and FONT_NORMAL_COPY_1 renderer. BoxOptions
/// and Wallpaper categories share the same four-row window geometry.
pub(crate) fn draw_menu(fb: &mut FrameBuffer, frame_type: u8, rows: &[&str], cursor: usize) {
    if rows.is_empty() {
        return;
    }
    use firered_data::mon_markings as art;
    let (x, y, width, height) = menu_geometry(rows);
    for row in 0..height / 8 + 2 {
        for col in 0..width / 8 + 2 {
            let edge_y = if row == 0 {
                0
            } else if row == height / 8 + 1 {
                2
            } else {
                1
            };
            let edge_x = if col == 0 {
                0
            } else if col == width / 8 + 1 {
                2
            } else {
                1
            };
            if edge_x != 1 || edge_y != 1 {
                crate::mon_markings::blit(
                    fb,
                    art::user_frame_tile(frame_type, (edge_y * 3 + edge_x) as usize),
                    8,
                    8,
                    x - 8 + col * 8,
                    y - 8 + row * 8,
                );
            }
        }
    }
    let fill = art::popup_color(1);
    for py in y..y + height {
        for px in x..x + width {
            fb.set_pixel(px as u32, py as u32, Rgba::rgb(fill[0], fill[1], fill[2]));
        }
    }
    let colors = [fill, art::popup_color(2), art::popup_color(3)];
    for (i, text) in rows.iter().enumerate() {
        crate::storage_action_menu::draw_copy1(
            fb,
            text,
            x + 8,
            y + 2 + i as i32 * 16,
            (x, y, width, height),
            colors,
        );
    }
    crate::storage_action_menu::draw_copy1(
        fb,
        "▶",
        x,
        y + 2 + cursor as i32 * 16,
        (x, y, width, height),
        colors,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-scroll/oracle/wallpaper")
            .join(name)
    }
    fn csv(name: &str) -> (Vec<String>, Vec<Vec<String>>) {
        let raw = std::fs::read_to_string(path(name)).unwrap();
        let mut lines = raw.lines();
        let header: Vec<String> = lines
            .next()
            .unwrap()
            .split(',')
            .map(str::to_owned)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|line| line.split(',').map(str::to_owned).collect())
            .collect();
        for row in &rows {
            assert_eq!(row.len(), header.len(), "{row:?}");
        }
        (header, rows)
    }
    fn text<'a>(header: &[String], row: &'a [String], key: &str) -> &'a str {
        &row[header.iter().position(|h| h == key).unwrap()]
    }
    fn n(header: &[String], row: &[String], key: &str) -> i64 {
        text(header, row, key).parse().unwrap()
    }
    fn menu(kind: usize) -> WallpaperMenu {
        let mut menu = WallpaperMenu::new(0x0008_03f0, false);
        if kind == 0 {
            menu.add_menu(THEMES, SCENERY_FIRST);
        } else {
            menu.add_menu(
                WALLPAPERS[kind - 1],
                WALLPAPER_FIRST + (kind as i16 - 1) * 4,
            );
        }
        menu
    }

    #[test]
    fn wallpaper_original_all5280_menu_inputs_channels_geometry_and_labels() {
        let (header, rows) = csv("menu-input.csv");
        assert_eq!(rows.len(), 5280);
        for row in &rows {
            let mut menu = menu(n(&header, row, "kind") as usize);
            menu.cursor = n(&header, row, "cursor") as usize;
            let mut tick = WallpaperTick::default();
            let result = menu.handle_menu(n(&header, row, "joy_new") as u16, &mut tick);
            assert_eq!(i64::from(result), n(&header, row, "result"), "{row:?}");
            assert_eq!(
                menu.cursor as i64,
                n(&header, row, "after_cursor"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(tick.select_sounds),
                n(&header, row, "se_count"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(tick.menu_remove_calls),
                n(&header, row, "removes"),
                "{row:?}"
            );
            assert_eq!(menu.menu_open, n(&header, row, "visible") != 0, "{row:?}");
            let (x, y, w, h) = menu.geometry();
            assert_eq!(
                (i64::from(x), i64::from(y), i64::from(w), i64::from(h)),
                (
                    n(&header, row, "tile_left") * 8,
                    n(&header, row, "tile_top") * 8,
                    n(&header, row, "width") * 8,
                    n(&header, row, "height") * 8
                ),
                "{row:?}"
            );
            let ids = (0..4)
                .map(|i| (menu.first_text_id + i).to_string())
                .collect::<Vec<_>>()
                .join("|");
            assert_eq!(ids, text(&header, row, "rows"), "{row:?}");
        }
        let source: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path("menu-data.json")).unwrap())
                .unwrap();
        let keys = [
            [
                "gPCText_Scenery1",
                "gPCText_Scenery2",
                "gPCText_Scenery3",
                "gPCText_Etcetera",
            ],
            [
                "gPCText_Forest",
                "gPCText_City",
                "gPCText_Desert",
                "gPCText_Savanna",
            ],
            [
                "gPCText_Crag",
                "gPCText_Volcano",
                "gPCText_Snow",
                "gPCText_Cave",
            ],
            [
                "gPCText_Beach",
                "gPCText_Seafloor",
                "gPCText_River",
                "gPCText_Sky",
            ],
            [
                "gPCText_PolkaDot",
                "gPCText_Pokecenter",
                "gPCText_Machine",
                "gPCText_Simple",
            ],
        ];
        for (kind, names) in keys.iter().enumerate() {
            let menu = menu(kind);
            for (index, name) in names.iter().enumerate() {
                assert_eq!(menu.rows[index], source["labels"][*name].as_str().unwrap());
            }
        }
    }

    #[test]
    fn wallpaper_original_300_flows_21700_callbacks_43400_task_and_vblank_snapshots() {
        let (header, rows) = csv("task-flow.csv");
        assert_eq!(rows.len(), 43400);
        let mut current_case = -1;
        let mut menu = WallpaperMenu::new(0, false);
        let mut tick = WallpaperTick::default();
        let mut stored = 8u8;
        let mut cases = 0;
        let mut commit_count = 0;
        let mut load_count = 0;
        let mut cycle_count = 0;
        let message_source: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path("message-data.json")).unwrap())
                .unwrap();
        for row in &rows {
            let id = n(&header, row, "case");
            if id != current_case {
                current_case = id;
                cases += 1;
                menu = WallpaperMenu::new(
                    n(&header, row, "palette_mask") as u32,
                    n(&header, row, "initial_toggle") != 0,
                );
                stored = 8;
            }
            let phase = text(&header, row, "phase");
            if phase == "task_after" {
                tick = menu.tick_raw(
                    n(&header, row, "joy_new") as u16,
                    n(&header, row, "dma_busy") != 0,
                );
                if let Some(id) = tick.commit {
                    stored = id;
                    commit_count += 1;
                }
                load_count += usize::from(tick.load_gfx);
                cycle_count += usize::from(tick.cycle_title_color);
            } else {
                assert_eq!(phase, "vblank_after");
                menu.end_callback();
            }
            assert_eq!(i64::from(menu.state), n(&header, row, "state"), "{row:?}");
            assert_eq!(menu.done, n(&header, row, "owner") == 1, "{row:?}");
            assert_eq!(i64::from(menu.set_id), n(&header, row, "set_id"), "{row:?}");
            assert_eq!(
                i64::from(menu.wallpaper_id),
                n(&header, row, "wallpaper_id"),
                "{row:?}"
            );
            assert_eq!(menu.cursor as i64, n(&header, row, "cursor"), "{row:?}");
            assert_eq!(
                menu.menu_open,
                n(&header, row, "menu_visible") != 0,
                "{row:?}"
            );
            assert_eq!(
                i64::from(tick.select_sounds),
                n(&header, row, "se_count"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(tick.menu_remove_calls),
                n(&header, row, "removes"),
                "{row:?}"
            );
            assert_eq!(
                tick.commit.is_some(),
                n(&header, row, "commits") != 0,
                "{row:?}"
            );
            assert_eq!(tick.load_gfx, n(&header, row, "loads") != 0, "{row:?}");
            assert_eq!(
                tick.cycle_title_color,
                n(&header, row, "cycles") != 0,
                "{row:?}"
            );
            assert_eq!(
                tick.resume_arrows,
                n(&header, row, "resume_arrows") != 0,
                "{row:?}"
            );
            assert_eq!(
                i64::from(stored),
                n(&header, row, "stored_wallpaper"),
                "{row:?}"
            );
            assert_eq!(
                n(&header, row, "payload_ok"),
                1,
                "original setter changed name/mon/current-box sentinel: {row:?}"
            );
            assert_eq!(
                i64::from(menu.change_state.unwrap_or(0)),
                n(&header, row, "change_state"),
                "{row:?}"
            );
            assert_eq!(
                menu.fade.as_ref().is_some_and(PaletteFade::active),
                n(&header, row, "fade_active") != 0,
                "{row:?}"
            );
            assert_eq!(
                i64::from(menu.fade.as_ref().map_or(0, PaletteFade::y)),
                n(&header, row, "fade_y"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(menu.fade.as_ref().map_or(0, PaletteFade::bg_coeff)),
                n(&header, row, "bg_coeff"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(menu.fade.as_ref().map_or(0, PaletteFade::obj_coeff)),
                n(&header, row, "obj_coeff"),
                "{row:?}"
            );
            assert_eq!(
                menu.next_is_bg(),
                n(&header, row, "obj_toggle") == 0,
                "{row:?}"
            );
            assert_eq!(
                menu.transfer_pending,
                n(&header, row, "transfer_pending") != 0,
                "{row:?}"
            );
            let (x, y, w, h) = menu.geometry();
            assert_eq!(
                (i64::from(x), i64::from(y), i64::from(w), i64::from(h)),
                (
                    n(&header, row, "tile_left") * 8,
                    n(&header, row, "tile_top") * 8,
                    n(&header, row, "width") * 8,
                    n(&header, row, "height") * 8
                ),
                "{row:?}"
            );
            let message_id = n(&header, row, "message_id");
            let expected = if message_id < 0 {
                ""
            } else {
                message_source[message_id.to_string()].as_str().unwrap()
            };
            assert_eq!(menu.message, expected, "{row:?}");
        }
        assert_eq!(
            (cases, commit_count, load_count, cycle_count),
            (300, 288, 288, 288)
        );
    }

    #[test]
    fn wallpaper_original_fresh_crt_and_reshow_seed_bg_bank_without_cb2_tail_updates() {
        let (header, rows) = csv("entry-reset.csv");
        let mut fresh = 0;
        let mut reshow_done = false;
        for row in &rows {
            if text(&header, row, "route") == "fresh_crt" {
                fresh += 1;
                assert_eq!(
                    n(&header, row, "obj_toggle"),
                    0,
                    "reset/CRT must preserve BG first"
                );
                assert_eq!(
                    n(&header, row, "fade_update_calls"),
                    0,
                    "CB2/main callbacks have no implicit fade update"
                );
            } else if n(&header, row, "owner") == 1 {
                reshow_done = true;
                assert_eq!(n(&header, row, "obj_toggle"), 0);
                assert_eq!(n(&header, row, "active"), 0);
            }
        }
        assert_eq!(fresh, 13);
        assert!(reshow_done);
    }

    #[test]
    fn box_options_draw_geometry_and_text_use_original_add_box_menu_and_add_menu() {
        let (header, rows) = csv("box-menu.csv");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        let labels = ["JUMP", "WALLPAPER", "NAME", "CANCEL"];
        let (x, y, w, h) = menu_geometry(&labels);
        assert_eq!(
            (i64::from(x), i64::from(y), i64::from(w), i64::from(h)),
            (
                n(&header, row, "tile_left") * 8,
                n(&header, row, "tile_top") * 8,
                n(&header, row, "width") * 8,
                n(&header, row, "height") * 8
            )
        );
        assert_eq!(text(&header, row, "rows"), "9|10|11|0");
        let source: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path("menu-data.json")).unwrap())
                .unwrap();
        for (label, name) in labels.iter().zip([
            "gPCText_Jump",
            "gPCText_Wallpaper",
            "gPCText_Name",
            "gPCText_Cancel",
        ]) {
            assert_eq!(*label, source["labels"][name].as_str().unwrap());
        }
    }
}
