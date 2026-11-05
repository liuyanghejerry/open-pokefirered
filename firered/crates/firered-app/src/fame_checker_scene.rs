//! Original Fame Checker main task, native window ownership and sprite assembly.
use crate::{
    fade::{FadeColor, PaletteFade},
    fame_checker_tasks::{Flavor, FlavorEffect, InfoBox, Slide},
    fame_checker_video::{Sprite, Video},
    mail_message::{MailMessage, Sound, TextFlags},
    storage_item_bag::BagPosition,
};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use firered_data::{
    fame_checker_bank::Bank,
    fame_checker_ui as ui,
    field_text_native::{self, Context},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Load(u8),
    WaitFade,
    Top,
    Flavor,
    EnterPick,
    ExitPick,
    SwitchPick,
    StartClose,
    Closing,
    Done,
}
pub(crate) struct Scene {
    video: Video,
    task: Task,
    bank: Bank,
    people: Vec<usize>,
    position: BagPosition,
    flavor: Flavor,
    info: InfoBox,
    info_open: bool,
    in_pick: bool,
    over_cancel: bool,
    portrait_person: usize,
    portrait: Option<Slide>,
    portrait_id: u8,
    ball_id: u8,
    icons: [u8; 6],
    icon_person: usize,
    allocated: [bool; 64],
    sprite_order: [u8; 64],
    panels: bool,
    help_state: u8,
    cursor_destroy_pending: bool,
    arrow_hidden: [bool; 2],
    cursor: Option<u8>,
    cursor_age: u32,
    ball_angle: u8,
    arrows: Option<[u8; 2]>,
    arrow_age: u32,
    blend: [bool; 6],
    icons_visible: bool,
    printer: Option<MailMessage>,
    fade: PaletteFade,
    context: Context,
    text_speed: u8,
    text_flags: TextFlags,
    from_bag: bool,
    sounds: Vec<Sound>,
    pub error: Option<String>,
}
impl Scene {
    pub fn new(
        bank: Bank,
        context: Context,
        text_speed: u8,
        from_bag: bool,
        giovanni_beaten: bool,
        text_flags: TextFlags,
    ) -> Self {
        let mut people = (0..16)
            .map(|i| {
                if giovanni_beaten {
                    if i == 9 {
                        15
                    } else if i > 9 {
                        i - 1
                    } else {
                        i
                    }
                } else {
                    i
                }
            })
            .filter(|&i| bank.pick(i) != 0)
            .collect::<Vec<_>>();
        people.push(255);
        Self {
            video: Video::new(),
            task: Task::Load(0),
            bank,
            people,
            position: BagPosition::default(),
            flavor: Flavor::default(),
            info: InfoBox::default(),
            info_open: false,
            in_pick: false,
            over_cancel: false,
            portrait_person: 0,
            portrait: None,
            portrait_id: 0,
            ball_id: 0,
            icons: [255; 6],
            icon_person: 0,
            allocated: [false; 64],
            sprite_order: std::array::from_fn(|i| i as u8),
            panels: false,
            help_state: 1,
            cursor_destroy_pending: false,
            arrow_hidden: [false; 2],
            cursor: None,
            cursor_age: 0,
            ball_angle: 0,
            arrows: None,
            arrow_age: 0,
            blend: [false; 6],
            icons_visible: true,
            printer: None,
            fade: PaletteFade::begin(0, 16, 16, FadeColor::Black, false),
            context,
            text_speed,
            text_flags,
            from_bag,
            sounds: vec![Sound::Se(199)],
            error: None,
        }
    }
    fn index(&self) -> usize {
        usize::from(self.position.scroll + self.position.row)
    }
    fn person(&self) -> usize {
        self.people[self.index()]
    }
    fn known(&self) -> u8 {
        if self.person() < 16 {
            self.bank.flavors(self.person()) as u8 & 63
        } else {
            0
        }
    }
    fn alloc(&mut self, end: bool) -> u8 {
        let id = if end {
            (0..64).rev().find(|&i| !self.allocated[i])
        } else {
            (0..64).find(|&i| !self.allocated[i])
        }
        .expect("Fame sprite capacity");
        self.allocated[id] = true;
        id as u8
    }
    fn create_arrows(&mut self) {
        if self.people.len() > 5 && self.arrows.is_none() {
            self.arrows = Some([self.alloc(false), self.alloc(false)]);
            self.video.palette[272..288]
                .copy_from_slice(&ui::data().graphics["scroll_arrows"].palette);
            self.arrow_age = 0;
            // AddScrollIndicatorArrowObject starts both sprites invisible.
            self.arrow_hidden = [true; 2];
        }
    }
    fn free_arrows(&mut self) {
        if let Some(ids) = self.arrows.take() {
            for id in ids {
                self.allocated[usize::from(id)] = false;
            }
        }
    }
    fn recreate_icons(&mut self) -> Result<(), String> {
        self.icon_person = self.person();
        for id in self.icons {
            if id != 255 {
                self.allocated[usize::from(id)] = false;
            }
        }
        for slot in 0..6 {
            self.icons[slot] = self.alloc(self.known() & (1 << slot) != 0);
        }
        self.blend = [false; 6];
        self.icons_visible = true;
        self.panels = self.known() != 0;
        self.help(if self.in_pick || !self.panels { 1 } else { 0 })
    }
    fn text(
        &mut self,
        id: usize,
        raw: &[u8],
        x: i32,
        y: i32,
        font: u8,
        colors: [u8; 3],
    ) -> Result<(), String> {
        self.video.text(id, raw, x, y, font, colors)
    }
    fn list(&mut self, active: bool) -> Result<(), String> {
        self.video.fill_window(0, 0);
        for row in 0..self.people.len().min(5) {
            let p = self.people[usize::from(self.position.scroll) + row];
            let selected = row == usize::from(self.position.row);
            let raw = if p == 255 {
                &ui::data().texts["gFameCheckerText_Cancel"]
            } else {
                &ui::data().list_names[p]
            };
            self.text(
                0,
                raw,
                8,
                4 + 14 * row as i32,
                2,
                if selected { [0, 6, 7] } else { [0, 2, 3] },
            )?;
        }
        let arrow = field_text_native::literal("▶")?;
        self.text(
            0,
            &arrow,
            0,
            4 + 14 * i32::from(self.position.row),
            2,
            if active { [0, 2, 3] } else { [0, 1, 2] },
        )?;
        self.video.put_window(0);
        self.video.copy_window(0, true);
        Ok(())
    }
    fn help(&mut self, state: u8) -> Result<(), String> {
        self.help_state = state;
        let name = match state {
            1 => "gFameCheckerText_PickScreenUI",
            2 => "gFameCheckerText_FlavorTextUI",
            _ => "gFameCheckerText_MainScreenUI",
        };
        let raw = &ui::data().texts[name];
        let width = crate::native_menu_text::walk_text(raw, 0, [0, 1, 2], |_, _, _| {})?;
        self.video.fill_window(1, 0);
        self.text(1, raw, 188 - width, 0, 0, [0, 1, 2])?;
        self.video.put_window(1);
        self.video.copy_window(1, true);
        Ok(())
    }
    fn wipe(&mut self) {
        self.video.fill_window(2, 1);
        self.video.copy_window(2, true);
        self.printer = None;
    }
    fn print(&mut self, raw: &[u8]) -> Result<(), String> {
        let raw = field_text_native::expand(raw, &self.context)?;
        self.printer = Some(
            MailMessage::new(raw, 2, self.text_speed).map_err(|e| format!("Fame text {e:?}"))?,
        );
        self.printer.as_mut().unwrap().inherited_flags(self.text_flags, false);
        self.video.fill_window(2, 1);
        self.video.copy_window(2, true);
        Ok(())
    }
    /// Original speed0 AddTextPrinter draws the complete unpaused string
    /// immediately. These two messages have no interactive control codes.
    fn print_now(&mut self, raw: &[u8]) -> Result<(), String> {
        let raw = field_text_native::expand(raw, &self.context)?;
        self.printer = None;
        self.video.fill_window(2, 1);
        self.text(2, &raw, 0, 1, 2, [1, 2, 3])?;
        self.video.put_window(2);
        self.video.copy_window(2, true);
        Ok(())
    }
    fn pick_text(&mut self) -> Result<(), String> {
        if self.bank.pick(self.person()) == 2 {
            self.print(ui::data().pick_text(self.person(), self.known() == 63))
        } else {
            self.wipe();
            Ok(())
        }
    }
    fn open_info(&mut self, slot: u8) -> Result<(), String> {
        self.info.request(true);
        self.info_open = true;
        self.video.fill_window(3, 0);
        let person = self.person();
        for (raw, y) in [
            (ui::data().location(person, usize::from(slot)), 0),
            (ui::data().object_name(person, usize::from(slot)), 10),
        ] {
            let raw = field_text_native::expand(raw, &self.context)?;
            let width = crate::native_menu_text::walk_text(&raw, 0, [0, 2, 3], |_, _, _| {})?;
            self.text(3, &raw, (84 - width) / 2, y, 0, [0, 2, 3])?;
        }
        self.video.put_window(3);
        self.video.copy_window(3, true);
        Ok(())
    }
    fn close_info(&mut self) {
        self.info.request(false);
        self.info_open = false;
    }
    fn exit_pick(&mut self) {
        self.portrait.as_mut().unwrap().exit();
        self.wipe();
        self.task = Task::ExitPick;
        self.over_cancel = false;
    }
    fn move_list(&mut self, keys: u16, repeat: u16) -> Result<(), String> {
        let (_, changed) = self.position.process(
            keys,
            repeat,
            self.people.len() as u16,
            self.people.len().min(5) as u16,
            false,
        );
        if !changed {
            return Ok(());
        }
        self.sounds.push(Sound::Se(5));
        self.flavor.slot = 0;
        self.list(true)?;
        if self.person() == 255 {
            self.print_now(&ui::data().texts["gFameCheckerText_FameCheckerWillBeClosed"])?;
            if self.in_pick {
                self.over_cancel = true;
            } else {
                self.icons_visible = false;
            }
        } else {
            self.recreate_icons()?;
            if self.in_pick {
                if self.over_cancel {
                    self.over_cancel = false;
                    self.pick_text()?;
                } else {
                    self.allocated[usize::from(self.portrait_id)] = false;
                    self.task = Task::SwitchPick;
                }
            } else {
                self.wipe();
            }
        }
        Ok(())
    }
    fn top(&mut self, keys: u16, repeat: u16) -> Result<(), String> {
        if keys & 4 != 0 && !self.in_pick && !self.from_bag {
            self.task = Task::StartClose;
        } else if keys & 8 != 0 {
            if self.in_pick {
                self.exit_pick();
                self.sounds.push(Sound::Se(203));
            } else if self.person() != 255 {
                self.sounds.push(Sound::Se(203));
                self.video.fill_window(3, 0);
                self.video.copy_window(3, true);
                self.video.info_box(2, 4);
                self.video.info_box(1, 5);
                self.help(1)?;
                self.portrait_person = self.person();
                self.load_portrait_palette();
                self.portrait = Some(Slide::entering());
                self.portrait_id = self.alloc(false);
                self.ball_id = self.alloc(false);
                self.ball_angle = 0;
                self.task = Task::EnterPick;
            }
        } else if keys & 1 != 0 {
            if self.person() == 255 {
                self.task = Task::StartClose;
            } else if self.in_pick {
                if !self.printer.as_ref().is_some_and(|p| p.active()) && self.known() == 63 {
                    self.pick_text()?;
                }
            } else if self.known() != 0 {
                self.sounds.push(Sound::Se(5));
                self.cursor = Some(self.alloc(false));
                self.cursor_age = 0;
                self.blend = std::array::from_fn(|i| i != usize::from(self.flavor.slot));
                self.info_open = false;
                self.list(false)?;
                self.help(2)?;
                if self.known() & (1 << self.flavor.slot) != 0 {
                    self.print(ui::data().flavor(self.person(), usize::from(self.flavor.slot)))?;
                    self.open_info(self.flavor.slot)?;
                }
                self.free_arrows();
                self.task = Task::Flavor;
            }
        } else if keys & 2 != 0 {
            if self.in_pick {
                self.exit_pick();
            } else {
                self.task = Task::StartClose;
            }
        } else {
            self.move_list(keys, repeat)?;
        }
        Ok(())
    }
    fn flavor_input(&mut self, keys: u16) -> Result<(), String> {
        let effects = self.flavor.input(
            keys,
            self.printer.as_ref().is_some_and(|p| p.active()),
            self.known(),
            self.info_open,
        );
        for effect in effects {
            match effect {
                FlavorEffect::Print(s) => {
                    self.print(ui::data().flavor(self.person(), usize::from(s)))?
                }
                FlavorEffect::Sound(s) => self.sounds.push(Sound::Se(s)),
                FlavorEffect::SetAllIconsNormal => self.blend = [false; 6],
                FlavorEffect::SetAllIconsBlend => self.blend = [true; 6],
                FlavorEffect::WipeMessage | FlavorEffect::ClearMessage => self.wipe(),
                FlavorEffect::DestroyCursor => self.cursor_destroy_pending = true,
                FlavorEffect::CloseInfo => self.close_info(),
                FlavorEffect::ListCursorActive => self.list(true)?,
                FlavorEffect::HelpMain => self.help(0)?,
                FlavorEffect::ReturnTop => self.task = Task::Top,
                FlavorEffect::SelectIcon(s) => self.blend[usize::from(s)] = false,
                FlavorEffect::OpenInfo(s) => self.open_info(s)?,
                FlavorEffect::CreateArrows => self.create_arrows(),
                FlavorEffect::EmptyText => {
                    self.print_now(&ui::data().texts["gFameCheckerText_ClearTextbox"])?
                }
                FlavorEffect::MoveCursor(..) => (),
            }
        }
        Ok(())
    }
    fn graphics(name: &str, w: usize, h: usize, base: usize) -> Vec<u8> {
        let raw = &ui::data().graphics[name].tiles;
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let at = base * 32 + ((y / 8) * (w / 8) + x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
                (raw.get(at).copied().unwrap_or(0) >> ((x % 2) * 4)) & 15
            })
            .collect()
    }
    fn build_sprites(&mut self) {
        self.video.sprites.clear();
        let data = ui::data();
        {
            for slot in 0..6 {
                let x = 114 + 47 * (slot % 3) as i16;
                let y = 27 * (slot / 3) as i16;
                let known = self.bank.flavors(self.icon_person) & (1 << slot) != 0;
                let (w, h, pixels, pal) = if known {
                    let n = data.npc(self.icon_person, slot);
                    (n.width, n.height, n.pixels.clone(), n.palette_slot)
                } else {
                    (16, 32, Self::graphics("question_mark", 16, 32, 0), 2)
                };
                self.video.sprites.push(Sprite {
                    oam: self.icons[slot],
                    subpriority: if known { 0 } else { 8 },
                    invisible: !self.icons_visible,
                    x: x - w as i16 / 2,
                    y: if known {
                        47 + y - h as i16
                    } else {
                        31 + y - 16
                    },
                    width: w,
                    height: h,
                    pixels,
                    palette: pal,
                    priority: 2,
                    blend: known && self.blend[slot],
                    affine: None,
                });
            }
        }
        if let Some(ids) = self.arrows {
            for (direction, id) in ids.into_iter().enumerate() {
                {
                    let phase = (self.arrow_age.saturating_sub(1) * 8) as u8;
                    let phase = if direction == 0 {
                        phase
                    } else {
                        0u8.wrapping_sub(phase)
                    };
                    let dy = firered_data::trig::sine_table()[usize::from(phase)] * 2 / 256;
                    let mut pixels = Self::graphics("scroll_arrows", 16, 16, 4);
                    if direction == 1 {
                        let old = pixels.clone();
                        for y in 0..16 {
                            pixels[y * 16..y * 16 + 16]
                                .copy_from_slice(&old[(15 - y) * 16..(16 - y) * 16]);
                        }
                    }
                    self.video.sprites.push(Sprite {
                        oam: id,
                        subpriority: 0,
                        invisible: self.arrow_hidden[direction],
                        x: 32,
                        y: if direction == 0 { 18 + dy } else { 92 + dy },
                        width: 16,
                        height: 16,
                        pixels,
                        palette: 1,
                        priority: 0,
                        blend: false,
                        affine: None,
                    });
                }
            }
            self.arrow_age += 1;
        }
        if let Some(id) = self.cursor {
            self.video.sprites.push(Sprite {
                oam: id,
                subpriority: 0,
                invisible: false,
                x: 114 + 47 * i16::from(self.flavor.slot % 3) - 16,
                y: 34 + 27 * i16::from(self.flavor.slot / 3) - 16,
                width: 32,
                height: 32,
                pixels: Self::graphics(
                    "cursor",
                    32,
                    32,
                    if self.cursor_age % 30 < 15 { 0 } else { 16 },
                ),
                palette: 7,
                priority: 2,
                blend: false,
                affine: None,
            });
            self.cursor_age += 1;
        }
        if let Some(slide) = self.portrait {
            let name = &data.portraits[self.portrait_person];
            if self.task != Task::SwitchPick {
                self.video.sprites.push(Sprite {
                    oam: self.portrait_id,
                    subpriority: 0,
                    invisible: self.over_cancel,
                    x: 116 + slide.x,
                    y: 34,
                    width: 64,
                    height: 64,
                    pixels: Self::graphics(name, 64, 64, 0),
                    palette: 6,
                    priority: 0,
                    blend: false,
                    affine: None,
                });
            }
            // BeginAffineAnim applies the first relative rotation immediately.
            self.ball_angle = self.ball_angle.wrapping_add(4);
            let table = firered_data::trig::sine_table();
            let sin = table[usize::from(self.ball_angle)];
            let cos = table[usize::from(self.ball_angle.wrapping_add(64))];
            self.video.sprites.push(Sprite {
                oam: self.ball_id,
                subpriority: 0,
                invisible: false,
                x: 210 + slide.x,
                y: 50,
                width: 32,
                height: 32,
                pixels: Self::graphics("spinning_pokeball", 32, 32, 0),
                palette: 8,
                priority: 0,
                blend: false,
                affine: Some([cos, -sin, sin, cos]),
            });
        }
        // BuildSpritePriorities + SortSprites: persistent stable priority,
        // subpriority, then descending signed OAM y; IDs are not OAM ranks.
        Self::sort_sprites(&mut self.sprite_order, &mut self.video.sprites);
    }
    fn load_portrait_palette(&mut self) {
        let data = ui::data();
        let name = if self.bank.pick(self.portrait_person) == 1 {
            "silhouette"
        } else {
            &data.portraits[self.portrait_person]
        };
        self.video.palette[352..368].copy_from_slice(&data.graphics[name].palette);
    }
    fn sort_sprites(order: &mut [u8; 64], sprites: &mut [Sprite]) {
        let mut priorities = [(0x3ffu16, -96i16); 64];
        for sprite in sprites.iter() {
            let y = (sprite.y as u8) as i16;
            priorities[usize::from(sprite.oam)] = (
                u16::from(sprite.priority) * 256 + u16::from(sprite.subpriority),
                if y >= 160 { y - 256 } else { y },
            );
        }
        order.sort_by_key(|id| {
            let (p, y) = priorities[usize::from(*id)];
            (p, -y)
        });
        for sprite in sprites {
            sprite.oam = order.iter().position(|id| *id == sprite.oam).unwrap() as u8;
        }
    }
    pub fn vblank(&mut self, callback_enabled: bool) {
        if callback_enabled && self.video.vblank_enabled {
            if let Some(p) = &mut self.printer {
                p.vblank();
            }
            self.video
                .scene_vblank(self.fade.bg_coeff(), self.fade.obj_coeff());
        }
        self.video.global_vblank();
    }
    pub fn help_effect(
        &mut self,
        effect: crate::help_system::Effect,
        renderer: &crate::help_render::HelpRender,
    ) {
        self.video.help_effect(effect, renderer);
    }
    pub fn help_commit(&mut self, renderer: &crate::help_render::HelpRender) {
        self.video.help_commit(renderer);
    }
    #[cfg(test)]
    fn frame_with_vblank(
        &mut self,
        input: &InputState,
        repeated: u16,
        se_playing: bool,
    ) -> Result<bool, String> {
        self.vblank(true);
        self.frame(input, repeated, se_playing)
    }
    /// CB2 only. The outer interrupt owner publishes video before HELP runs.
    pub fn frame(
        &mut self,
        input: &InputState,
        repeated: u16,
        se_playing: bool,
    ) -> Result<bool, String> {
        if let Task::Load(state) = self.task {
            match state {
                0 => self.video.clear_video(),
                1 => self.video.init_object_palettes(),
                2 => self.video.init_backgrounds(),
                3 => self.video.load_backgrounds(),
                4 if self.video.background_busy() => return Ok(true),
                4 => self.video.show_backgrounds(),
                5 => {
                    self.video.setup_windows();
                    self.list(true)?;
                }
                6 => {
                    self.video.load_ui_sprite_palettes();
                    self.recreate_icons()?;
                    self.wipe();
                    self.fade = PaletteFade::begin(0, 16, 0, FadeColor::Black, false);
                    self.video
                        .transfer_palette(self.fade.bg_coeff(), self.fade.obj_coeff());
                }
                7 => {
                    self.video.vblank_enabled = true;
                    self.video.turn_on_display();
                    self.create_arrows();
                    self.video.info_box(1, 4);
                    self.task = Task::WaitFade;
                    return Ok(true);
                }
                _ => (),
            }
            self.task = Task::Load(state + 1);
            return Ok(true);
        }
        // Existing priority0 arrow tasks run before the priority8 main task.
        // A pair created by the main task cannot run until the next callback.
        if self.arrows.is_some() {
            self.arrow_hidden = [
                self.position.scroll == 0,
                usize::from(self.position.scroll) == self.people.len() - 5,
            ];
        }
        let keys = input.pressed_mask();
        if self.task == Task::Flavor || (self.task == Task::Top && !self.info.active) {
            if let Some(p) = &mut self.printer {
                let copies_before = p.copy_count();
                p.run(input, se_playing)
                    .map_err(|e| format!("Fame printer {e:?}"))?;
                // RunTextPrinters edits the live CPU window before this task
                // handles replacement/clear input. VBlank only transfers it.
                self.video
                    .message(p.cpu_window(), p.copy_count() - copies_before);
                self.sounds.extend(p.take_sounds());
            }
        }
        match self.task {
            Task::WaitFade => {
                if !self.fade.active() {
                    self.task = Task::Top;
                }
            }
            Task::Top => {
                if !self.info.active {
                    self.top(keys, repeated)?;
                }
            }
            Task::Flavor => self.flavor_input(keys)?,
            Task::EnterPick => {
                if self.portrait.unwrap().state == 0 {
                    self.pick_text()?;
                    self.in_pick = true;
                    self.task = Task::Top;
                } else {
                    self.video.bg1_x = self.video.bg1_x.wrapping_add(10);
                }
            }
            Task::ExitPick => {
                self.video.bg1_x = self.video.bg1_x.saturating_sub(10);
                if self.portrait.unwrap().state == 0 {
                    if self.panels {
                        self.help(0)?;
                    }
                    self.video.info_box(1, 4);
                    self.video.info_box(2, 2);
                    self.in_pick = false;
                    self.allocated[usize::from(self.portrait_id)] = false;
                    self.allocated[usize::from(self.ball_id)] = false;
                    self.portrait = None;
                    self.task = Task::Top;
                }
            }
            Task::SwitchPick => {
                self.portrait_id = self.alloc(false);
                self.portrait_person = self.person();
                self.load_portrait_palette();
                self.pick_text()?;
                self.task = Task::Top;
            }
            Task::StartClose => {
                self.sounds.push(Sound::Se(199));
                self.fade = PaletteFade::begin(0, 0, 16, FadeColor::Black, false);
                self.task = Task::Closing;
            }
            Task::Closing => {
                if !self.fade.active() {
                    self.free_arrows();
                    self.portrait = None;
                    self.cursor = None;
                    self.icons = [255; 6];
                    self.allocated.fill(false);
                    self.printer = None;
                    self.video.destroy_scene_resources();
                    self.task = Task::Done;
                    return Ok(false);
                }
            }
            Task::Done => return Ok(false),
            Task::Load(_) => unreachable!(),
        }
        if let Some(state) = self.info.step() {
            self.video.info_box(1, state);
        }
        if self.cursor_destroy_pending {
            if let Some(id) = self.cursor.take() {
                self.allocated[usize::from(id)] = false;
            }
            self.cursor_destroy_pending = false;
        }
        if let Some(slide) = &mut self.portrait {
            slide.animate();
        }
        self.build_sprites();
        self.fade.tick();
        Ok(true)
    }
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        self.video.draw(fb);
    }
    pub fn from_bag(&self) -> bool {
        self.from_bag
    }
    pub(super) fn into_exit_video(self) -> Box<Video> {
        debug_assert_eq!(self.task, Task::Done);
        Box::new(self.video)
    }
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"task":format!("{:?}",self.task),"person":self.person(),"list":self.people,"row":self.position.row,"scroll":self.position.scroll,"slot":self.flavor.slot,"pick":self.in_pick,"info_open":self.info_open,"info_active":self.info.active,"bg1_x":self.video.bg1_x,"video":self.video.debug(),"printer":self.printer.as_ref().map(MailMessage::debug_snapshot),"text_flags":{"can_ab_speed_up":self.text_flags.can_ab_speed_up,"auto_scroll":self.text_flags.auto_scroll},"error":self.error})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_renderer::input::GbButton;
    fn scene(from_bag: bool) -> Scene {
        let mut bank = Bank::default();
        let mut page = 0;
        bank.grant(0, &mut page);
        for i in 1..7 {
            bank.update_pick(i, 2);
        }
        Scene::new(
            bank,
            Context {
                player: field_text_native::literal("RED").unwrap(),
                rival: field_text_native::literal("BLUE").unwrap(),
                strings: [vec![255], vec![255], vec![255]],
                female: false,
            },
            2,
            from_bag,
            false,
            TextFlags { can_ab_speed_up: true, auto_scroll: false },
        )
    }
    fn tick(s: &mut Scene) {
        assert!(s.frame_with_vblank(&InputState::new(), 0, false).unwrap());
    }
    fn ready(s: &mut Scene) {
        for _ in 0..300 {
            if s.task == Task::Top && !s.info.active {
                return;
            }
            tick(s);
        }
        panic!("not ready: {}", s.debug());
    }
    fn key(s: &mut Scene, b: GbButton) {
        let mut input = InputState::new();
        input.press(b);
        assert!(s.frame_with_vblank(&input, b.bit_mask(), false).unwrap());
    }
    fn capture(s: &mut Scene, name: &str) {
        tick(s);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            dotzuki_engine::render::Rgba::BLACK,
        );
        s.draw(&mut fb);
        if let Ok(dir) = std::env::var("FIRERED_FAME_SCENE_FIXTURE") {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{name}.rgba")),
                fb.data,
            )
            .unwrap();
        }
    }
    #[test]
    fn fame_scene_original_modes_and_publication_compose_without_legacy_text() {
        let mut s = scene(true);
        ready(&mut s);
        capture(&mut s, "top");
        assert!(s.arrows.is_some());
        key(&mut s, GbButton::A);
        assert_eq!(s.task, Task::Flavor);
        assert!(s.cursor.is_some());
        assert!(s.arrows.is_none());
        for _ in 0..120 {
            tick(&mut s);
        }
        capture(&mut s, "flavor");
        assert!(s.info_open);
        key(&mut s, GbButton::Right);
        assert_eq!(s.flavor.slot, 1);
        assert!(!s.info_open);
        key(&mut s, GbButton::B);
        ready(&mut s);
        assert!(s.cursor.is_none());
        assert!(s.arrows.is_some());
        key(&mut s, GbButton::Start);
        ready(&mut s);
        assert!(s.in_pick);
        assert_eq!(s.video.bg1_x, 240);
        capture(&mut s, "pick");
        key(&mut s, GbButton::Down);
        assert_eq!(s.task, Task::SwitchPick);
        tick(&mut s);
        assert_eq!(s.portrait_person, 1);
        key(&mut s, GbButton::B);
        ready(&mut s);
        assert!(!s.in_pick);
        assert_eq!(s.video.bg1_x, 0);
        key(&mut s, GbButton::B);
        let mut closed = false;
        for _ in 0..100 {
            if !s.frame_with_vblank(&InputState::new(), 0, false).unwrap() {
                closed = true;
                break;
            }
        }
        assert!(closed);
    }
    #[test]
    fn fame_scene_registered_select_closes_but_bag_select_does_not() {
        for from_bag in [false, true] {
            let mut s = scene(from_bag);
            ready(&mut s);
            key(&mut s, GbButton::Select);
            assert_eq!(
                s.task,
                if from_bag {
                    Task::Top
                } else {
                    Task::StartClose
                }
            );
        }
    }
    #[test]
    fn fame_scene_list_uses_native_scroll_and_giovanni_order() {
        let mut s = scene(true);
        ready(&mut s);
        for _ in 0..5 {
            key(&mut s, GbButton::Down);
        }
        assert_eq!(s.index(), 5);
        assert_eq!((s.position.scroll, s.position.row), (2, 3));
        for _ in 0..10 {
            key(&mut s, GbButton::Down);
        }
        assert_eq!(s.person(), 255);
        key(&mut s, GbButton::Start);
        assert_eq!(s.task, Task::Top, "START over CANCEL cannot enter PICK");
        let bank = Bank([2; 16]);
        let s = Scene::new(bank, s.context, 2, true, true, s.text_flags);
        assert_eq!(&s.people[9..], &[15, 9, 10, 11, 12, 13, 14, 255]);
    }
}

#[cfg(test)]
#[path = "fame_checker_scene_controller_tests.rs"]
mod controller_tests;

#[cfg(test)]
#[path = "fame_checker_scene_loader_tests.rs"]
mod loader_tests;

#[cfg(test)]
#[path = "fame_checker_scene_exit_tests.rs"]
mod exit_tests;

#[cfg(test)]
#[path = "fame_checker_scene_printer_tests.rs"]
mod printer_tests;
