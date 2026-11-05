//! Shared PSA scene for TM teaching and ordinary medicine. Owns the snapshot, original indexed assets, tasks,
//! sprite callbacks, printer and published palette/window copies.
use super::*;
use crate::fade::{FadeBank, PaletteFade};
use crate::mail_message::{MailMessage, Sound};
#[path = "tm_learning_tasks.rs"]
mod tasks;
#[path="medicine_animation.rs"]
mod normal;
use tasks::{Effect, Query, Services, Tasks};
const ROOT_BG: &[u8] = include_bytes!("../../../assets/tm_learning_native/bg.idx");
const BG_MAP: &[u8] = include_bytes!("../../../assets/tm_learning_native/bg.map");
const BG_PAL: &[u8] = include_bytes!("../../../assets/tm_learning_native/bg_tm_hm.pal");
const STAR: &[u8] = include_bytes!("../../../assets/tm_learning_native/star.idx");
const STAR_PAL: &[u8] = include_bytes!("../../../assets/tm_learning_native/star.pal");
const DOTS: &[u8] = include_bytes!("../../../assets/tm_learning_native/outward_spiral_dots.idx");
const DOTS_PAL: &[u8] =
    include_bytes!("../../../assets/tm_learning_native/outward_spiral_dots.pal");
const TEXTS: [&[u8]; 7] = [
    include_bytes!("../../../assets/tm_learning_native/Counting_1.bin"),
    include_bytes!("../../../assets/tm_learning_native/Counting_2And.bin"),
    include_bytes!("../../../assets/tm_learning_native/Poof.bin"),
    include_bytes!("../../../assets/tm_learning_native/MonForgotMove.bin"),
    include_bytes!("../../../assets/tm_learning_native/And.bin"),
    include_bytes!("../../../assets/tm_learning_native/MachineSet.bin"),
    include_bytes!("../../../assets/tm_learning_native/MonLearnedTMHM.bin"),
];
const SCALES: [i32; 4] = [256, 341, 426, 512];
#[derive(Clone, Copy, Debug)]
struct Blend {
    amount: u8,
    target: [i32; 3],
}
impl Default for Blend {
    fn default() -> Self {
        Self {
            amount: 0,
            target: [0; 3],
        }
    }
}
#[derive(Clone, Debug)]
struct Dot {
    start: (i16, i16),
    end: (i16, i16),
    position: (i16, i16),
    radius: i16,
    speed: i16,
    age: u16,
}
#[derive(Clone, Debug)]
struct Star {
    origin: (i16, i16),
    velocity: (i16, i16),
    age: i16,
}
#[derive(Clone, Debug)]
struct Zoom {
    state: u8,
    current: u8,
    timer: u8,
}
#[derive(Clone, Debug)]
struct DotTask {
    stopping: bool,
    made: u8,
    angle: u8,
    rng: u32,
}
impl DotTask {
    fn random(&mut self) -> u16 {
        self.rng = self.rng.wrapping_mul(1103515245).wrapping_add(24691);
        (self.rng >> 16) as u16
    }
}
struct Runtime<'a> {
    scene: &'a mut Animation,
    game: &'a mut FireRedGame,
}
pub(in crate::game) struct Animation {
    normal: Option<normal::Normal>,
    normal_mode: bool,
    task: Tasks,
    mon: Mon,
    item: u16,
    move_name: String,
    old_move: String,
    attrs: [u8; 5],
    art: Vec<u8>,
    printer: Option<MailMessage>,
    window: bool,
    visible_window: bool,
    initialized: bool,
    vblank: bool,
    cpu: [Blend; 32],
    visible: [Blend; 32],
    fade: Option<PaletteFade>,
    fade_mask: u32,
    fade_target: [i32; 3],
    poof_state: u8,
    stars: Vec<Star>,
    wobble_state: Option<(u8, u16)>,
    x_wobble: i16,
    zoom_state: u8,
    zoom_delay: u16,
    zoom_task: Option<Zoom>,
    closeness: u8,
    wiggle: bool,
    wiggle_timer: u8,
    wiggle_count: u16,
    item_visible: bool,
    dot_task: Option<DotTask>,
    dots: Vec<Dot>,
    done: Option<bool>,
    error: Option<String>,
    callbacks: u64,
}
impl Animation {
    pub fn new(
        game: &FireRedGame,
        slot: u8,
        item: u16,
        move_name: &str,
        old_move: Option<&str>,
    ) -> Self {
        let mon = game.party[usize::from(slot)].clone();
        let attrs = attributes(mon.species_data(), mon.personality);
        let art = if mon.species_data() == "UNOWN" {
            firered_data::IconDb::unown_front(firered_data::unown::unown_letter(mon.personality))
                .map(|p| p.to_vec())
        } else {
            game.icons
                .front_for(mon.species_data(), mon.personality)
                .map(|p| p.to_vec())
        }
        .unwrap_or_default();
        let art = if mon.shiny {
            firered_data::battle_bg::tint_shiny(mon.species_data(), &art).unwrap_or(art)
        } else {
            art
        };
        Self {
            normal: None,
            normal_mode: false,
            task: Tasks::new(old_move.is_some()),
            mon,
            item,
            move_name: move_name.into(),
            old_move: old_move.unwrap_or("").into(),
            attrs,
            art,
            printer: None,
            window: false,
            visible_window: false,
            initialized: false,
            vblank: false,
            cpu: [Blend::default(); 32],
            visible: [Blend {
                amount: 16,
                target: [0; 3],
            }; 32],
            fade: None,
            fade_mask: 0,
            fade_target: [0; 3],
            poof_state: 0,
            stars: Vec::new(),
            wobble_state: None,
            x_wobble: 0,
            zoom_state: 0,
            zoom_delay: 0,
            zoom_task: None,
            closeness: 3,
            wiggle: false,
            wiggle_timer: 0,
            wiggle_count: 0,
            item_visible: false,
            dot_task: None,
            dots: Vec::new(),
            done: None,
            error: None,
            callbacks: 0,
        }
    }
    fn mon_y(&self) -> i16 {
        72 + (((i32::from(self.attrs[2]) + 48 - 72) * (SCALES[self.closeness as usize] - 256)) >> 8)
            as i16
    }
    fn item_position(&self) -> (i16, i16) {
        let scale = SCALES[self.closeness as usize];
        (
            124 + (((i32::from(self.attrs[if self.normal_mode {3} else {0}]) - 32) * scale) >> 8) as i16
                + if self.wobble_state.is_some() {
                    self.x_wobble
                } else {
                    0
                },
            self.mon_y() + (((i32::from(self.attrs[if self.normal_mode {4} else {1}]) - 32) * scale) >> 8) as i16,
        )
    }
    fn blend_mask(&mut self, mask: u32, amount: u8, target: [i32; 3]) {
        for i in 0..32 {
            if mask & (1u32 << i) != 0 {
                self.cpu[i] = Blend { amount, target };
            }
        }
    }
    fn fade(&mut self, mask: u32, delay: i32, from: u8, to: u8, target: [i32; 3]) {
        self.fade_mask = mask;
        self.fade_target = target;
        let f = PaletteFade::begin_target5(delay, from, to, target, false);
        // BeginNormalPaletteFade immediately performs its first BG pass.
        self.blend_mask(mask & 0xffff, f.bg_coeff(), target);
        self.fade = Some(f);
    }
    fn update_fade(&mut self) {
        if let Some(f) = &mut self.fade {
            if let Some(pass) = f.tick() {
                let coeff = if pass.0 == FadeBank::Bg {
                    f.bg_coeff()
                } else {
                    f.obj_coeff()
                };
                let mask = self.fade_mask
                    & if pass.0 == FadeBank::Bg {
                        0xffff
                    } else {
                        0xffff0000
                    };
                self.blend_mask(mask, coeff, self.fade_target);
            }
        }
    }
    fn print(&mut self, game: &FireRedGame, id: u8) {
        let index = match id {
            2..=7 => id - 2,
            9 => 6,
            _ => return,
        } as usize;
        let raw = expand_dynamic(
            TEXTS[index],
            self.mon.display_name(),
            if id == 5 {
                &self.old_move
            } else {
                &self.move_name
            },
        );
        let x = if id == 3 {
            crate::mailbox_render::normal_string_width(TEXTS[0])
        } else if id == 4 {
            crate::mailbox_render::normal_string_width(TEXTS[0])
                + crate::mailbox_render::normal_string_width(TEXTS[1])
        } else {
            0
        };
        let option = if matches!(id, 2..=4) {
            2
        } else {
            game.text_speed
        };
        match MailMessage::special_anim(raw, option, x as u8, self.printer.as_ref()) {
            Ok(p) => self.printer = Some(p),
            Err(e) => self.error = Some(format!("PSA printer: {e:?}")),
        }
    }
    fn clear(&mut self) {
        if let Some(p) = &mut self.printer {
            p.field_clear_window();
        }
    }
    pub fn tick(&mut self, game: &mut FireRedGame, input: &InputState) -> Option<bool> {
        if self.error.is_some() {
            return None;
        }
        self.callbacks += 1;
        // CB2_PSA: printers, priority-zero parent, priority-one children,
        // sprites, OAM construction, then UpdatePaletteFade.
        if let Some(p) = &mut self.printer {
            if p.active() {
                if let Err(e) = p.run(input, game.sfx.se_playing_after(0)) {
                    self.error = Some(format!("PSA text: {e:?}"));
                }
            }
            for s in p.take_sounds() {
                match s {
                    Sound::Se(id) => {
                        game.sfx.play(id);
                    }
                    Sound::Bgm(id) => {
                        game.sfx.bgm(id);
                    }
                    Sound::PauseMusic => {
                        game.sfx.pause_bgm();
                    }
                    Sound::ResumeMusic => {
                        game.sfx.resume_bgm();
                    }
                }
            }
        }
        if self.normal.is_some() {
            self.normal_tick(game,input);
        } else {
        let mut task = self.task.clone();
        task.step(
            input.pressed_mask().into(),
            &mut Runtime { scene: self, game },
        );
        self.task = task;
        self.child_tasks(game);
        self.animate_sprites();
        }
        self.update_fade();
        self.done
    }
    fn child_tasks(&mut self, game: &mut FireRedGame) {
        if let Some(mut z) = self.zoom_task.take() {
            let keep = match z.state {
                0 => {
                    z.current = z.current.saturating_sub(1);
                    z.state = 1;
                    true
                }
                1 => {
                    game.sfx.play(firered_data::sfx::SE_BALL_TRAY_EXIT);
                    self.closeness = z.current;
                    z.timer = 0;
                    z.state = 2;
                    z.current != 0
                }
                2 => {
                    z.timer += 1;
                    if z.timer > 6 {
                        z.state = 0;
                    }
                    true
                }
                _ => false,
            };
            if keep {
                self.zoom_task = Some(z);
            }
        }
        if let Some(mut t) = self.dot_task.take() {
            if !t.stopping {
                let (x, y) = self.item_position();
                let ampl = i32::from(t.random() % 21 + 70);
                let sin = firered_data::trig::sine_table();
                let sx =
                    x + ((i32::from(sin[t.angle.wrapping_add(64) as usize]) * ampl) >> 8) as i16;
                let sy = y + ((i32::from(sin[t.angle as usize]) * ampl) >> 8) as i16;
                t.angle = t.angle.wrapping_add(0x4c);
                let speed = (t.random() & 1) + 6;
                self.dots.push(Dot {
                    start: (sx, sy),
                    end: (x, y),
                    position: (sx, sy),
                    radius: 0,
                    speed: speed as i16,
                    age: 0,
                });
                t.made += 1;
                if t.made > 47 {
                    t.stopping = true;
                }
                self.dot_task = Some(t);
            } else if !self.dots.is_empty() {
                self.dot_task = Some(t);
            }
        }
    }
    fn animate_sprites(&mut self) {
        if let Some((state, timer)) = self.wobble_state {
            if state == 0 {
                self.x_wobble = 3;
                self.wobble_state = Some((1, 0));
            } else if timer + 1 > 30 {
                self.x_wobble = 0;
                self.wobble_state = None;
            } else {
                self.wobble_state = Some((1, timer + 1));
            }
        }
        if self.wiggle {
            self.wiggle_timer += 1;
            if self.wiggle_timer > 1 {
                self.wiggle_timer = 0;
                self.wiggle_count += 1;
                self.x_wobble = if self.wiggle_count & 1 != 0 { 1 } else { -1 };
            }
        }
        for s in &mut self.stars {
            s.age += 1;
        }
        self.stars.retain(|s| s.age < 10);
        for d in &mut self.dots {
            d.radius += d.speed;
            d.age += 1;
            d.position = (
                d.start.0 + ((i32::from(d.end.0 - d.start.0) * i32::from(d.radius)) >> 8) as i16,
                d.start.1 + ((i32::from(d.end.1 - d.start.1) * i32::from(d.radius)) >> 8) as i16,
            );
        }
        self.dots.retain(|d| d.radius <= 255);
    }
    fn poof(&mut self) -> bool {
        match self.poof_state {
            0 => {
                if self.stars.is_empty() {
                    self.fade(0x10004, -1, 16, 0, [0; 3]);
                    self.poof_state = 1;
                }
            }
            1 => {
                if !self.fade.as_ref().is_some_and(PaletteFade::active) {
                    return false;
                }
            }
            _ => {}
        }
        true
    }
    fn wobble(&mut self, game: &mut FireRedGame) -> bool {
        if self.zoom_state == 0 {
            self.wobble_state = Some((0, 0));
            game.sfx.play(29 /* SE_SWITCH */);
            self.zoom_state = 1;
            true
        } else {
            self.wobble_state.is_some()
        }
    }
    fn zoom(&mut self, game: &mut FireRedGame) -> bool {
        match self.zoom_state {
            0 => {
                self.zoom_task = Some(Zoom {
                    state: 0,
                    current: self.closeness,
                    timer: 0,
                });
                self.zoom_state = 1;
            }
            1 => {
                if self.zoom_task.is_none() {
                    self.zoom_delay = 0;
                    self.zoom_state = 2;
                }
            }
            2 => {
                self.zoom_delay += 1;
                if self.zoom_delay > 20 {
                    self.zoom_state = 3;
                }
            }
            3 => {
                self.wiggle = true;
                self.zoom_delay = 0;
                self.zoom_state = 4;
            }
            4 => {
                self.zoom_delay += 1;
                if self.zoom_delay > 0 {
                    self.zoom_delay = 0;
                    game.sfx.play(133 /* SE_M_MEGA_KICK */);
                    self.fade(1, 2, 0, 12, [8, 13, 31]);
                    self.dot_task = Some(DotTask {
                        stopping: false,
                        made: 0,
                        angle: 0xe0,
                        rng: 2022069025,
                    });
                    self.zoom_state = 5;
                }
            }
            5 => {
                self.zoom_delay += 1;
                if self.zoom_delay > 70 {
                    self.wiggle = false;
                    self.x_wobble = 0;
                    self.fade(1, 6, 12, 0, [8, 13, 31]);
                    self.zoom_delay = 0;
                    self.zoom_state = 6;
                }
            }
            6 => {
                self.zoom_delay += 1;
                if self.dot_task.is_none() && self.zoom_delay > 40 {
                    self.zoom_delay = 0;
                    self.zoom_state = 7;
                }
            }
            7 => {
                self.zoom_delay += 1;
                if self.zoom_delay > 20 {
                    self.zoom_state = 8;
                }
            }
            8 => {
                game.sfx.play(firered_data::sfx::SE_EXP_MAX);
                self.item_visible = false;
                self.zoom_state = 9;
            }
            _ => return false,
        }
        true
    }
    pub fn vblank(&mut self) {
        if self.vblank {
            self.visible = self.cpu;
            self.visible_window = self.window;
            if let Some(p) = &mut self.printer {
                p.vblank();
            }
        }
    }
    fn color(&self, c: Rgba, bank: usize) -> Rgba {
        let b = self.visible[bank];
        crate::fade::blend_rgb_target(c, b.target, b.amount)
    }
    pub fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer) {
        if !self.initialized {
            fb.clear(Rgba::BLACK);
            return;
        }
        for y in 0..160usize {
            for x in 0..240usize {
                let at = ((y / 8) * 32 + x / 8) * 2;
                let tile = u16::from_le_bytes([BG_MAP[at], BG_MAP[at + 1]]);
                let mut px = x % 8;
                let mut py = y % 8;
                if tile & 0x400 != 0 {
                    px = 7 - px;
                }
                if tile & 0x800 != 0 {
                    py = 7 - py;
                }
                let index = ROOT_BG
                    .get((usize::from(tile & 1023) * 64) + py * 8 + px)
                    .copied()
                    .unwrap_or(0);
                put(
                    fb,
                    x as i32,
                    y as i32,
                    self.color(palette(if self.normal.is_some() {include_bytes!("../../../assets/tm_learning_native/bg.pal")} else {BG_PAL}, index), usize::from(tile >> 12)),
                );
            }
        }
        // Original subpriority: mon4, stars2, item1, spiral dots0.
        self.draw_scaled(fb, 64, (120 + self.x_wobble, self.mon_y()), 16, |x, y| {
            let at = ((y * 64 + x) * 4) as usize;
            self.art
                .get(at..at + 4)
                .and_then(|p| (p[3] != 0).then(|| Rgba::new(p[0], p[1], p[2], 255)))
        });
        for s in &self.stars {
            for y in 0..16 {
                for x in 0..16 {
                    let index = STAR[y * 16 + x];
                    if index != 0 {
                        let ox = (i32::from(s.velocity.0) * i32::from(s.age)) >> 4;
                        let oy = (i32::from(s.velocity.1) * i32::from(s.age)) >> 4;
                        put(
                            fb,
                            i32::from(s.origin.0) + ox + x as i32 - 8,
                            i32::from(s.origin.1) + oy + y as i32 - 8,
                            self.color(palette(STAR_PAL, index), 18),
                        );
                    }
                }
            }
        }
        if self.item_visible {
            self.draw_scaled(fb, 32, self.item_position(), 17, |x, y| {
                crate::storage_item_icons::icon_pixel(self.item, x, y)
            });
        }
        for d in &self.dots {
            let frame = if d.age < 16 {
                0
            } else if d.age < 24 {
                1
            } else {
                2
            };
            for y in 0..8 {
                for x in 0..8 {
                    let index = DOTS[frame * 64 + y * 8 + x];
                    if index != 0 {
                        put(
                            fb,
                            i32::from(d.position.0) + x as i32 - 4,
                            i32::from(d.position.1) + y as i32 - 4,
                            self.color(palette(DOTS_PAL, index), 19),
                        );
                    }
                }
            }
        }
        if let Some(n)=&self.normal { n.draw_dots(self,fb); }
        if self.visible_window {
            let mut layer = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::new(0, 0, 0, 0),
            );
            crate::battle::set_user_frame_type(game.frame_type);
            if let Some(w) = self.printer.as_ref().and_then(MailMessage::visible) {
                super::party_mail_game::draw_window(&mut layer, w, 8, 120);
            } else {
                super::party_mail_game::draw_window(
                    &mut layer,
                    &firered_data::TextWindow::new(224, 32, 1),
                    8,
                    120,
                );
            }
            for y in 0..160 {
                for x in 0..240 {
                    let at = (y * 240 + x) * 4;
                    let p = &layer.data[at..at + 4];
                    if p[3] != 0 {
                        put(
                            fb,
                            x as i32,
                            y as i32,
                            self.color(Rgba::new(p[0], p[1], p[2], p[3]), 15),
                        );
                    }
                }
            }
        }
    }
    fn draw_scaled(
        &self,
        fb: &mut FrameBuffer,
        size: i32,
        center: (i16, i16),
        bank: usize,
        pixel: impl Fn(i32, i32) -> Option<Rgba>,
    ) {
        let scale = if size == 32 {self.normal.as_ref().map_or(SCALES[self.closeness as usize],|n|n.scale)} else {SCALES[self.closeness as usize]};
        let matrix = 65536 / scale.max(1);
        let half = size; // affine-double bounding rectangle
        for dy in -half..half {
            for dx in -half..half {
                let x = ((dx * matrix) >> 8) + size / 2;
                let y = ((dy * matrix) >> 8) + size / 2;
                if (0..size).contains(&x) && (0..size).contains(&y) {
                    if let Some(c) = pixel(x, y) {
                        put(
                            fb,
                            i32::from(center.0) + dx,
                            i32::from(center.1) + dy,
                            self.color(c, bank),
                        );
                    }
                }
            }
        }
    }
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"normal":self.normal.as_ref().map(|n|n.debug()),"task":format!("{:?}",self.task.task),"state":self.task.state,"delay":self.task.delay,
        "cancel_disabled":self.task.cancel_disabled,"initialized":self.initialized,"vblank":self.vblank,"window":self.visible_window,
        "closeness":self.closeness,"mon_y":self.mon_y(),"wobble":self.x_wobble,"zoom_state":self.zoom_state,
        "stars":self.stars.len(),"dots":self.dots.len(),"dot_task":self.dot_task.is_some(),"callbacks":self.callbacks,
        "printer":self.printer.as_ref().map(MailMessage::debug_snapshot),"done":self.done,"error":self.error})
    }
}
impl Services for Runtime<'_> {
    fn query(&mut self, q: Query) -> bool {
        match q {
            Query::InitBusy => false,
            Query::Fade => self.scene.fade.as_ref().is_some_and(PaletteFade::active),
            Query::Printer => self.scene.printer.as_ref().is_some_and(MailMessage::active),
            Query::Poof => self.scene.poof(),
            Query::Wobble => self.scene.wobble(self.game),
            Query::Zoom => self.scene.zoom(self.game),
            Query::Fanfare => self.game.sfx.fanfare_task_active(),
        }
    }
    fn effect(&mut self, e: Effect) {
        let a = &mut *self.scene;
        match e {
            Effect::Init => {
                a.initialized = true;
                a.vblank = false;
            }
            Effect::FadeIn => {
                a.fade(u32::MAX, -1, 16, 0, [0; 3]);
                a.vblank = true;
            }
            Effect::Show => {
                a.window = true;
                a.clear();
            }
            Effect::Hide => a.window = false,
            Effect::Print(id) => a.print(self.game, id),
            Effect::Clear => a.clear(),
            Effect::Darken => {
                a.poof_state = 0;
                a.blend_mask(0x10004, 16, [0; 3]);
                for (x, y) in [(-8, -8), (6, -13), (8, -8)] {
                    a.stars.push(Star {
                        origin: (
                            120 + x + ((i16::from(a.attrs[0]) - 32) * 2),
                            i16::from(a.attrs[2]) + 48 + y + ((i16::from(a.attrs[1]) - 32) * 2),
                        ),
                        velocity: (x * 8, y * 8),
                        age: 0,
                    });
                }
            }
            Effect::Item => a.item_visible = true,
            Effect::Wobble | Effect::Zoom => a.zoom_state = 0,
            Effect::Cancel => {
                if let Some(d) = &mut a.dot_task {
                    d.stopping = true;
                }
                a.fade = None;
            }
            Effect::Black => {
                a.vblank = true;
                a.blend_mask(u32::MAX, 16, [0; 3]);
            }
            Effect::Fanfare => {
                self.game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
            }
            Effect::Sound(id) => {
                self.game.sfx.play(id);
            }
            Effect::Return(complete) => a.done = Some(complete),
        }
    }
}
fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: Rgba) {
    if (0..240).contains(&x) && (0..160).contains(&y) {
        let at = ((y * 240 + x) * 4) as usize;
        fb.data[at..at + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
    }
}
fn palette(p: &[u8], index: u8) -> Rgba {
    let at = usize::from(index) * 2;
    let word = u16::from_le_bytes([p[at], p[at + 1]]);
    let c = |shift: u32| {
        let v = ((word >> shift) & 31u16) as u8;
        (v << 3) | (v >> 2)
    };
    Rgba::new(c(0), c(5), c(10), 255)
}
fn attributes(species: &str, personality: u32) -> [u8; 5] {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<String, [u8; 5]>> =
        std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../assets/tm_learning_native/mon_attributes.json"
        ))
        .expect("original PSA attributes")
    });
    let key = if species == "UNOWN" {
        match firered_data::unown::unown_letter(personality) {
            0 => "UNOWN".into(),
            26 => "OLD_UNOWN_EMARK".into(),
            27 => "OLD_UNOWN_QMARK".into(),
            n => format!("OLD_UNOWN_{}", char::from(b'A' + n)),
        }
    } else {
        species.into()
    };
    t.get(&key)
        .copied()
        .unwrap_or([32; 5])
        .map(|n| if n == 255 { 32 } else { n })
}
fn expand_dynamic(raw: &[u8], nickname: &str, move_name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == 247 && i + 1 < raw.len() {
            let name = if raw[i + 1] == 0 {
                nickname.to_string()
            } else {
                crate::battle::move_label(move_name).to_string()
            };
            out.extend(
                firered_data::quest_log::text::encode_name(&name)
                    .into_iter()
                    .take_while(|c| *c != 255),
            );
            i += 2;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    #[test]
    fn tm_motion_matches_1060_original_c_child_task_and_sprite_frames() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/tm_learning_native/motion/frames.json"
        ))
        .unwrap();
        assert_eq!(rows.len(), 1060);
        let patterns = [
            [13, 17, 48, 0, 0],
            [25, 19, 48, 0, 0],
            [27, 7, 40, 0, 0],
            [20, 29, 8, 0, 0],
            [32, 32, 32, 0, 0],
        ];
        let mut game = FireRedGame::new("PalletTown").unwrap();
        game.party = vec![Mon::new(&game.pokedex, "CHARMELEON", 30, &["SCRATCH"])];
        for (fixture, attrs) in patterns.into_iter().enumerate() {
            let mut a = Animation::new(&game, 0, 316, "DIG", None);
            a.attrs = attrs;
            a.item_visible = true;
            let mut phase = 0;
            for row in rows.iter().filter(|r| r[0] == fixture) {
                let n = |i: usize| row[i].as_i64().unwrap() as i16;
                let running = if phase == 0 {
                    a.wobble(&mut game)
                } else {
                    a.zoom(&mut game)
                };
                if !running {
                    phase += 1;
                    if phase == 1 {
                        a.zoom_state = 0;
                    }
                }
                a.child_tasks(&mut game);
                a.animate_sprites();
                let mon = (120 + a.x_wobble, a.mon_y());
                let item = a.item_position();
                assert_eq!(
                    (phase, a.zoom_state, a.closeness, mon, item),
                    (
                        n(2) as u8,
                        n(3) as u8,
                        n(4) as u8,
                        (n(5) + n(7), n(6)),
                        (n(8) + n(10), n(9) + n(11))
                    ),
                    "fixture {fixture}, frame {}",
                    n(1)
                );
                let mut actual: Vec<_> = a.dots.iter().map(|d| d.position).collect();
                actual.sort();
                let mut expected: Vec<(i16, i16)> =
                    serde_json::from_value(row[12].clone()).unwrap();
                expected.sort();
                assert_eq!(
                    actual,
                    expected,
                    "fixture {fixture}, frame {} particles",
                    n(1)
                );
            }
            assert_eq!(phase, 2);
        }
    }
}
