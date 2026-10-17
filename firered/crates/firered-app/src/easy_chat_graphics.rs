//! Original Easy Chat window, frame, ring-list and OBJ services. CPU work is
//! queued explicitly; only a real outer VBlank publishes DMA/GPU/OAM/palette.
use super::owner::{Effect, Query, WidthText};
use super::{ec, native, native_text, EasyChat};
use crate::mail_read_render::{print, string_width, FontError};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{object_animation::ObjectAnimation, TextWindow};
macro_rules! asset {
    ($n:literal) => {
        include_bytes!(concat!("../../../assets/easy_chat_owner/", $n)) as &'static [u8]
    };
}
const FRAME: &[u8] = asset!("frame.4bpp");
const BACK: &[u8] = asset!("window.4bpp");
const BACK_MAP: &[u8] = asset!("window.map");
macro_rules! user {
    ($n:literal) => {
        (
            include_bytes!(concat!(
                "../../../assets/mailbox_native/userframe-",
                $n,
                ".4bpp"
            )) as &'static [u8],
            include_bytes!(concat!(
                "../../../assets/mailbox_native/userframe-",
                $n,
                ".gbapal"
            )) as &'static [u8],
        )
    };
}
const USERS: [(&[u8], &[u8]); 10] = [
    user!("0"),
    user!("1"),
    user!("2"),
    user!("3"),
    user!("4"),
    user!("5"),
    user!("6"),
    user!("7"),
    user!("8"),
    user!("9"),
];
#[derive(Clone)]
pub(super) struct Window {
    pub pixels: TextWindow,
    pub shown: bool,
    pub left: i32,
    pub top: i32,
    pub palette: usize,
}
impl Window {
    fn new(w: usize, h: usize, x: i32, y: i32, palette: usize) -> Self {
        Self {
            pixels: TextWindow::new(w, h, 0),
            shown: false,
            left: x,
            top: y,
            palette,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Dest,
    RectRight,
    RectLeft,
    Word,
    Help,
    Mode,
    Up,
    Down,
    Start,
    Select,
}
#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub role: Role,
    pub x: i16,
    pub y: i16,
    pub x2: i16,
    pub y2: i16,
    pub data: [i16; 8],
    pub anim: ObjectAnimation,
    pub hidden: bool,
    pub hflip: bool,
    pub vflip: bool,
    pub priority: u8,
}
impl Sprite {
    fn program(&self) -> Vec<[i16; 2]> {
        match self.role {
            Role::RectRight | Role::RectLeft => {
                vec![[i16::from(self.anim.number) * 32, 0], [-1, 0]]
            }
            Role::Mode => match self.anim.number {
                1 => vec![[64, 4], [32, 4], [-1, 0]],
                2 => vec![[64, 4], [0, 4], [-1, 0]],
                3 => vec![[64, 4], [96, 0], [-1, 0]],
                4 => vec![[64, 4], [-1, 0]],
                _ => vec![[96, 0], [-1, 0]],
            },
            Role::Select => vec![[4, 0], [-1, 0]],
            _ => vec![[0, 0], [-1, 0]],
        }
    }
    fn geometry(&self) -> (usize, usize, &'static [u8], usize) {
        match self.role {
            Role::Dest | Role::Word => (8, 8, asset!("triangle_cursor.4bpp"), 256),
            Role::RectLeft | Role::RectRight => (64, 32, asset!("rectangle_cursor.4bpp"), 272),
            Role::Mode => (64, 32, asset!("mode.4bpp"), 288),
            Role::Help => (64, 64, asset!("button_window.4bpp"), 288),
            Role::Up | Role::Down => (16, 16, asset!("scroll_indicator.4bpp"), 256),
            Role::Start | Role::Select => (32, 8, asset!("start_select_buttons.4bpp"), 288),
        }
    }
}
#[derive(Clone)]
pub(super) struct Video {
    pub windows: Vec<Window>,
    pub frame: [u16; 1024],
    pub background: [u16; 1024],
    pub show: [bool; 4],
    pub clip: (u8, u8, u8, u8),
    pub scroll: i32,
    pub message_border: bool,
    pub yesno_border: bool,
    pub frame_type: u8,
}
impl Video {
    fn new() -> Self {
        Self {
            windows: vec![
                Window::new(128, 16, 56, 0, 160),
                Window::new(176, 32, 32, 120, 240),
                Window::new(224, 256, 8, 0, 48),
                Window::new(192, 80, 24, 0, 176),
                Window::new(192, 16, 32, 88, 176),
                Window::new(40, 32, 176, 72, 240),
            ],
            frame: [0; 1024],
            background: [0; 1024],
            show: [false; 4],
            clip: (0, 0, 0, 0),
            scroll: 0,
            message_border: false,
            yesno_border: false,
            frame_type: 0,
        }
    }
}
pub(super) struct Graphics {
    pub cpu: Video,
    pub queued: Video,
    pub visible: Video,
    pub sprites: Vec<Option<Sprite>>,
    pub oam_queued: Vec<Option<Sprite>>,
    pub oam_visible: Vec<Option<Sprite>>,
    pub palette: [u16; 512],
    pub faded: [u16; 512],
    pub palette_visible: [u16; 512],
    pub fade: Option<crate::fade::PaletteFade>,
    pub dma_pending: bool,
    pub gpu_pending: bool,
    pub frame_index: u8,
    pub frame_target: u8,
    pub frame_delta: i8,
    pub scroll_row: i16,
    pub scroll_target: i32,
    pub scroll_delta: i32,
    pub mode_state: u8,
    pub error: Option<FontError>,
    pub copies: u64,
    pub vblanks: u64,
    pub initialized: bool,
}
impl Default for Graphics {
    fn default() -> Self {
        Self::new()
    }
}
impl Graphics {
    pub fn new() -> Self {
        Self {
            cpu: Video::new(),
            queued: Video::new(),
            visible: Video::new(),
            sprites: vec![None; 64],
            oam_queued: vec![None; 64],
            oam_visible: vec![None; 64],
            palette: [0; 512],
            faded: [0; 512],
            palette_visible: [0; 512],
            fade: None,
            dma_pending: false,
            gpu_pending: false,
            frame_index: 0,
            frame_target: 0,
            frame_delta: 0,
            scroll_row: 0,
            scroll_target: 0,
            scroll_delta: 0,
            mode_state: 0,
            error: None,
            copies: 0,
            vblanks: 0,
            initialized: false,
        }
    }
    fn load_pal(&mut self, raw: &[u8], at: usize) {
        for (i, b) in raw.chunks_exact(2).enumerate() {
            self.palette[at + i] = u16::from_le_bytes([b[0], b[1]]);
            self.faded[at + i] = self.palette[at + i];
        }
    }
    fn blend(&mut self, start: usize, end: usize, coefficient: u8, color: u16) {
        for i in start..end {
            let raw = self.palette[i];
            let mut out = 0;
            for shift in [0, 5, 10] {
                let v = i32::from((raw >> shift) & 31);
                let t = i32::from((color >> shift) & 31);
                out |= ((v + (((t - v) * i32::from(coefficient)) >> 4)) as u16) << shift;
            }
            self.faded[i] = out;
        }
    }
    fn queue_window(&mut self, id: usize) {
        self.queued.windows[id] = self.cpu.windows[id].clone();
        self.dma_pending = true;
        self.copies += 1;
    }
    fn queue_frame(&mut self) {
        self.queued.frame = self.cpu.frame;
        self.dma_pending = true;
        self.copies += 1;
    }
    fn text(&mut self, id: usize, raw: &[u8], x: u8, y: u8, colors: [u8; 3]) {
        if let Err(e) = print(&mut self.cpu.windows[id].pixels, raw, x, y, colors) {
            self.error = Some(e);
        }
    }
    pub fn redraw_yesno(&mut self, yes: bool) {
        self.cpu.windows[5].pixels.fill(1);
        self.cpu.windows[5].shown = true;
        self.cpu.yesno_border = true;
        self.queued.yesno_border = true;
        self.text(5, native_text("gText_YesNo"), 8, 2, [1, 2, 3]);
        self.text(5, &[0xef, 255], 0, if yes { 2 } else { 16 }, [1, 2, 3]);
        self.queue_window(5);
    }
    pub fn destroy_yesno(&mut self) {
        self.cpu.windows[5].shown = false;
        self.queued.windows[5].shown = false;
        self.cpu.yesno_border = false;
        self.queued.yesno_border = false;
        self.dma_pending = true;
    }
    fn sprite(&self, role: Role) -> Option<&Sprite> {
        self.sprites.iter().flatten().find(|s| s.role == role)
    }
    fn sprite_mut(&mut self, role: Role) -> Option<&mut Sprite> {
        self.sprites.iter_mut().flatten().find(|s| s.role == role)
    }
    fn create(&mut self, role: Role, x: i16, y: i16, priority: u8) {
        if let Some(slot) = self.sprites.iter_mut().find(|s| s.is_none()) {
            let mut anim = ObjectAnimation::default();
            anim.start(0);
            *slot = Some(Sprite {
                role,
                x,
                y,
                x2: 0,
                y2: 0,
                data: [0; 8],
                anim,
                hidden: false,
                hflip: false,
                vflip: false,
                priority,
            });
        }
    }
    fn destroy(&mut self, role: Role) {
        if let Some(s) = self
            .sprites
            .iter_mut()
            .find(|s| s.as_ref().is_some_and(|s| s.role == role))
        {
            *s = None;
        }
    }
    fn hidden(&mut self, roles: &[Role], hide: bool) {
        for &r in roles {
            if let Some(s) = self.sprite_mut(r) {
                s.hidden = hide;
            }
        }
    }
    fn mode_start(&mut self, anim: u8) {
        if let Some(s) = self.sprite_mut(Role::Mode) {
            s.anim.start(anim);
        }
    }
    fn mode_busy(&self) -> bool {
        self.sprite(Role::Mode).is_some_and(|s| !s.anim.ended)
    }
    fn arrows(&mut self, chat: &EasyChat, buttons: bool) {
        let (up_visible, down_visible) = match chat.native_state() {
            2 if !chat.alpha_mode => (
                chat.group_rows_above != 0,
                chat.group_rows_above + 4 <= chat.groups.len().saturating_sub(1) / 2,
            ),
            3 => (
                chat.word_rows_above != 0,
                chat.word_rows_above + 4 <= chat.word_ids.len().saturating_sub(1) / 2,
            ),
            _ => (false, false),
        };
        let (up, down) = if buttons {
            (Role::Start, Role::Select)
        } else {
            (Role::Up, Role::Down)
        };
        self.hidden(&[up], !up_visible);
        self.hidden(&[down], !down_visible);
    }
    fn move_group(&mut self, chat: &EasyChat) {
        let (x, y, anim) = if chat.group_col < 0 {
            (216, 112 + chat.group_row * 16, 1)
        } else if chat.alpha_mode {
            let offsets = [0, 12, 24, 56, 68, 80, 92];
            if chat.group_col == 6 && chat.group_row == 0 {
                (157, 96, 2)
            } else {
                (
                    32 + offsets[chat.group_col.clamp(0, 6) as usize],
                    96 + chat.group_row * 16,
                    3,
                )
            }
        } else {
            (58 + chat.group_col * 84, 96 + chat.group_row * 16, 0)
        };
        for r in [Role::RectRight, Role::RectLeft] {
            if let Some(s) = self.sprite_mut(r) {
                s.x = x as i16;
                s.y = y as i16;
                s.anim.start(anim);
            }
        }
    }
    fn move_word(&mut self, chat: &EasyChat) {
        if let Some(s) = self.sprite_mut(Role::Word) {
            s.x = (chat.word_col * 13 + 3) as i16 * 8 + 4;
            s.y = (chat.word_row * 2 + 12) as i16 * 8 + 1;
            s.x2 = 0;
            s.data[0] = 0;
        }
    }
    fn animate(&mut self) {
        for s in self.sprites.iter_mut().flatten() {
            if s.role == Role::Word || s.role == Role::Dest && s.data[1] != 0 {
                s.data[0] += 1;
                if s.data[0] > 2 {
                    s.data[0] = 0;
                    s.x2 += 1;
                    if s.x2 > 0 {
                        s.x2 = -6;
                    }
                }
            }
            let p = s.program();
            if let Err(_) = s.anim.advance(&p, false) {
                self.error = Some(FontError::UnsupportedCode(0));
            }
        }
    }
    fn field_frame(&mut self, chat: &EasyChat) {
        self.cpu.frame.fill(0);
        let (l, t, w, h) = chat.template.frame();
        let (r, b) = (l + w, t + h);
        if chat.template.info().3 != 2 {
            self.map_row(t - 1, l - 1, r, 0x1001, 0x1002, 0x1003);
        }
        for y in t..b {
            self.map_row(y, l - 1, r, 0x1005, 0x1000, 0x1007);
        }
        if chat.template.info().3 != 2 {
            self.map_row(b, l - 1, r, 0x1009, 0x100a, 0x100b);
        }
    }
    fn map_row(&mut self, y: i32, l: i32, r: i32, a: u16, b: u16, c: u16) {
        if !(0..32).contains(&y) {
            return;
        }
        for x in l..=r {
            if (0..32).contains(&x) {
                self.cpu.frame[(y * 32 + x) as usize] = if x == l {
                    a
                } else if x == r {
                    c
                } else {
                    b
                };
            }
        }
    }
    fn frame_rect(&mut self, left: i32, top: i32, width: i32, height: i32) {
        let (right, bottom) = (left + width - 1, top + height - 1);
        self.map_row(top, left, right, 0x4001, 0x4002, 0x4003);
        for y in top + 1..bottom {
            self.map_row(y, left, right, 0x4005, 0x4000, 0x4007);
        }
        self.map_row(bottom, left, right, 0x4009, 0x400a, 0x400b);
        self.cpu.clip = (
            ((left + 1) * 8) as u8,
            ((top + 1) * 8) as u8,
            ((width - 2) * 8) as u8,
            ((height - 2) * 8) as u8,
        );
        self.gpu_pending = true;
    }
    fn frame_by_index(&mut self, index: u8) {
        for y in 10..20 {
            for x in 0..30 {
                self.cpu.frame[y * 32 + x] = 0;
            }
        }
        let rect = match index {
            0 => None,
            1..=6 => Some((13 - i32::from(index) * 2, 14, i32::from(index) * 4 - 1, 2)),
            7..=10 => Some((1, 20 - i32::from(index), 23, i32::from(index) * 2 - 10)),
            11..=16 => Some((1, 10, i32::from(index) + 13, 10)),
            17 => Some((0, 10, 30, 10)),
            18..=22 => Some((1, i32::from(index) - 8, 23, 46 - i32::from(index) * 2)),
            _ => None,
        };
        if let Some((l, t, w, h)) = rect {
            self.frame_rect(l, t, w, h);
        }
        self.queue_frame();
    }
    fn clear_rows(&mut self, row: usize, count: usize) {
        let y = (row * 16 + 96) & 255;
        let height = count * 16;
        for n in 0..height {
            self.cpu.windows[2]
                .pixels
                .fill_rect(0, ((y + n) & 255) as i32, 224, 1, 1);
        }
    }
    fn word_rows(&mut self, chat: &EasyChat, row: usize, count: usize) {
        let mut y = (row * 16 + 96) & 255;
        for r in row..row + count {
            for c in 0..2 {
                if let Some(id) = chat
                    .word_ids
                    .get(r * 2 + c)
                    .filter(|id| **id != native::UNDEFINED)
                {
                    self.text(
                        2,
                        native::copy_word(*id),
                        (c * 13 + 3) as u8 * 8,
                        (y as u8).wrapping_add(2),
                        [1, 2, 3],
                    );
                }
            }
            y += 16;
        }
        self.queue_window(2);
    }
    fn print_menu(&mut self, chat: &EasyChat, id: u8) {
        let word = id == 2;
        self.cpu.windows[2].pixels.fill(1);
        self.cpu.scroll = 0x800;
        self.scroll_row = 0;
        self.gpu_pending = true;
        if word {
            self.word_rows(chat, 0, 4);
        } else if id == 1 {
            for (row, bytes) in ec::alphabet_keyboard().encoded_rows.iter().enumerate() {
                self.text(2, bytes, 10, 98 + row as u8 * 16, [1, 2, 3]);
            }
            self.queue_window(2);
        } else {
            for index in 0..chat.groups.len() {
                let name = &ec::WordDb::shared().groups()[chat.groups[index]].name;
                let encoded = super::encode_legacy(name);
                self.text(
                    2,
                    &encoded,
                    ((index % 2) * 84 + 10) as u8,
                    (index / 2 * 16 + 98) as u8,
                    [1, 2, 3],
                );
            }
            self.scroll_row = chat.group_rows_above as i16;
            self.cpu.scroll =
                0x800i32.wrapping_add((chat.group_rows_above as i32).wrapping_mul(16 * 256));
            self.queue_window(2);
        }
        if word {
            self.queue_window(2);
        }
    }
    pub fn effect(&mut self, e: Effect, chat: &EasyChat) {
        use Effect::*;
        match e {
            ResetSpriteData => {
                self.sprites.fill(None);
            }
            FreeAllSpritePalettes => {}
            ResetPaletteFade => self.fade = None,
            BlendPalettes {
                mask,
                coefficient,
                color,
            } => {
                for bank in 0..32 {
                    if mask & (1 << bank) != 0 {
                        self.blend(bank * 16, bank * 16 + 16, coefficient, color);
                    }
                }
            }
            BeginNormalPaletteFade {
                mask: _,
                delay,
                start,
                end,
                color,
            } => {
                let obj_first = self.fade.as_ref().is_some_and(|f| !f.next_is_bg());
                let target = [
                    i32::from(color & 31),
                    i32::from((color >> 5) & 31),
                    i32::from((color >> 10) & 31),
                ];
                let fade = crate::fade::PaletteFade::begin_target5(
                    i32::from(delay),
                    start,
                    end,
                    target,
                    obj_first,
                );
                self.fade = Some(fade);
                self.blend(0, 256, fade.bg_coeff(), color);
                self.blend(256, 512, fade.obj_coeff(), color);
            }
            UpdatePaletteFade => {
                if let Some(f) = &mut self.fade {
                    let pass = f.tick();
                    let color = f.target5();
                    let raw =
                        color[0] as u16 | ((color[1] as u16) << 5) | ((color[2] as u16) << 10);
                    if let Some((bank, coefficient)) = pass {
                        let at = if bank == crate::fade::FadeBank::Bg {
                            0
                        } else {
                            256
                        };
                        self.blend(at, at + 256, coefficient, raw);
                    }
                }
            }
            TransferPlttBuffer => self.palette_visible = self.faded,
            AnimateSprites => self.animate(),
            BuildOamBuffer => self.oam_queued = self.sprites.clone(),
            LoadOam => self.oam_visible = self.oam_queued.clone(),
            ProcessSpriteCopyRequests => {}
            ResetBgsAndClearDma3BusyFlags(_) => {
                self.cpu = Video::new();
                self.queued = Video::new();
                self.dma_pending = false;
                self.gpu_pending = false;
            }
            InitWindows => {
                self.cpu.windows = Video::new().windows;
                self.queued.windows = self.cpu.windows.clone();
            }
            LoadEasyChatPals => {
                self.fade = None;
                self.load_pal(asset!("window.gbapal"), 0);
                self.load_pal(asset!("text_input_frame_orange.gbapal"), 16);
                self.load_pal(asset!("text_input_frame_green.gbapal"), 64);
                self.load_pal(asset!("title_text.gbapal"), 160);
                for at in [176, 240, 48] {
                    self.load_pal(asset!("text.gbapal"), at);
                }
            }
            SetGpuRegsForEasyChatInit => {
                self.cpu.scroll = 0;
                self.gpu_pending = true;
            }
            ClearOamMemory => self.oam_visible.fill(None),
            CopyToBgTilemapBuffer(3) => {
                self.cpu.background.fill(0);
                for (i, b) in BACK_MAP.chunks_exact(2).enumerate() {
                    self.cpu.background[i] = u16::from_le_bytes([b[0], b[1]]);
                }
            }
            CopyBgTilemapBufferToVram(3) => {
                self.queued.background = self.cpu.background;
                for id in [3, 4] {
                    self.queued.windows[id].shown = self.cpu.windows[id].shown;
                }
                self.dma_pending = true;
                self.copies += 1;
            }
            CopyBgTilemapBufferToVram(1) => self.queue_frame(),
            CopyBgTilemapBufferToVram(0) => {
                self.queued.message_border = self.cpu.message_border;
                self.dma_pending = true;
                self.copies += 1;
            }
            CreatePhraseFrameWindow => {
                let (l, t, w, h) = chat.template.frame();
                self.cpu.windows[3] =
                    Window::new(w as usize * 8, h as usize * 8, l * 8, t * 8, 176);
                self.cpu.windows[3].shown = true;
                self.queued.windows[3] = self.cpu.windows[3].clone();
            }
            CreateFooterWindow => {
                self.cpu.windows[4].pixels.fill(1);
                self.cpu.windows[4].shown = true;
                self.text(4, native_text("gText_DelAllCancelOk"), 0, 2, [1, 2, 3]);
                self.queue_window(4);
            }
            DrawECFrameInTilemapBuffer => self.field_frame(chat),
            PrintTitleText => {
                if let Some(text) = chat.template.texts()[0] {
                    let x = (128 - string_width(text, 0).unwrap_or(0)) / 2;
                    self.cpu.windows[0].pixels.fill(0);
                    self.cpu.windows[0].shown = true;
                    self.text(0, text, x as u8, 2, [0, 2, 3]);
                    self.queue_window(0);
                }
            }
            PrintECInstructionsText => {
                self.cpu.message_border = true;
                self.cpu.frame_type = chat.frame_type;
                self.queued.frame_type = chat.frame_type;
                self.load_pal(USERS[usize::from(chat.frame_type) % 10].1, 224);
                self.effect(PrintECInterfaceTextById(0), chat);
                self.cpu.windows[1].shown = true;
                self.queued.message_border = true;
                // The second native request copies BG0's map/border, not the
                // text window a second time.
                self.dma_pending = true;
                self.copies += 1;
            }
            PrintECInterfaceTextById(id) => {
                self.cpu.windows[1].pixels.fill(1);
                self.cpu.windows[1].shown = true;
                for (row, text) in chat.interface_text(id).into_iter().enumerate() {
                    if let Some(text) = text {
                        self.text(1, text, 0, 2 + row as u8 * 16, [1, 2, 3]);
                    }
                }
                self.queue_window(1);
            }
            PrintECFields => {
                self.cpu.windows[3].pixels.fill(1);
                for row in 0..chat.menu_rows() as usize {
                    self.text(
                        3,
                        &chat.encoded_field_row(row),
                        0,
                        (row * 16 + 2) as u8,
                        [1, 2, 3],
                    );
                }
                self.cpu.windows[3].shown = true;
                self.queue_window(3);
            }
            PutWin2TilemapAndCopyToVram => {
                self.cpu.windows[2].shown = true;
                self.queue_window(2);
            }
            LoadSpriteGfx => {
                self.load_pal(asset!("triangle_cursor.gbapal"), 256);
                self.load_pal(asset!("rectangle_cursor.gbapal"), 272);
                self.load_pal(asset!("button_window.gbapal"), 288);
                self.load_pal(asset!("interview_frame.gbapal"), 304);
            }
            CreateSelectDestFieldCursorSprite => {
                let (l, t, _, _) = chat.template.frame();
                self.create(Role::Dest, (l * 8 + 13) as i16, ((t + 1) * 8 + 1) as i16, 3);
                if let Some(s) = self.sprite_mut(Role::Dest) {
                    s.data[1] = 1;
                }
            }
            SetSelectDestFieldCursorSpritePosAndResetAnim(x, y) => {
                if let Some(s) = self.sprite_mut(Role::Dest) {
                    s.x = i16::from(x);
                    s.y = i16::from(y);
                    s.x2 = 0;
                    s.data[0] = 0;
                }
            }
            FreezeSelectDestFieldCursorSprite => {
                if let Some(s) = self.sprite_mut(Role::Dest) {
                    s.data[0] = 0;
                    s.data[1] = 0;
                    s.x2 = 0;
                }
            }
            UnfreezeSelectDestFieldCursorSprite => {
                if let Some(s) = self.sprite_mut(Role::Dest) {
                    s.data[1] = 1;
                }
            }
            CreateYesNoMenuWithInitialCursorPos(row) => self.redraw_yesno(row == 0),
            ShowBg(bg) => {
                self.cpu.show[bg as usize] = true;
                self.gpu_pending = true;
            }
            HideBg(bg) => {
                self.cpu.show[bg as usize] = false;
                self.gpu_pending = true;
            }
            SetRegWin0Coords(l, t, w, h) => {
                self.cpu.clip = (l, t, w, h);
                self.gpu_pending = true;
            }
            PrintECGroupOrAlphaMenu => self.print_menu(chat, u8::from(chat.alpha_mode)),
            PrintECMenuById(id) => self.print_menu(chat, id),
            ClearWin2AndCopyToVram => {
                self.cpu.windows[2].pixels.fill(1);
                self.queue_window(2);
            }
            StartWin2FrameAnim(id) => {
                (self.frame_index, self.frame_target) = match id {
                    0 => (0, 10),
                    1 => (9, 0),
                    2 => (11, 17),
                    3 => (17, 0),
                    4 => (17, 10),
                    5 => (18, 22),
                    6 => (22, 18),
                    _ => (0, 0),
                };
                self.frame_delta = if self.frame_index < self.frame_target {
                    1
                } else {
                    -1
                };
            }
            CreateSelectGroupHelpSprite => {
                self.create(Role::Help, 208, 128, 3);
                if let Some(s) = self.sprite_mut(Role::Help) {
                    s.x2 = -64;
                }
                self.create(Role::Mode, 208, 80, 1);
                self.mode_state = 0;
            }
            StartModeIconHidingAnimation => {
                self.mode_state = 0;
                self.mode_start(3);
            }
            ShrinkModeIconsSprite => self.mode_start(4),
            ShowModeIconsSprite => self.mode_start(if chat.alpha_mode { 2 } else { 1 }),
            CreateRedRectangularCursorSpritePair => {
                self.create(Role::RectRight, 0, 0, 1);
                if let Some(s) = self.sprite_mut(Role::RectRight) {
                    s.x2 = 32;
                    s.hflip = true;
                }
                self.create(Role::RectLeft, 0, 0, 1);
                if let Some(s) = self.sprite_mut(Role::RectLeft) {
                    s.x2 = -32;
                }
                self.move_group(chat);
            }
            DestroyRedRectangularCursor => {
                self.destroy(Role::RectRight);
                self.destroy(Role::RectLeft);
            }
            MoveCursor => self.move_group(chat),
            CreateSelectWordCursorSprite => {
                self.create(Role::Word, 0, 0, 2);
                self.move_word(chat);
            }
            SetSelectWordCursorSpritePos => self.move_word(chat),
            DestroySelectWordCursorSprite => self.destroy(Role::Word),
            CreateVerticalScrollArrowSprites => {
                self.create(Role::Up, 96, 80, 1);
                self.create(Role::Down, 96, 156, 1);
                if let Some(s) = self.sprite_mut(Role::Down) {
                    s.vflip = true;
                }
                self.hidden(&[Role::Up, Role::Down], true);
            }
            UpdateVerticalScrollArrowSpriteXPos(direction) => {
                for r in [Role::Up, Role::Down] {
                    if let Some(s) = self.sprite_mut(r) {
                        s.x = if direction == 0 { 96 } else { 120 };
                    }
                }
            }
            UpdateVerticalScrollArrowVisibility => self.arrows(chat, false),
            HideVerticalScrollArrowSprites => self.hidden(&[Role::Up, Role::Down], true),
            CreateStartSelectButtonsSprites => {
                self.create(Role::Start, 220, 84, 1);
                self.create(Role::Select, 220, 156, 1);
                if let Some(s) = self.sprite_mut(Role::Select) {
                    s.anim.start(1);
                }
                self.hidden(&[Role::Start, Role::Select], true);
            }
            UpdateStartSelectButtonSpriteVisibility => self.arrows(chat, true),
            HideStartSelectButtonSprites => self.hidden(&[Role::Start, Role::Select], true),
            ScheduleBg2VerticalScroll(direction, speed) => {
                self.scroll_row = self.scroll_row.wrapping_add(direction);
                let total = direction.wrapping_mul(16);
                let target = self
                    .cpu
                    .scroll
                    .wrapping_add(i32::from(total).wrapping_mul(256));
                if speed != 0 {
                    self.scroll_target = target;
                    self.scroll_delta = i32::from(speed) * 256 * if total < 0 { -1 } else { 1 };
                } else {
                    self.cpu.scroll = target;
                    self.gpu_pending = true;
                }
            }
            UpdateWin2PrintWordsScrollDown => {
                let row = chat.word_rows_above + 3;
                self.clear_rows(row, 1);
                self.word_rows(chat, row, 1);
            }
            UpdateWin2PrintWordsScrollUp => {
                let row = chat.word_rows_above;
                self.clear_rows(row, 1);
                self.word_rows(chat, row, 1);
            }
            UpdateWin2PrintWordsScrollPageDown => {
                let row = chat.word_rows_above;
                let end = (row + 4).min(chat.word_ids.len().saturating_sub(1) / 2 + 1);
                if row < end {
                    self.clear_rows(row, end - row);
                    self.word_rows(chat, row, end - row);
                }
            }
            UpdateWin2PrintWordsScrollPageUp => {
                let row = chat.word_rows_above;
                let end = self.scroll_row.max(0) as usize;
                if row < end {
                    self.clear_rows(row, end - row);
                    self.word_rows(chat, row, end - row);
                }
            }
            DestroyEasyChatGraphicsResources | FreeAllWindowBuffers => {}
            // These services manipulate bookkeeping, callback identity, or assets whose
            // exact decoded bytes are already owned above; they do not complete DMA.
            PlaySE(_)
            | ResetTasks
            | CreateTaskInit
            | SetWordTaskArg(_)
            | GetWordTaskArg(_)
            | SetMainCallbackEasyChat
            | SetMainCallbackCaller
            | SetVBlankCallback(_)
            | RunTasks
            | SetTrainerCardProfileFlag
            | CompareProfileResponseWithPassphrase
            | CompareQuestionnaireResponseWithPassphrase
            | DestroyEasyChatSelectionData
            | EasyChatFreeResources
            | InitBgsFromTemplates
            | SetBgTilemapBuffer(_)
            | DeactivateAllTextPrinters
            | LoadBgGfx(_)
            | CopyToBgTilemapBuffer(_)
            | CopyBgTilemapBufferToVram(_)
            | SetGpuReg(_, _) => {}
        }
    }
    pub fn query(&mut self, q: Query, chat: &EasyChat) -> i32 {
        match q {
            Query::IsUpdateLinkStateCBActive => 0,
            Query::InitEasyChatSelection
            | Query::EasyChatAllocateResources
            | Query::InitEasyChatGraphicsWork => 1,
            Query::IsDma3ManagerBusyWithBgCopy => i32::from(self.dma_pending),
            Query::PaletteFadeActive => i32::from(self.fade.as_ref().is_some_and(|f| f.active())),
            Query::AnimateFrameResize => {
                if self.frame_index == self.frame_target {
                    0
                } else {
                    self.frame_index =
                        (i16::from(self.frame_index) + i16::from(self.frame_delta)) as u8;
                    self.frame_by_index(self.frame_index);
                    i32::from(self.frame_index != self.frame_target)
                }
            }
            Query::AnimateBg2VerticalScroll => {
                if self.cpu.scroll == self.scroll_target {
                    0
                } else {
                    self.cpu.scroll = self.cpu.scroll.wrapping_add(self.scroll_delta);
                    self.gpu_pending = true;
                    1
                }
            }
            Query::AnimateSeletGroupModeAndHelpSpriteEnter => match self.mode_state {
                0 => {
                    let mut reached = false;
                    if let Some(s) = self.sprite_mut(Role::Help) {
                        s.x2 += 8;
                        if s.x2 >= 0 {
                            s.x2 = 0;
                            reached = true;
                        }
                    }
                    if reached {
                        self.mode_start(if chat.alpha_mode { 2 } else { 1 });
                        self.mode_state += 1;
                    }
                    1
                }
                1 => {
                    if !self.mode_busy() {
                        self.mode_state = 2;
                        0
                    } else {
                        1
                    }
                }
                _ => 0,
            },
            Query::RunModeIconHidingAnimation => match self.mode_state {
                0 => {
                    if !self.mode_busy() {
                        self.mode_state = 1;
                    }
                    1
                }
                1 => {
                    let mut reached = false;
                    if let Some(s) = self.sprite_mut(Role::Help) {
                        s.x2 -= 8;
                        reached = s.x2 <= -64;
                    }
                    if reached {
                        self.destroy(Role::Mode);
                        self.destroy(Role::Help);
                        self.mode_state += 1;
                        0
                    } else {
                        1
                    }
                }
                _ => 0,
            },
            Query::ModeIconsSpriteAnimIsEnded => i32::from(self.mode_busy()),
            Query::MainCursorColumn => chat.main_col,
            Query::MainCursorRow => chat.main_row,
            Query::NumColumns => 2,
            Query::PhraseFrameLeft => chat.template.frame().0,
            Query::PhraseFrameTop => chat.template.frame().1,
            Query::Word(index) => chat.fields.get(index).copied().map_or(0xffff, i32::from),
            Query::Copy1StringWidth(WidthText::Underscore) => {
                string_width(&[0xf9, 9, 255], 0).unwrap_or(0)
            }
            Query::Copy1StringWidth(WidthText::Word(word)) => {
                string_width(native::copy_word(word), 0).unwrap_or(0)
            }
            Query::GetECSelectWordRowsAbove => chat.word_rows_above as i32,
            Query::GetBg2ScrollRow => i32::from(self.scroll_row),
        }
    }
    /// The outer interrupt copies buffered GPU values and processes actual DMA
    /// even during initial NULL scene VBlank. Calling main/draw cannot do this.
    pub fn outer_vblank(&mut self) {
        self.vblanks += 1;
        if self.dma_pending {
            self.visible.windows = self.queued.windows.clone();
            self.visible.frame = self.queued.frame;
            self.visible.background = self.queued.background;
            self.visible.message_border = self.queued.message_border;
            self.visible.yesno_border = self.queued.yesno_border;
            self.visible.frame_type = self.queued.frame_type;
            self.dma_pending = false;
        }
        if self.gpu_pending {
            self.visible.show = self.cpu.show;
            self.visible.clip = self.cpu.clip;
            self.visible.scroll = self.cpu.scroll;
            self.gpu_pending = false;
        }
        self.initialized = true;
    }
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"dma_pending":self.dma_pending,"gpu_pending":self.gpu_pending,"frame":[self.frame_index,self.frame_target,self.frame_delta],"bg2_row":self.scroll_row,"bg2_cpu":self.cpu.scroll,"bg2_visible":self.visible.scroll,"win0_cpu":self.cpu.clip,"win0_visible":self.visible.clip,"mode_state":self.mode_state,"copies":self.copies,"vblanks":self.vblanks,"font_error":self.error.as_ref().map(|e|format!("{e:?}")),"fade":self.fade.as_ref().map(|f|serde_json::json!({"active":f.active(),"finishing":f.finishing(),"bg":f.bg_coeff(),"obj":f.obj_coeff()}))})
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        for y in 0..160 {
            for x in 0..240 {
                let mut color = 0usize;
                let mut priority = 4u8;
                for bg in (0..4).rev() {
                    if !self.visible.show[bg] {
                        continue;
                    }
                    let n = match bg {
                        3 => self.bg3(x, y),
                        2 => self.bg2(x, y),
                        1 => self.bg1(x, y),
                        _ => self.bg0(x, y),
                    };
                    if let Some(n) = n {
                        color = n;
                        priority = bg as u8;
                    }
                }
                for s in self.oam_visible.iter().flatten().rev() {
                    if s.hidden || s.priority > priority {
                        continue;
                    }
                    if let Some(n) = self.obj_pixel(s, x, y) {
                        color = n;
                        priority = s.priority;
                    }
                }
                let raw = self.palette_visible[color];
                let c = |s: u32| {
                    let n = (raw >> s) & 31u16;
                    ((n << 3) | (n >> 2)) as u8
                };
                fb.set_pixel(x as u32, y as u32, Rgba::rgb(c(0), c(5), c(10)));
            }
        }
    }
    fn window_at(&self, id: usize, x: i32, y: i32) -> Option<usize> {
        let w = &self.visible.windows[id];
        if !w.shown
            || x < w.left
            || y < w.top
            || x >= w.left + w.pixels.width() as i32
            || y >= w.top + w.pixels.height() as i32
        {
            return None;
        }
        let n = w.pixels.at((x - w.left) as usize, (y - w.top) as usize);
        (n != 0).then_some(w.palette + usize::from(n))
    }
    fn bg3(&self, x: i32, y: i32) -> Option<usize> {
        for id in [3, 4] {
            if let Some(n) = self.window_at(id, x, y) {
                return Some(n);
            }
        }
        map_pixel(&self.visible.background, BACK, x, y)
    }
    fn bg1(&self, x: i32, y: i32) -> Option<usize> {
        self.window_at(0, x, y)
            .or_else(|| map_pixel(&self.visible.frame, FRAME, x, y))
    }
    fn bg2(&self, x: i32, y: i32) -> Option<usize> {
        let (l, t, w, h) = self.visible.clip;
        if x < i32::from(l)
            || y < i32::from(t)
            || x >= i32::from(l) + i32::from(w)
            || y >= i32::from(t) + i32::from(h)
        {
            return None;
        }
        let raw_y = (y + self.visible.scroll / 256) & 255;
        self.window_at(2, x, raw_y)
    }
    fn bg0(&self, x: i32, y: i32) -> Option<usize> {
        if self.visible.yesno_border {
            if let Some(n) = self.window_at(5, x, y) {
                return Some(n);
            }
            if let Some(n) = border_pixel(self.visible.frame_type, 176, 72, 40, 32, x, y) {
                return Some(n);
            }
        }
        if self.visible.message_border {
            if let Some(n) = self.window_at(1, x, y) {
                return Some(n);
            }
            return border_pixel(self.visible.frame_type, 32, 120, 176, 32, x, y);
        }
        None
    }
    fn obj_pixel(&self, s: &Sprite, x: i32, y: i32) -> Option<usize> {
        let (w, h, data, pal) = s.geometry();
        let mut gx = x - (i32::from(s.x) + i32::from(s.x2) - w as i32 / 2);
        let mut gy = y - (i32::from(s.y) + i32::from(s.y2) - h as i32 / 2);
        if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
            return None;
        }
        if s.hflip {
            gx = w as i32 - 1 - gx;
        }
        if s.vflip {
            gy = h as i32 - 1 - gy;
        }
        let index = usize::from(s.anim.image) + (gy as usize / 8) * (w / 8) + gx as usize / 8;
        let n = tile(data, index, gx as usize % 8, gy as usize % 8);
        (n != 0).then_some(pal + usize::from(n))
    }
}
fn tile(data: &[u8], index: usize, x: usize, y: usize) -> u8 {
    let b = data.get(index * 32 + y * 4 + x / 2).copied().unwrap_or(0);
    (b >> ((x & 1) * 4)) & 15
}
fn map_pixel(map: &[u16; 1024], data: &[u8], x: i32, y: i32) -> Option<usize> {
    let (x, y) = (x as usize & 255, y as usize & 255);
    let e = map[y / 8 * 32 + x / 8];
    let gx = if e & 1024 != 0 { 7 - x % 8 } else { x % 8 };
    let gy = if e & 2048 != 0 { 7 - y % 8 } else { y % 8 };
    let n = tile(data, usize::from(e & 1023), gx, gy);
    (n != 0).then_some(usize::from(e >> 12) * 16 + usize::from(n))
}
fn border_pixel(
    frame_type: u8,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
) -> Option<usize> {
    if x < left - 8
        || x >= left + width + 8
        || y < top - 8
        || y >= top + height + 8
        || x >= left && x < left + width && y >= top && y < top + height
    {
        return None;
    }
    let col = if x < left {
        0
    } else if x >= left + width {
        2
    } else {
        1
    };
    let row = if y < top {
        0
    } else if y >= top + height {
        2
    } else {
        1
    };
    let n = tile(
        USERS[usize::from(frame_type) % 10].0,
        (row * 3 + col) as usize,
        (x - left).rem_euclid(8) as usize,
        (y - top).rem_euclid(8) as usize,
    );
    (n != 0).then_some(224 + usize::from(n))
}
