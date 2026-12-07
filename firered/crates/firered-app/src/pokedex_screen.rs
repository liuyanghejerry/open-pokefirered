//! Original FireRed Pokédex callback owner.
//!
//! Work in progress: public integration/graphics contracts are established
//! first. Source task bodies and independent C differential fixtures follow;
//! this module must not be qualified or run before the unified freeze.
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::pokedex_screen::{self as data, ListItem};

pub(crate) type Snapshot = data::Snapshot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    PlaySe(u16),
    /// PlayCry_NormalNoDucking(...,0,CRY_VOLUME_RS125,normal priority).
    Cry(String),
    HelpContext(u8),
    BgmVolume {
        volume: u16,
        suppress_help_reduction: bool,
    },
    ReturnToField,
}

/// Original PokedexScreenData scalar/resource fields. CursorPos is the
/// original list's top/scroll offset; ItemsAbove is its visible selected row.
/// Graphics leaves modify resource/window fields, never this task's clock.
#[derive(Clone, Debug)]
pub(crate) struct ScreenState {
    pub task_id: u8,
    pub state: u8,
    pub data: [u8; 2],
    pub area_markers_task_id: u8,
    pub unlocked_categories: u32,
    pub mode_select_input: u32,
    pub mode_select_items_above: u16,
    pub mode_select_cursor_pos: u16,
    pub mode_select_window_id: u8,
    pub selection_icon_window_id: u8,
    pub dex_counts_window_id: u8,
    pub mode_select_list_menu_id: u8,
    pub page_species: [u16; 4],
    pub category_mon_window_ids: [u8; 4],
    pub category_mon_info_window_ids: [u8; 4],
    pub category: u8,
    pub first_page_in_category: u8,
    pub last_page_in_category: u8,
    pub page_num: u8,
    pub num_mons_on_page: u8,
    pub category_cursor_pos_in_page: u8,
    pub category_page_selection_cursor_timer: u8,
    pub parent_of_category_menu: u8,
    pub characteristic_menu_input: u32,
    pub kanto_order_menu_items_above: u16,
    pub kanto_order_menu_cursor_pos: u16,
    pub characteristic_order_menu_items_above: u16,
    pub characteristic_order_menu_cursor_pos: u16,
    pub national_order_menu_items_above: u16,
    pub national_order_menu_cursor_pos: u16,
    pub numerical_order_window_id: u8,
    pub ordered_list_menu_task_id: u8,
    pub dex_order_id: u8,
    pub list_items: Vec<ListItem>,
    pub ordered_dex_count: u16,
    pub window_ids: [u8; 16],
    pub dex_species: u16,
    pub scroll_arrows_task_id: u8,
    pub category_page_cursor_task_id: u8,
    pub mode_select_cursor_pos_bak: u16,
    pub unlocked_sevii_areas: u8,
    pub num_seen_kanto: u16,
    pub num_owned_kanto: u16,
    pub num_seen_national: u16,
    pub num_owned_national: u16,
}
impl Default for ScreenState {
    fn default() -> Self {
        Self {
            task_id: 0,
            state: 0,
            data: [0; 2],
            area_markers_task_id: 0,
            unlocked_categories: 0,
            mode_select_input: 0,
            mode_select_items_above: 1,
            mode_select_cursor_pos: 0,
            mode_select_window_id: 255,
            selection_icon_window_id: 255,
            dex_counts_window_id: 255,
            mode_select_list_menu_id: 0,
            page_species: [65535; 4],
            category_mon_window_ids: [255; 4],
            category_mon_info_window_ids: [255; 4],
            category: 0,
            first_page_in_category: 0,
            last_page_in_category: 0,
            page_num: 0,
            num_mons_on_page: 0,
            category_cursor_pos_in_page: 0,
            category_page_selection_cursor_timer: 0,
            parent_of_category_menu: 0,
            characteristic_menu_input: 0,
            kanto_order_menu_items_above: 0,
            kanto_order_menu_cursor_pos: 0,
            characteristic_order_menu_items_above: 0,
            characteristic_order_menu_cursor_pos: 0,
            national_order_menu_items_above: 0,
            national_order_menu_cursor_pos: 0,
            numerical_order_window_id: 255,
            ordered_list_menu_task_id: 0,
            dex_order_id: 0,
            list_items: Vec::new(),
            ordered_dex_count: 0,
            window_ids: [255; 16],
            dex_species: 0,
            scroll_arrows_task_id: 255,
            category_page_cursor_task_id: 255,
            mode_select_cursor_pos_bak: 0,
            unlocked_sevii_areas: 0,
            num_seen_kanto: 0,
            num_owned_kanto: 0,
            num_seen_national: 0,
            num_owned_national: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Callback {
    Open,
    Main,
    Close(u8),
    Done,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainTask {
    Top,
    Numerical,
    Characteristic,
    Category,
    Mon,
}

/// Source NORMAL_FADE buffer and transfer state. Unlike a screen-wide tint,
/// LoadPalette can overwrite individual unfaded/faded entries during a fade.
#[derive(Clone)]
struct Palettes {
    unfaded: [u16; 512],
    faded: [u16; 512],
    shown: [u16; 512],
    mask: u32,
    pending: u32,
    y: u8,
    target: u8,
    color: u16,
    active: bool,
    obj: bool,
    finishing: bool,
    finish_count: u8,
    disabled: bool,
}
impl Default for Palettes {
    fn default() -> Self {
        Self {
            unfaded: [0; 512],
            faded: [0; 512],
            shown: [0; 512],
            mask: 0,
            pending: 0,
            y: 0,
            target: 0,
            color: 0,
            active: false,
            obj: false,
            finishing: false,
            finish_count: 0,
            disabled: true,
        }
    }
}
impl Palettes {
    fn update(&mut self) {
        if self.pending != 0 {
            return;
        }
        if self.active {
            if self.finishing {
                if self.finish_count == 4 {
                    self.active = false;
                    self.finishing = false;
                    self.finish_count = 0;
                } else {
                    self.finish_count += 1;
                }
            } else {
                let offset = if self.obj { 256 } else { 0 };
                let mask = if self.obj {
                    self.mask >> 16
                } else {
                    self.mask & 65535
                };
                for bank in 0..16 {
                    if mask & (1 << bank) != 0 {
                        for i in offset + bank * 16..offset + bank * 16 + 16 {
                            let mut out = 0;
                            for shift in [0, 5, 10] {
                                let a = ((self.unfaded[i] >> shift) & 31) as i32;
                                let b = ((self.color >> shift) & 31) as i32;
                                out |= ((a + (((b - a) * i32::from(self.y)) >> 4)) as u16) << shift;
                            }
                            self.faded[i] = out;
                        }
                    }
                }
                self.obj = !self.obj;
                if !self.obj {
                    if self.y == self.target {
                        self.mask = 0;
                        self.finishing = true;
                    } else if self.y < self.target {
                        self.y = (self.y + 2).min(self.target);
                    } else {
                        self.y = self.y.saturating_sub(2).max(self.target);
                    }
                }
            }
        }
        self.pending = self.mask;
    }
    fn begin(&mut self, mask: u32, start: u8, target: u8, color: u16) {
        if self.active {
            return;
        }
        self.mask = mask;
        self.y = start;
        self.target = target;
        self.color = color & 0x7fff;
        self.active = true;
        self.update();
        // BeginNormalPaletteFade copies PLTT immediately even while disabled.
        self.shown = self.faded;
        self.pending = 0;
    }
    fn vblank(&mut self) {
        if !self.disabled {
            self.shown = self.faded;
            self.pending = 0;
        }
    }
}

pub(crate) struct PokedexScreen {
    snapshot: Snapshot,
    screen: ScreenState,
    callback: Callback,
    main_task: MainTask,
    callbacks: u64,
    effects: Vec<Effect>,
    graphics: Box<crate::pokedex_screen_render::DexGraphics>,
    palettes: Palettes,
    tasks: [bool; 16],
    load_task: Option<u8>,
    repeated: u16,
}
impl PokedexScreen {
    /// Allocation is separate from the next original Open callback.
    #[inline(never)]
    pub(crate) fn new(snapshot: Snapshot) -> Self {
        let graphics = crate::pokedex_screen_render::DexGraphics::new_boxed(&snapshot);
        Self {
            snapshot,
            screen: ScreenState::default(),
            callback: Callback::Open,
            main_task: MainTask::Top,
            callbacks: 0,
            effects: vec![],
            graphics,
            palettes: Palettes::default(),
            tasks: [false; 16],
            load_task: None,
            repeated: 0,
        }
    }
    fn alloc_task(&mut self) -> u8 {
        let id = self
            .tasks
            .iter()
            .position(|v| !v)
            .expect("original task capacity");
        self.tasks[id] = true;
        id as u8
    }
    fn free_task(&mut self, id: u8) {
        if id < 16 {
            self.tasks[id as usize] = false;
        }
    }
    fn sync_palette(&mut self) {
        for write in self.graphics.take_palette_writes() {
            let end = write.offset + write.colors.len();
            self.palettes.unfaded[write.offset..end].copy_from_slice(&write.colors);
            self.palettes.faded[write.offset..end].copy_from_slice(&write.colors);
        }
    }
    fn fade(&mut self, mask: u32, a: u8, b: u8, color: u16) {
        self.sync_palette();
        self.palettes.begin(mask, a, b, color);
    }
    fn white(&mut self, a: u8, b: u8) {
        self.fade(!0x8000u32, a, b, 0x7fff);
    }
    fn copy_all(&mut self) {
        for bg in [3, 2, 1, 0] {
            self.graphics.copy_bg(bg);
        }
    }
    fn hide_body(&mut self) {
        for bg in [3, 2, 1] {
            self.graphics.hide_bg(bg);
        }
    }
    fn clear_body(&mut self, bg: u8) {
        self.graphics.fill_bg(bg, 0, 0, 2, 30, 16, None);
    }
    fn set_main(&mut self, main: MainTask) {
        self.main_task = main;
        self.screen.state = 0;
    }
    fn cry(&mut self) {
        if let Some(name) =
            firered_data::pokedex::species_numbers::native_species_name(self.screen.dex_species)
        {
            self.effects.push(Effect::Cry(name.to_string()));
        }
    }
    fn se(&mut self, id: u16) {
        self.effects.push(Effect::PlaySe(id));
    }
    fn start_cry(&mut self, input: &InputState) {
        if input.is_just_pressed(GbButton::Start) {
            self.cry();
        }
    }
    pub(crate) fn tick(&mut self, input: &InputState) {
        self.tick_channels(input, crate::game::repeated_keys());
    }
    fn tick_channels(&mut self, input: &InputState, repeated: u16) {
        self.repeated = repeated;
        self.callbacks += 1;
        match self.callback {
            Callback::Open => {
                self.screen = ScreenState::default();
                self.tasks = [false; 16];
                self.load_task = Some(self.alloc_task());
                self.screen.task_id = self.alloc_task();
                self.screen.num_seen_kanto = self.snapshot.flags.seen_count(151);
                self.screen.num_owned_kanto = self.snapshot.flags.caught_count(151);
                self.screen.num_seen_national = self.snapshot.flags.seen_count(386);
                self.screen.num_owned_national = self.snapshot.flags.caught_count(386);
                self.palettes = Palettes::default();
                self.graphics.load_resources();
                self.sync_palette();
                self.effects.push(Effect::BgmVolume {
                    volume: 128,
                    suppress_help_reduction: true,
                });
                self.effects.push(Effect::HelpContext(4));
                self.callback = Callback::Main;
            }
            Callback::Main => {
                // Original OR is deliberate: busy BG copies permit RunTasks
                // even while a normal fade is active.
                if !self.palettes.active || self.graphics.dma_busy() {
                    if !self.graphics.dma_busy() {
                        if let Some(id) = self.load_task.take() {
                            self.free_task(id);
                        }
                    }
                    match self.main_task {
                        MainTask::Top => self.top(input),
                        MainTask::Numerical => self.ordered(input, false),
                        MainTask::Characteristic => self.ordered(input, true),
                        MainTask::Category => self.category(input),
                        MainTask::Mon => self.mon(input),
                    }
                    self.sync_palette();
                    self.graphics.run_aux_tasks();
                    self.sync_palette();
                    self.graphics.animate_sprites();
                    self.graphics.build_oam();
                } else {
                    self.palettes.update();
                }
            }
            Callback::Close(0) => {
                self.fade(u32::MAX, 0, 16, 0);
                self.callback = Callback::Close(1);
            }
            Callback::Close(1) => {
                if !self.palettes.active {
                    self.callback = Callback::Close(2);
                } else {
                    self.palettes.update();
                }
            }
            Callback::Close(2) => {
                self.screen.list_items.clear();
                self.tasks = [false; 16];
                self.effects.push(Effect::BgmVolume {
                    volume: 256,
                    suppress_help_reduction: false,
                });
                self.effects.push(Effect::ReturnToField);
                self.callback = Callback::Done;
            }
            Callback::Close(_) | Callback::Done => {}
        }
        self.sync_palette();
    }
    pub(crate) fn vblank(&mut self) {
        if self.callback != Callback::Open {
            self.graphics.vblank();
            self.palettes.vblank();
        }
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        self.graphics.draw(fb, &self.palettes.shown);
    }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }
    pub(crate) fn input_ready(&self) -> bool {
        self.callback == Callback::Main
            && (!self.palettes.active || self.graphics.dma_busy())
            && match self.main_task {
                MainTask::Top | MainTask::Numerical | MainTask::Characteristic => {
                    self.screen.state == 6
                }
                MainTask::Category => matches!(self.screen.state, 5 | 17 | 23),
                MainTask::Mon => matches!(self.screen.state, 5 | 9),
            }
    }
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        let s = &self.screen;
        serde_json::json!({"callback":format!("{:?}",self.callback),"main":format!("{:?}",self.main_task),
            "state":s.state,"callbacks":self.callbacks,"input_ready":self.input_ready(),
            "fade_active":self.palettes.active,"palette_y":self.palettes.y,"palette_obj":self.palettes.obj,
            "palette_pending":self.palettes.pending,"buffer_transfer_disabled":self.palettes.disabled,
            "dma_busy":self.graphics.dma_busy(),"national":self.snapshot.national,
            "mode_select_input":s.mode_select_input,"top_scroll":s.mode_select_cursor_pos,"top_row":s.mode_select_items_above,
            "dex_order_id":s.dex_order_id,"ordered_count":s.ordered_dex_count,"ordered_selection":s.characteristic_menu_input,
            "ordered_scroll":self.order_cursor().0,"ordered_row":self.order_cursor().1,
            "category":s.category,"page":s.page_num,"page_species":s.page_species,"page_count":s.num_mons_on_page,
            "category_slot":s.category_cursor_pos_in_page,"parent":s.parent_of_category_menu,
            "unlocked_categories":s.unlocked_categories,"unlocked_sevii":s.unlocked_sevii_areas,
            "area_markers":self.graphics.debug_area_markers(),
            "species":s.dex_species,"data":s.data,"windows":s.window_ids,"tasks":self.tasks})
    }
    fn remove_top(&mut self) {
        self.free_task(self.screen.mode_select_list_menu_id);
        self.graphics
            .remove_window(&mut self.screen.mode_select_window_id);
        self.graphics
            .remove_window(&mut self.screen.selection_icon_window_id);
        self.graphics
            .remove_window(&mut self.screen.dex_counts_window_id);
    }
    fn destroy_arrows(&mut self) {
        let id = self.screen.scroll_arrows_task_id;
        self.graphics.destroy_arrows(id);
        self.free_task(id);
    }
    fn arrows(&mut self, kind: u8, current: u16, max: u16) {
        let id = self.alloc_task();
        self.screen.scroll_arrows_task_id = id;
        self.graphics.create_arrows(id, kind, current, max);
        if kind == 3 {
            self.graphics
                .set_arrow_min(id, u16::from(self.screen.first_page_in_category));
        }
    }
    fn destroy_cursor(&mut self) {
        let id = self.screen.category_page_cursor_task_id;
        self.graphics.destroy_cursor(id);
        self.free_task(id);
    }
    fn top(&mut self, input: &InputState) {
        match self.screen.state {
            0 => {
                self.screen.unlocked_categories = (0..9).fold(0, |a, i| {
                    a | ((data::category_unlocked(i, &self.snapshot.flags, self.snapshot.national)
                        as u32)
                        << i)
                });
                self.screen.state = 2;
            }
            1 => {
                self.destroy_arrows();
                self.graphics
                    .remove_window(&mut self.screen.mode_select_window_id);
                self.graphics
                    .remove_window(&mut self.screen.selection_icon_window_id);
                self.graphics
                    .remove_window(&mut self.screen.dex_counts_window_id);
                self.free_task(self.screen.task_id);
                self.callback = Callback::Close(0);
            }
            2 => {
                self.screen.mode_select_list_menu_id = self.alloc_task();
                self.graphics.init_top(&mut self.screen, &self.snapshot);
                self.screen.state = 3;
            }
            3 => {
                self.copy_all();
                self.screen.state = 4;
            }
            4 => {
                for bg in [3, 2, 1, 0] {
                    self.graphics.show_bg(bg);
                }
                if self.palettes.disabled {
                    self.palettes.disabled = false;
                    self.fade(u32::MAX, 0, 0, 0x7fff);
                } else {
                    self.white(16, 0);
                }
                self.screen.state = 5;
            }
            5 => {
                self.screen.mode_select_cursor_pos_bak = self.screen.mode_select_cursor_pos;
                self.arrows(
                    if self.snapshot.national { 1 } else { 0 },
                    self.screen.mode_select_cursor_pos_bak,
                    if self.snapshot.national { 11 } else { 10 },
                );
                self.screen.state = 6;
            }
            6 => {
                self.screen.mode_select_input = self.process_list(input, true) as u32;
                self.screen.mode_select_cursor_pos_bak = self.screen.mode_select_cursor_pos;
                self.graphics.update_arrows(
                    self.screen.scroll_arrows_task_id,
                    self.screen.mode_select_cursor_pos_bak,
                );
                if input.is_just_pressed(GbButton::A) {
                    match self.screen.mode_select_input as i32 {
                        -2 => self.screen.state = 1,
                        id @ 0..=8 => {
                            if self.screen.unlocked_categories & (1 << id) != 0 {
                                self.destroy_arrows();
                                self.screen.category = id as u8;
                                self.white(0, 16);
                                self.screen.state = 7;
                            }
                        }
                        id @ 9..=14 => {
                            self.destroy_arrows();
                            self.screen.dex_order_id = (id - 9) as u8;
                            self.white(0, 16);
                            self.screen.state = if matches!(id, 9 | 14) { 9 } else { 8 };
                            if self.screen.state == 8 {
                                self.screen.characteristic_order_menu_items_above = 0;
                                self.screen.characteristic_order_menu_cursor_pos = 0;
                            }
                        }
                        _ => {}
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    self.screen.state = 1;
                }
            }
            7 => {
                self.remove_top();
                self.graphics.fill_bg(1, 0, 0, 0, 32, 20, None);
                self.graphics.copy_bg(1);
                self.screen.page_num = 0;
                self.screen.category_cursor_pos_in_page = 0;
                self.screen.parent_of_category_menu = 0;
                self.set_main(MainTask::Category);
            }
            state @ (8 | 9) => {
                self.remove_top();
                self.graphics.hide_bg(1);
                self.set_main(if state == 8 {
                    MainTask::Characteristic
                } else {
                    MainTask::Numerical
                });
            }
            _ => {}
        }
    }
    fn order_cursor(&self) -> (u16, u16) {
        let s = &self.screen;
        match s.dex_order_id {
            0 => (
                s.kanto_order_menu_cursor_pos,
                s.kanto_order_menu_items_above,
            ),
            5 => (
                s.national_order_menu_cursor_pos,
                s.national_order_menu_items_above,
            ),
            _ => (
                s.characteristic_order_menu_cursor_pos,
                s.characteristic_order_menu_items_above,
            ),
        }
    }
    fn set_order_cursor(&mut self, top: u16, row: u16) {
        let s = &mut self.screen;
        match s.dex_order_id {
            0 => {
                s.kanto_order_menu_cursor_pos = top;
                s.kanto_order_menu_items_above = row;
            }
            5 => {
                s.national_order_menu_cursor_pos = top;
                s.national_order_menu_items_above = row;
            }
            _ => {
                s.characteristic_order_menu_cursor_pos = top;
                s.characteristic_order_menu_items_above = row;
            }
        }
    }
    fn remove_ordered(&mut self) {
        self.free_task(self.screen.ordered_list_menu_task_id);
        self.graphics
            .remove_window(&mut self.screen.numerical_order_window_id);
    }
    fn ordered(&mut self, input: &InputState, characteristic: bool) {
        match self.screen.state {
            0 => {
                self.graphics.load_order_palettes();
                self.screen.list_items = data::ordered_list(
                    data::Order::from_id(self.screen.dex_order_id).unwrap(),
                    &self.snapshot.flags,
                    self.snapshot.national,
                );
                self.screen.ordered_dex_count = self.screen.list_items.len() as u16;
                self.screen.state = 2;
            }
            1 => {
                self.remove_ordered();
                self.graphics.hide_bg(1);
                self.set_main(MainTask::Top);
            }
            2 => {
                self.screen.ordered_list_menu_task_id = self.alloc_task();
                self.graphics
                    .init_ordered(&mut self.screen, &self.snapshot, characteristic);
                self.screen.state = 3;
            }
            3 => {
                self.graphics.copy_bg(3);
                self.graphics.copy_bg(1);
                self.screen.state = 4;
            }
            4 => {
                self.graphics.show_bg(1);
                self.white(16, 0);
                self.screen.state = 5;
            }
            5 => {
                self.screen.mode_select_cursor_pos_bak = self.order_cursor().0;
                self.arrows(
                    2,
                    self.screen.mode_select_cursor_pos_bak,
                    self.screen.ordered_dex_count.saturating_sub(9),
                );
                self.screen.state = 6;
            }
            6 => {
                self.screen.characteristic_menu_input = self.process_list(input, false) as u32;
                self.screen.mode_select_cursor_pos_bak = self.order_cursor().0;
                self.graphics.update_arrows(
                    self.screen.scroll_arrows_task_id,
                    self.screen.mode_select_cursor_pos_bak,
                );
                if input.is_just_pressed(GbButton::A) {
                    if self.screen.characteristic_menu_input & (1 << 16) != 0 {
                        let species = self.screen.characteristic_menu_input as u16;
                        let valid = if characteristic {
                            if let Some((c, p, slot)) = data::lookup_category(
                                species,
                                &self.snapshot.flags,
                                self.snapshot.national,
                            ) {
                                self.screen.category = c as u8;
                                self.screen.page_num = p as u8;
                                self.screen.category_cursor_pos_in_page = slot as u8;
                                true
                            } else {
                                false
                            }
                        } else {
                            self.screen.dex_species = species;
                            true
                        };
                        if valid {
                            self.destroy_arrows();
                            self.white(0, 16);
                            self.screen.state = 7;
                        }
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    self.destroy_arrows();
                    self.white(0, 16);
                    self.screen.state = 1;
                }
            }
            7 => {
                self.remove_ordered();
                self.graphics.fill_bg(1, 0, 0, 0, 32, 20, None);
                self.graphics.copy_bg(1);
                if characteristic {
                    self.screen.parent_of_category_menu = 1;
                    self.set_main(MainTask::Category);
                } else {
                    self.set_main(MainTask::Mon);
                }
            }
            _ => {}
        }
    }
    fn populate_page(&mut self) {
        let v = data::visible_species(
            usize::from(self.screen.category),
            usize::from(self.screen.page_num),
            &self.snapshot.flags,
            self.snapshot.national,
        );
        self.screen.page_species = [65535; 4];
        self.screen.num_mons_on_page = v.len() as u8;
        for (i, sp) in v.into_iter().enumerate() {
            self.screen.page_species[i] = sp;
        }
    }
    fn create_page(&mut self) {
        self.populate_page();
        self.graphics
            .create_category_page(&mut self.screen, &self.snapshot);
        self.sync_palette();
    }
    fn category_palette(&mut self, slot: u8) {
        if slot == 255 {
            self.screen.category_page_selection_cursor_timer = 0;
        } else {
            self.screen.category_page_selection_cursor_timer =
                (self.screen.category_page_selection_cursor_timer + 1) & 15;
        }
        self.graphics
            .category_palette_cursor(slot, self.screen.category_page_selection_cursor_timer);
        self.sync_palette();
    }
    fn category(&mut self, input: &InputState) {
        match self.screen.state {
            0 => {
                self.hide_body();
                let (a, b) = data::page_limits(
                    self.screen.category as usize,
                    &self.snapshot.flags,
                    self.snapshot.national,
                );
                self.screen.first_page_in_category = a as u8;
                self.screen.last_page_in_category = b as u8;
                if self.screen.page_num < a as u8 {
                    self.screen.page_num = a as u8;
                }
                self.screen.state = 2;
            }
            1 => {
                self.graphics.remove_category_windows(&mut self.screen);
                self.graphics.hide_bg(2);
                self.graphics.hide_bg(1);
                self.set_main(if self.screen.parent_of_category_menu == 1 {
                    MainTask::Characteristic
                } else {
                    MainTask::Top
                });
            }
            2 => {
                self.create_page();
                for bg in [3, 2, 1] {
                    self.graphics.copy_bg(bg);
                }
                self.category_palette(255);
                self.screen.state = 3;
            }
            3 => {
                self.white(16, 0);
                for bg in [3, 2, 1] {
                    self.graphics.show_bg(bg);
                }
                self.screen.state = 4;
            }
            4 => {
                self.screen.mode_select_cursor_pos_bak = self.screen.page_num as u16;
                self.arrows(
                    3,
                    self.screen.page_num as u16,
                    u16::from(self.screen.last_page_in_category.saturating_sub(1)),
                );
                let id = self.alloc_task();
                self.screen.category_page_cursor_task_id = id;
                self.graphics.create_cursor(id);
                self.screen.state = 5;
            }
            5 => self.category_input(input),
            6 | 7 => {
                self.destroy_arrows();
                self.destroy_cursor();
                self.white(0, 16);
                self.screen.state = 1;
            }
            8 | 10 => {
                self.graphics.remove_category_windows(&mut self.screen);
                self.category_palette(255);
                self.graphics
                    .update_cursor(self.screen.category_page_cursor_task_id, 0, 160);
                self.screen.category_page_selection_cursor_timer = 0;
                self.screen.data[0] = 0;
                self.screen.state += 1;
            }
            9 | 11 => {
                let dir = self.screen.state == 11;
                if self.flip(dir) {
                    self.screen.category_cursor_pos_in_page = if dir {
                        0
                    } else {
                        self.screen.num_mons_on_page.saturating_sub(1)
                    };
                    self.screen.state = 5;
                }
            }
            12 => {
                self.screen.dex_species =
                    self.screen.page_species[self.screen.category_cursor_pos_in_page as usize];
                self.se(5);
                self.screen.state = 14;
            }
            13 => {
                self.graphics.remove_dex_windows(&mut self.screen);
                self.screen.state = 4;
            }
            14 => {
                self.graphics
                    .draw_mon_page(&mut self.screen, &self.snapshot);
                self.screen.state = 15;
            }
            15 | 16 => {
                if self.screen.state == 15 {
                    self.screen.data = [0, 0];
                    self.screen.state = 16;
                }
                if self.screen.data[1] < 6 {
                    if self.screen.data[0] != 0 {
                        self.graphics.zoom(0, self.screen.data[1], &self.screen);
                        self.graphics.copy_bg(0);
                        self.screen.data[0] = 4;
                        self.screen.data[1] += 1;
                    } else {
                        self.screen.data[0] = self.screen.data[0].wrapping_sub(1);
                    }
                } else {
                    self.clear_body(0);
                    self.copy_all();
                    self.cry();
                    self.screen.data[0] = 0;
                    self.screen.state = 17;
                }
            }
            17 => {
                if input.is_just_pressed(GbButton::A) {
                    self.graphics.remove_dex_windows(&mut self.screen);
                    self.clear_body(1);
                    self.graphics.copy_bg(1);
                    self.screen.state = 21;
                } else if input.is_just_pressed(GbButton::B) {
                    self.screen.state = 18;
                } else {
                    self.start_cry(input);
                }
            }
            18 => {
                self.create_page();
                self.graphics.zoom(0, 6, &self.screen);
                self.copy_all();
                self.screen.state = 19;
            }
            19 | 20 => {
                if self.screen.state == 19 {
                    self.screen.data = [0, 6];
                    self.screen.state = 20;
                }
                if self.screen.data[1] != 0 {
                    if self.screen.data[0] != 0 {
                        self.screen.data[1] -= 1;
                        self.clear_body(0);
                        self.graphics.zoom(0, self.screen.data[1], &self.screen);
                        self.graphics.copy_bg(0);
                        self.screen.data[0] = 1;
                    } else {
                        self.screen.data[0] = self.screen.data[0].wrapping_sub(1);
                    }
                } else {
                    self.clear_body(0);
                    self.graphics.copy_bg(0);
                    self.screen.state = 13;
                }
            }
            21 => {
                self.area();
                self.screen.state = 22;
            }
            22 => {
                self.copy_all();
                self.screen.state = 23;
            }
            23 => {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    for bg in [2, 1, 0] {
                        self.clear_body(bg);
                        self.graphics.copy_bg(bg);
                    }
                    self.screen.state = if input.is_just_pressed(GbButton::A) {
                        26
                    } else {
                        24
                    };
                } else {
                    self.start_cry(input);
                }
            }
            24 => {
                self.destroy_area();
                self.screen.state = 25;
            }
            25 => {
                self.graphics
                    .draw_mon_page(&mut self.screen, &self.snapshot);
                self.copy_all();
                self.screen.state = 17;
            }
            26 => {
                self.destroy_area();
                self.screen.state = 18;
            }
            _ => {}
        }
    }
    fn category_input(&mut self, input: &InputState) {
        let slot = self.screen.category_cursor_pos_in_page;
        self.category_palette(slot);
        const COORDS: [[(i16, i16); 4]; 4] = [
            [(11, 11), (0, 0), (0, 0), (0, 0)],
            [(11, 3), (10, 11), (0, 0), (0, 0)],
            [(9, 2), (3, 11), (21, 11), (0, 0)],
            [(6, 3), (0, 12), (22, 11), (15, 4)],
        ];
        let (x, y) = COORDS[self.screen.num_mons_on_page.saturating_sub(1) as usize][slot as usize];
        self.graphics
            .update_cursor(self.screen.category_page_cursor_task_id, x * 8, y * 8);
        self.screen.mode_select_cursor_pos_bak = self.screen.page_num as u16;
        self.graphics.update_arrows(
            self.screen.scroll_arrows_task_id,
            self.screen.mode_select_cursor_pos_bak,
        );
        if input.is_just_pressed(GbButton::A)
            && self
                .snapshot
                .flags
                .is_seen(self.screen.page_species[slot as usize])
        {
            self.destroy_arrows();
            self.destroy_cursor();
            self.screen.state = 12;
            return;
        }
        let mut cmd = 0;
        if !input.is_held(GbButton::R) && self.rept(GbButton::Left) {
            if slot != 0 {
                self.screen.category_cursor_pos_in_page -= 1;
                self.se(5);
                return;
            } else {
                cmd = 1;
            }
        }
        if !input.is_held(GbButton::R) && self.rept(GbButton::Right) {
            if slot < self.screen.num_mons_on_page.saturating_sub(1) {
                self.screen.category_cursor_pos_in_page += 1;
                self.se(5);
                return;
            } else {
                cmd = 2;
            }
        }
        if cmd == 0 {
            cmd = match self.snapshot.button_mode {
                2 => {
                    if input.is_held(GbButton::R) && input.is_just_pressed(GbButton::Left) {
                        1
                    } else if input.is_held(GbButton::R) && input.is_just_pressed(GbButton::Right) {
                        2
                    } else {
                        0
                    }
                }
                1 => {
                    if input.is_just_pressed(GbButton::L) {
                        1
                    } else if input.is_just_pressed(GbButton::R) {
                        2
                    } else {
                        0
                    }
                }
                _ => 0,
            };
        }
        if cmd != 0 {
            let pages = data::unlocked_pages(
                self.screen.category as usize,
                &self.snapshot.flags,
                self.snapshot.national,
            );
            let next = if cmd == 1 {
                pages
                    .into_iter()
                    .rev()
                    .find(|p| *p < self.screen.page_num as usize)
            } else {
                pages
                    .into_iter()
                    .find(|p| *p > self.screen.page_num as usize)
            };
            if let Some(p) = next {
                self.screen.page_num = p as u8;
                self.screen.state = if cmd == 1 { 8 } else { 10 };
            } else {
                self.screen.page_num = if cmd == 1 {
                    self.screen.first_page_in_category
                } else {
                    self.screen.last_page_in_category.saturating_sub(1)
                };
                self.screen.state = 6;
            }
        }
        if input.is_just_pressed(GbButton::B) {
            self.screen.state = 6;
        }
    }
    fn flip(&mut self, right: bool) -> bool {
        let color = self.palettes.unfaded[7];
        match self.screen.data[0] {
            0 => {
                self.screen.data[0] = if right { 6 } else { 2 };
            }
            1 => {
                self.graphics.free_page_turn();
                return true;
            }
            2 => {
                self.fade(0x7fff, 0, 16, color);
                self.screen.data[0] = 3;
            }
            3 => {
                self.clear_flip();
                for bg in [1, 2, 3] {
                    self.graphics.copy_bg(bg);
                }
                self.screen.data[0] = 4;
            }
            4 => {
                self.fade(0x7fff, 0, 0, color);
                self.create_page();
                self.graphics.capture_page_turn();
                self.clear_flip();
                self.screen.data = [5, 0];
                self.se(107);
            }
            5 => {
                if self.screen.data[1] < 10 {
                    self.graphics.turn_page(self.screen.data[1]);
                    self.screen.data[1] += 1;
                } else {
                    self.screen.data[0] = 1;
                }
            }
            6 => {
                self.graphics.capture_page_turn();
                self.screen.data = [7, 9];
                self.se(107);
            }
            7 => {
                if self.screen.data[1] != 0 {
                    self.graphics.turn_page(self.screen.data[1]);
                    self.screen.data[1] -= 1;
                } else {
                    self.graphics.turn_page(self.screen.data[0]);
                    self.fade(0x7fff, 16, 16, color);
                    self.screen.data[0] = 8;
                }
            }
            8 => {
                self.palettes.disabled = true;
                self.create_page();
                for bg in [1, 2, 3] {
                    self.graphics.copy_bg(bg);
                }
                self.screen.data[0] = 9;
            }
            9 => {
                self.palettes.disabled = false;
                self.fade(0x7fff, 16, 0, color);
                self.screen.data[0] = 1;
            }
            _ => {}
        }
        false
    }
    fn clear_flip(&mut self) {
        self.graphics.fill_bg(3, 12, 0, 0, 30, 20, None);
        for bg in [2, 1] {
            self.graphics.fill_bg(bg, 0, 0, 0, 32, 20, None);
        }
    }
    fn area(&mut self) {
        self.screen.area_markers_task_id = self.alloc_task();
        self.graphics
            .draw_area_page(&mut self.screen, &self.snapshot);
    }
    fn destroy_area(&mut self) {
        self.graphics.destroy_area_resources(&mut self.screen);
        self.free_task(self.screen.area_markers_task_id);
    }
    fn mon(&mut self, input: &InputState) {
        match self.screen.state {
            0 => {
                self.hide_body();
                self.screen.state = 2;
            }
            1 => {
                self.graphics.hide_bg(2);
                self.graphics.hide_bg(1);
                self.set_main(MainTask::Numerical);
            }
            2 => {
                self.screen.num_mons_on_page = 1;
                self.graphics
                    .draw_mon_page(&mut self.screen, &self.snapshot);
                self.screen.state = 3;
            }
            3 => {
                self.copy_all();
                self.cry();
                self.screen.state = 4;
            }
            4 => {
                self.white(16, 0);
                for bg in [3, 2, 1] {
                    self.graphics.show_bg(bg);
                }
                self.screen.state = 5;
            }
            5 => {
                if input.is_just_pressed(GbButton::A) {
                    self.graphics.remove_dex_windows(&mut self.screen);
                    self.clear_body(1);
                    self.graphics.copy_bg(1);
                    self.screen.state = 7;
                } else if input.is_just_pressed(GbButton::B) {
                    self.graphics.remove_dex_windows(&mut self.screen);
                    self.white(0, 16);
                    self.screen.state = 1;
                } else if (input.is_just_pressed(GbButton::Up) && self.scroll_mon(true))
                    || (input.is_just_pressed(GbButton::Down) && self.scroll_mon(false))
                {
                    self.graphics.remove_dex_windows(&mut self.screen);
                    self.white(0, 16);
                    self.screen.state = 6;
                } else {
                    self.start_cry(input);
                }
            }
            6 => {
                self.graphics.hide_bg(2);
                self.graphics.hide_bg(1);
                self.screen.dex_species = self.screen.characteristic_menu_input as u16;
                self.screen.state = 2;
            }
            7 => {
                self.area();
                self.screen.state = 8;
            }
            8 => {
                self.copy_all();
                self.screen.state = 9;
            }
            9 => {
                if input.is_just_pressed(GbButton::A) {
                    self.white(0, 16);
                    self.screen.state = 12;
                } else if input.is_just_pressed(GbButton::B) {
                    for bg in [2, 1, 0] {
                        self.clear_body(bg);
                        self.graphics.copy_bg(bg);
                    }
                    self.screen.state = 10;
                } else {
                    self.start_cry(input);
                }
            }
            10 => {
                self.destroy_area();
                self.screen.state = 11;
            }
            11 => {
                self.graphics
                    .draw_mon_page(&mut self.screen, &self.snapshot);
                self.copy_all();
                self.screen.state = 5;
            }
            12 => {
                self.destroy_area();
                self.clear_body(0);
                self.graphics.copy_bg(0);
                self.screen.state = 1;
            }
            _ => {}
        }
    }
    fn scroll_mon(&mut self, up: bool) -> bool {
        let (top, row) = self.order_cursor();
        let mut selected = i32::from(top + row);
        loop {
            selected += if up { -1 } else { 1 };
            if selected < 0 || selected >= i32::from(self.screen.ordered_dex_count) {
                return false;
            }
            if self.screen.list_items[selected as usize].seen {
                break;
            }
        }
        self.screen.characteristic_menu_input = self.screen.list_items[selected as usize].packed();
        let selected = selected as u16;
        let count = self.screen.ordered_dex_count;
        let (top, row) = if count <= 9 || selected < 4 {
            (0, selected)
        } else if selected >= count - 4 {
            (count - 9, selected + 9 - count)
        } else {
            (selected - 4, 4)
        };
        self.set_order_cursor(top, row);
        true
    }
    fn rept(&self, button: GbButton) -> bool {
        self.repeated & button.bit_mask() != 0
    }
    fn process_list(&mut self, input: &InputState, top_menu: bool) -> i32 {
        let items: Vec<i32> = if top_menu {
            data::toc(self.snapshot.national)
                .iter()
                .map(|v| v.id)
                .collect()
        } else {
            self.screen
                .list_items
                .iter()
                .map(|v| v.packed() as i32)
                .collect()
        };
        let (mut top, mut row) = if top_menu {
            (
                self.screen.mode_select_cursor_pos,
                self.screen.mode_select_items_above,
            )
        } else {
            self.order_cursor()
        };
        let (result, changed) = list_input(
            &items,
            &mut top,
            &mut row,
            !top_menu,
            input.pressed_mask(),
            self.repeated,
        );
        if changed {
            if top_menu {
                self.screen.mode_select_cursor_pos = top;
                self.screen.mode_select_items_above = row;
                self.graphics
                    .redraw_top_list(&mut self.screen, &self.snapshot);
            } else {
                self.set_order_cursor(top, row);
                self.graphics
                    .redraw_ordered_list(&mut self.screen, &self.snapshot);
            }
            self.se(5);
        }
        result
    }
}

fn list_input(
    items: &[i32],
    top: &mut u16,
    row: &mut u16,
    multiple: bool,
    new: u16,
    repeated: u16,
) -> (i32, bool) {
    if new & 1 != 0 {
        return (
            items.get(usize::from(*top + *row)).copied().unwrap_or(0),
            false,
        );
    }
    if new & 2 != 0 {
        return (-2, false);
    }
    let movement = if repeated & 64 != 0 {
        Some((false, 1))
    } else if repeated & 128 != 0 {
        Some((true, 1))
    } else if multiple && repeated & 32 != 0 {
        Some((false, 9))
    } else if multiple && repeated & 16 != 0 {
        Some((true, 9))
    } else {
        None
    };
    let changed = movement.is_some_and(|(down, count)| list_change(items, top, row, count, down));
    (-1, changed)
}

/// list_menu.c ListMenuUpdateSelectedRowIndexAndScrollOffset and
/// ListMenuChangeSelection: midpoint asymmetry, header skipping and no wrap.
fn list_change(items: &[i32], top: &mut u16, row: &mut u16, count: u8, down: bool) -> bool {
    if items.is_empty() {
        return false;
    }
    let max = items.len().min(9) as u16;
    let mut change = 0;
    for _ in 0..count {
        loop {
            let mut r = *row;
            let t = *top;
            let ret = if !down {
                let newrow = if max == 1 {
                    0
                } else {
                    max - (max / 2 + max % 2) - 1
                };
                if t == 0 {
                    while r != 0 {
                        r -= 1;
                        if items[(t + r) as usize] != -3 {
                            break;
                        }
                    }
                    if r != *row && items[(t + r) as usize] != -3 {
                        *row = r;
                        1
                    } else {
                        0
                    }
                } else {
                    while r > newrow {
                        r -= 1;
                        if items[(t + r) as usize] != -3 {
                            break;
                        }
                    }
                    if r >= newrow && r != *row && items[(t + r) as usize] != -3 {
                        *row = r;
                        1
                    } else {
                        *row = newrow;
                        *top = t - 1;
                        2
                    }
                }
            } else {
                let newrow = if max == 1 { 0 } else { max / 2 + max % 2 };
                if t == items.len() as u16 - max {
                    while r < max - 1 {
                        r += 1;
                        if items[(t + r) as usize] != -3 {
                            break;
                        }
                    }
                    if r != *row && items[(t + r) as usize] != -3 {
                        *row = r;
                        1
                    } else {
                        0
                    }
                } else {
                    while r < newrow {
                        r += 1;
                        if items[(t + r) as usize] != -3 {
                            break;
                        }
                    }
                    if r <= newrow && r != *row && items[(t + r) as usize] != -3 {
                        *row = r;
                        1
                    } else {
                        *row = newrow;
                        *top = t + 1;
                        2
                    }
                }
            };
            change |= ret;
            if ret != 2 || items[(*top + *row) as usize] != -3 {
                break;
            }
        }
    }
    change != 0
}

#[cfg(test)]
mod original_tests {
    include!("tests/pokedex_screen_controller_original_tests.rs");
}
