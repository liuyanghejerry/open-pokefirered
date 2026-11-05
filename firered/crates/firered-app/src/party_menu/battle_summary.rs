//! Read-only in-battle Summary visit. The parent owns party video and its
//! return callback; this owner runs Summary tasks and reports resource handoffs.
use crate::{
    battle::{MenuState, StartMenu},
    fade::{FadeColor, PaletteFade},
    sfx::SfxRequest,
    summary::Page,
    summary_transition::{MemberEvent, MemberSwitch, SetupEvent, SummarySetup},
};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{Mon, Pokedex};

#[derive(Clone, Copy, Debug)]
enum Flow {
    PartyOut,
    Setup(SummarySetup),
    EnterStart,
    WaitCry,
    ExitStart,
    ExitLink,
    ExitFade,
    PartyLoad,
    PartyIn,
    Member {
        old: usize,
        target: usize,
        task: MemberSwitch,
    },
}

pub(crate) enum Event {
    None,
    ReleaseParty,
    ReloadParty(usize),
    Finished(usize),
}

pub(crate) struct Summary {
    menu: StartMenu,
    flow: Option<Flow>,
    fade: Option<PaletteFade>,
    visible_party_fade: Option<PaletteFade>,
}

impl Summary {
    pub(crate) fn new(cursor: usize, speed: u8) -> Self {
        let mut menu = StartMenu::new(speed, true);
        menu.state = MenuState::Summary;
        menu.party_cursor = cursor;
        menu.summary_in_battle = true;
        menu.summary_move_cursors.show(false);
        let mut fade = PaletteFade::begin(-2, 0, 16, FadeColor::Black, false);
        let visible_party_fade = Some(fade);
        fade.tick(); // the originating party CB2's palette tail
        Self {
            menu,
            flow: Some(Flow::PartyOut),
            fade: Some(fade),
            visible_party_fade,
        }
    }

    fn cry(mon: &Mon, sounds: &mut Vec<SfxRequest>) {
        if let Some(mode) = firered_data::cries::summary_mode(mon) {
            let id =
                firered_data::cries::cry(&mon.species).map_or(crate::sfx::NO_CRY, |c| c.cry_id);
            sounds.push(SfxRequest::cry(id, mode, 0));
        }
    }

    pub(crate) fn update(
        &mut self,
        dex: &Pokedex,
        party: &[Mon],
        input: &InputState,
        sounds: &mut Vec<SfxRequest>,
    ) -> Event {
        if let Some(flow) = self.flow.take() {
            let mut next = Some(flow);
            let mut event = Event::None;
            let mut tick = false;
            let active = self.fade.as_ref().is_some_and(PaletteFade::active);
            match flow {
                Flow::PartyOut => {
                    if active {
                        tick = true;
                    } else {
                        self.fade = None;
                        next = Some(Flow::Setup(SummarySetup::new(
                            party[self.menu.party_cursor].summary_is_egg(),
                        )));
                        event = Event::ReleaseParty;
                    }
                }
                Flow::Setup(mut setup) => {
                    match setup.tick(false) {
                        SetupEvent::BeginFade => {
                            self.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
                            self.menu.summary_palette_fade = self.fade;
                        }
                        SetupEvent::Done => next = Some(Flow::EnterStart),
                        SetupEvent::Wait => {}
                    }
                    if !matches!(next, Some(Flow::EnterStart)) {
                        next = Some(Flow::Setup(setup));
                    }
                }
                Flow::EnterStart => {
                    next = Some(Flow::WaitCry);
                    tick = true;
                }
                Flow::WaitCry => {
                    if active {
                        tick = true;
                    } else {
                        Self::cry(&party[self.menu.party_cursor], sounds);
                        self.fade = None;
                        next = None;
                    }
                }
                Flow::ExitStart => {
                    self.fade = Some(PaletteFade::begin(0, 0, 16, FadeColor::Black, false));
                    self.menu.summary_palette_fade = self.fade;
                    next = Some(Flow::ExitLink);
                    tick = true;
                }
                Flow::ExitLink => {
                    next = Some(Flow::ExitFade);
                    tick = true;
                }
                Flow::ExitFade => {
                    if active {
                        tick = true;
                    } else {
                        sounds.push(SfxRequest::stop_cry_and_clear(true));
                        next = Some(Flow::PartyLoad);
                    }
                }
                Flow::PartyLoad => {
                    self.fade = Some(PaletteFade::begin(-2, 16, 0, FadeColor::Black, false));
                    self.visible_party_fade = self.fade;
                    next = Some(Flow::PartyIn);
                    event = Event::ReloadParty(self.menu.party_cursor);
                }
                Flow::PartyIn => {
                    if active {
                        tick = true;
                    } else {
                        self.fade = None;
                        next = None;
                        event = Event::Finished(self.menu.party_cursor);
                    }
                }
                Flow::Member {
                    old,
                    target,
                    mut task,
                } => {
                    match task.tick(false) {
                        MemberEvent::Stop => {
                            sounds.push(SfxRequest::stop_cry_and_clear(false));
                            self.menu.summary_cursor_row = 0;
                            self.menu.summary_swap = None;
                        }
                        MemberEvent::Read => self.menu.party_cursor = target,
                        MemberEvent::Recreate => Self::cry(&party[target], sounds),
                        MemberEvent::Done => next = None,
                        MemberEvent::Wait
                        | MemberEvent::Destroy
                        | MemberEvent::Clear
                        | MemberEvent::Copy => {}
                    }
                    if next.is_some() {
                        next = Some(Flow::Member { old, target, task });
                    }
                }
            }
            if tick {
                if let Some(fade) = &mut self.fade {
                    fade.tick();
                }
            }
            self.flow = next;
            return event;
        }
        let refs: Vec<_> = party.iter().collect();
        let mut sound_count = 0;
        let mut leave = false;
        if let Some(count) = self
            .menu
            .update_summary_generic_with_catalog(dex, input, &refs)
        {
            sound_count = count;
        } else if let Some(count) = self
            .menu
            .update_summary_details_with_catalog(dex, input, &refs, false)
        {
            sound_count = count;
        } else if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            let candidates: Vec<_> = if input.is_just_pressed(GbButton::Up) {
                (0..self.menu.party_cursor).rev().collect()
            } else {
                (self.menu.party_cursor + 1..party.len()).collect()
            };
            if let Some(target) = candidates
                .into_iter()
                .find(|&i| self.menu.summary_page == Page::Info || !party[i].is_egg)
            {
                self.flow = Some(Flow::Member {
                    old: self.menu.party_cursor,
                    target,
                    task: MemberSwitch::new(),
                });
                // The newly created same-priority member task runs this frame.
                return self.update(dex, party, input, sounds);
            }
        } else if input.is_just_pressed(GbButton::A) {
            if self.menu.summary_page == Page::Moves {
                self.menu.begin_summary_details_with_catalog(dex, &refs);
                sound_count = 1;
            } else if self.menu.summary_page == Page::Info {
                leave = true;
                sound_count = 1;
            }
        } else if input.is_just_pressed(GbButton::B) {
            leave = true;
        }
        for _ in 0..sound_count {
            sounds.push(SfxRequest::se(firered_data::sfx::SE_SELECT));
        }
        if leave {
            self.flow = Some(Flow::ExitStart);
        }
        Event::None
    }

    pub(crate) fn vblank(&mut self) {
        self.visible_party_fade = self.fade;
        self.menu.summary_palette_fade = self.fade;
    }

    pub(crate) fn party_video_active(&self) -> bool {
        matches!(self.flow, Some(Flow::PartyOut | Flow::PartyIn))
    }

    pub(crate) fn party_fade(&self) -> Option<&PaletteFade> {
        self.visible_party_fade.as_ref()
    }

    pub(crate) fn draw(
        &self,
        fb: &mut FrameBuffer,
        party: &[Mon],
        name: &str,
        trainer_id: u32,
    ) -> bool {
        match self.flow {
            Some(Flow::PartyOut | Flow::PartyIn) => return false,
            Some(Flow::Setup(_) | Flow::PartyLoad) => fb.clear(Rgba::BLACK),
            Some(Flow::Member { old, target, task }) => self
                .menu
                .draw_summary_member_switch(fb, party, old, target, task.step, name, trainer_id),
            _ => self.menu.draw_summary(fb, party, name, trainer_id),
        }
        true
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"flow": self.flow.map(|f|format!("{f:?}")), "cursor": self.menu.party_cursor,
            "page": format!("{:?}", self.menu.summary_page), "ready": self.flow.is_none()
                && self.menu.summary_flip.is_none() && self.menu.summary_details_transition.is_none()
                && self.menu.summary_move_refresh == 0,
            "move_cursor": self.menu.summary_cursor_row, "swap": self.menu.summary_swap,
            "fade": self.fade.map(|f|[f.bg_coeff(),f.obj_coeff()]),
            "visible_fade": self.visible_party_fade.map(|f|[f.bg_coeff(),f.obj_coeff()])})
    }
}
