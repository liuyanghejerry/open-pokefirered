//! ShowDiploma, its task-owned CB2 and the original warp-exit field return.
use super::{
    field_party_return::{reset_field_palette_projection, FieldReturn},
    FireRedGame,
};
use crate::field_tasks::Function;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::GbButton;

#[cfg(test)]
mod tests;
mod video;

enum Flow {
    Show,
    Display,
    ReturnCallback,
    FieldReturn(FieldReturn),
}
struct Data {
    init: u8,
    gfx: u8,
    main: u8,
}
struct PrintJob {
    name: String,
    national: bool,
    remaining: u8,
}
pub(crate) struct DiplomaScreen {
    pub(super) national: bool,
    flow: Flow,
    data: Option<Data>,
    task: Option<u8>,
    video: Option<video::Video>,
    printing: Option<PrintJob>,
}
impl DiplomaScreen {
    pub(super) fn ready(&self) -> bool {
        matches!(self.flow, Flow::Display)
            && self.data.as_ref().is_some_and(|d| d.main == 1)
            && self.task.is_some()
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":match self.flow {Flow::Show=>"Show",Flow::Display=>"Display",
            Flow::ReturnCallback=>"ReturnCallback",Flow::FieldReturn(_)=>"FieldReturn"},
            "national":self.national,"ready":self.ready(),"task":self.task,
            "init":self.data.as_ref().map(|d|d.init),"gfx":self.data.as_ref().map(|d|d.gfx),
            "main":self.data.as_ref().map(|d|d.main),
            "printing":self.printing.as_ref().map(|p|p.remaining),
            "palette_active":self.video.as_ref().is_some_and(|v|v.pal.active),
            "dma_pending":self.video.as_ref().is_some_and(|v|v.graphics_pending),
            "return_stage":match &self.flow {Flow::FieldReturn(r)=>Some(r.state),_=>None}})
    }
}

impl FireRedGame {
    #[cfg(test)]
    pub(crate) fn diploma_printing_fixture() -> Self {
        let mut game = Self::new("CeladonCity_Condominiums_3F").unwrap();
        game.player_name = "RED".into();
        game.open_diploma();
        for _ in 0..20 {
            game.update(&dotzuki_renderer::input::InputState::new());
            if game.diploma_callback_in_progress() {
                return game;
            }
        }
        panic!("declared diploma fixture never reached synchronous printing");
    }
    pub(super) fn open_diploma(&mut self) {
        // The special installs CB2 only. The old field callback, including
        // its waitstate/RunTasks/sprite tail, finishes before CB2_ShowDiploma.
        self.cut_quest_log_recording();
        self.script_lock = true;
        self.diploma_shown = true; // existing host bookkeeping, not a dex flag
        self.diploma = Some(DiplomaScreen {
            national: self.has_all_mons(),
            flow: Flow::Show,
            data: None,
            task: None,
            video: None,
            printing: None,
        });
    }
    pub(super) fn tick_diploma_owner(&mut self) {
        if self
            .diploma
            .as_ref()
            .is_some_and(|d| matches!(d.flow, Flow::Display))
        {
            self.tick_native_field_tasks();
            // CB2's palette tail still executes after Task_DiplomaExit frees
            // its state/window and installs the return callback.
            if !self.diploma_callback_in_progress() {
                if let Some(video) = self.diploma.as_mut().and_then(|d| d.video.as_mut()) {
                    video.pal.update();
                }
            }
            return;
        }
        let Some(mut host) = self.diploma.take() else {
            return;
        };
        match &mut host.flow {
            Flow::Show => {
                let mut old = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::BLACK,
                );
                self.draw(&mut old);
                self.reset_field_sprites();
                reset_field_palette_projection(self);
                self.native_field_tasks.reset();
                host.task = Some(
                    self.native_field_tasks
                        .pool
                        .create(Function::DiplomaInit, 0),
                );
                host.data = Some(Data {
                    init: 0,
                    gfx: 0,
                    main: 0,
                });
                host.video = Some(video::Video::new(old.data));
                host.flow = Flow::Display;
            }
            Flow::ReturnCallback => host.flow = Flow::FieldReturn(FieldReturn::diploma()),
            Flow::FieldReturn(returning) => {
                if returning.step(self) {
                    // The original warp-exit task does NOT enable the stopped
                    // script. Retire only its host admission record; no opcode
                    // after waitstate executes, and Native retains WAITING.
                    if !self.script_input_context_enabled() {
                        self.script_run = None;
                    }
                    return;
                }
            }
            Flow::Display => unreachable!("the live task pool owns this callback"),
        }
        self.diploma = Some(host);
    }
    pub(super) fn run_diploma_task(&mut self, id: u8) {
        let Some(mut host) = self.diploma.take() else {
            self.note_script_gap("Diploma task lost its scene");
            return;
        };
        if host.task != Some(id) || !matches!(host.flow, Flow::Display) {
            self.note_script_gap("Diploma task does not own this callback");
            self.diploma = Some(host);
            return;
        }
        let data = host.data.as_mut().expect("live diploma task data");
        let video = host.video.as_mut().expect("live diploma video");
        if let Some(job) = &mut host.printing {
            if job.remaining > 1 {
                job.remaining -= 1;
            } else if let Err(error) = video.print_text(&job.name, job.national) {
                self.note_script_gap(&error);
            } else {
                host.printing = None;
                data.init = data.init.wrapping_add(1);
            }
            self.diploma = Some(host);
            return;
        }
        match self.native_field_tasks.pool.slots[usize::from(id)].function {
            Function::DiplomaInit => {
                let mut advance = true;
                match data.init {
                    0 => video.vblank_enabled = false,
                    1 => {
                        video.init_screen();
                        self.native_free_field_message_windows();
                    }
                    2 => match data.gfx {
                        0 => {
                            data.gfx = 1;
                            advance = false;
                        }
                        1 => {
                            video.queue_graphics();
                            data.gfx = 2;
                            advance = false;
                        }
                        2 => {
                            if !video.graphics_pending {
                                data.gfx = 3;
                            }
                            advance = false;
                        }
                        _ => video.load_palette(),
                    },
                    3 => video.load_map(),
                    4 => {
                        host.national = self.has_all_mons();
                        video.scroll = if host.national { 256 } else { 0 };
                    }
                    5 => {
                        // The three immediate native printers run inside this
                        // same task/CB2, across VBlank. Retail RED/KANTO takes
                        // seven extra interrupts, LEAF/NATIONAL eight. The
                        // one-character NATIONAL sample finishes in seven;
                        // CPU sub-frame alignment can shift the adjacent
                        // callback by one interrupt (documented ROM samples).
                        let national = self.has_all_mons();
                        host.printing = Some(PrintJob {
                            name: self.player_name.clone(),
                            national,
                            remaining: 7 + u8::from(
                                national && self.player_name.chars().count() > 1,
                            ),
                        });
                        advance = false;
                    }
                    6 => video.copy_maps(),
                    7 => video.pal.begin(16, 0),
                    8 => video.vblank_enabled = true,
                    _ => {
                        if !video.pal.active {
                            self.sfx
                                .play_polled_fanfare_context(5, self.quest_log_state() == 2);
                            self.native_field_tasks.pool.slots[usize::from(id)].function =
                                Function::DiplomaInput;
                        }
                    }
                }
                if advance {
                    data.init = data.init.wrapping_add(1);
                }
            }
            Function::DiplomaInput => match data.main {
                0 => {
                    if self.sfx.wait_polled_fanfare() {
                        data.main = 1;
                    }
                }
                1 => {
                    if self
                        .native_field_message_keys()
                        .is_just_pressed(GbButton::A)
                    {
                        video.pal.begin(0, 16);
                        data.main = 2;
                    }
                }
                _ => {
                    if !video.pal.active {
                        self.native_field_tasks.pool.destroy(id);
                        host.task = None;
                        host.data = None;
                        host.flow = Flow::ReturnCallback;
                    }
                }
            },
            _ => self.note_script_gap("unexpected Diploma task function"),
        }
        self.diploma = Some(host);
    }
    pub(super) fn diploma_callback_in_progress(&self) -> bool {
        self.diploma.as_ref().is_some_and(|d| d.printing.is_some())
    }
    pub(super) fn finish_diploma_callback_frame(&mut self) {
        if self.diploma_callback_in_progress() {
            self.sfx.finish_interrupted_callback_frame();
        } else {
            self.tick_play_time();
            self.sfx.finish_frame();
        }
    }
    pub(crate) fn resume_diploma_callback(&mut self) -> bool {
        if !self.diploma_callback_in_progress() {
            return false;
        }
        self.advance_vblank_rng();
        self.sfx.begin_suspended_frame();
        self.tick_diploma_owner();
        self.finish_diploma_callback_frame();
        self.refresh_help_context();
        self.last_frame = super::Instant::now();
        true
    }
    pub(super) fn diploma_vblank(&mut self) {
        let Some(mut host) = self.diploma.take() else {
            return;
        };
        match &mut host.flow {
            Flow::FieldReturn(r) => r.vblank(self),
            _ => {
                if let Some(v) = &mut host.video {
                    v.vblank();
                }
            }
        }
        self.diploma = Some(host);
    }
    pub(super) fn draw_diploma(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = self.diploma.take() else {
            return false;
        };
        match &host.flow {
            Flow::Show => self.draw(fb),
            Flow::Display | Flow::ReturnCallback => host.video.as_ref().unwrap().draw(fb),
            Flow::FieldReturn(r) => {
                if r.state < 5 {
                    fb.clear(Rgba::BLACK);
                } else {
                    self.draw(fb);
                    super::field_tutor_game::blend_field(fb, r.visible);
                }
            }
        }
        self.diploma = Some(host);
        true
    }
}
