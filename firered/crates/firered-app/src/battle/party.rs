//! Single-battle ChoosePokemon callback, native party video and Reshow return.
//! A response belongs to this visit until the battle's hardware fade retires.
use super::{sync_battle_pp_for_moves, Battle, BattlePhase, Step};
use crate::{
    battle_reshow::{Reshow, VBlank, Video as ReshowVideo},
    fade::{FadeColor, PaletteFade},
    field_tasks::FieldTasks,
    party_menu::{
        battle_summary::{Event as SummaryEvent, Summary},
        input::{SingleNavigation, CANCEL},
        video::Video,
    },
    sfx::SfxBus,
};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;
use firered_data::{Mon, Pokedex, TypeChart};

mod input;
#[cfg(test)]
pub(super) mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    BattleOut,
    PartyIn,
    Picking,
    PartyOut,
    ReturnCallback,
    BeginReshow,
    Reshow,
    BattleIn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purpose {
    Switch,
    Shift,
    Required,
    BatonPass,
}
#[derive(Clone, Copy, Debug)]
enum Response {
    Member(usize),
    Cancel,
}
enum Block {
    Trapped,
    Ability { raw: Vec<u8>, display: String },
}

pub(super) struct Menu {
    phase: Phase,
    purpose: Purpose,
    block: Option<Block>,
    party: Vec<Mon>,
    cursor: u8,
    navigation: SingleNavigation,
    action: Option<usize>,
    refusal: bool,
    response: Option<Response>,
    video: Option<Video>,
    summary: Option<Summary>,
    fade: Option<PaletteFade>,
    visible_fade: Option<PaletteFade>,
    reshow: Reshow,
    reshow_video: ReshowVideo,
    standalone: Option<Box<Standalone>>,
}

struct Standalone {
    tasks: FieldTasks,
    sfx: SfxBus,
}

impl Menu {
    fn create_video(&self, battle: &Battle, returning: bool) -> Video {
        let refs: Vec<_> = self.party.iter().collect();
        let build = if returning {
            Video::summary_return
        } else {
            Video::send_out
        };
        let mut video = build(
            firered_data::party_menu::Layout::Single,
            &refs,
            (self.cursor != CANCEL).then_some(usize::from(self.cursor)),
            battle
                .studio_icons
                .as_deref()
                .unwrap_or_else(|| firered_data::IconDb::shared()),
            battle
                .studio_items
                .as_deref()
                .unwrap_or_else(|| firered_data::ItemDb::shared()),
        );
        if matches!(self.purpose, Purpose::Switch | Purpose::Shift) {
            video.use_shift_actions();
        }
        video
    }

    fn close(&mut self, response: Response) {
        self.response = Some(response);
        self.phase = Phase::PartyOut;
        self.fade = Some(PaletteFade::begin(-2, 0, 16, FadeColor::Black, false));
        self.visible_fade = self.fade;
    }
}

impl Battle {
    /// The live battle and permanent party have different owners. A menu view
    /// overlays HP/PP/items without persisting Transform or temporary stats.
    fn single_party_view(&self) -> Vec<Mon> {
        let mut party = self.party.clone();
        if let Some(lead) = party.first_mut() {
            lead.hp = self.player.hp;
            lead.status = Some(self.player_status);
            lead.held_item = self.single_party_item(0);
            if !self.player_moves_are_transformed() {
                sync_battle_pp_for_moves(lead, &self.player.moves, Some(&self.studio_moves));
            }
        }
        party
    }

    pub(super) fn open_single_party(&mut self) {
        if self.single_party.is_some() || !self.native_reshow_supported() {
            return;
        }
        let purpose = if self.single_required_switch {
            Purpose::Required
        } else if matches!(self.script.get(self.script_pos), Some(Step::ChooseSingleShift)) {
            Purpose::Shift
        } else if self.single_baton_choice_pending() {
            Purpose::BatonPass
        } else {
            Purpose::Switch
        };
        let mut fade = PaletteFade::begin(0, 0, 16, FadeColor::Black, false);
        let visible_fade = Some(fade);
        fade.tick(); // CB2 after the command's immediate palette transfer
        self.single_party = Some(Box::new(Menu {
            phase: Phase::BattleOut,
            purpose,
            block: if purpose == Purpose::Switch {
                self.single_party_block()
            } else {
                None
            },
            party: self.single_party_view(),
            cursor: 0,
            navigation: Default::default(),
            action: None,
            refusal: false,
            response: None,
            video: None,
            summary: None,
            fade: Some(fade),
            visible_fade,
            reshow: Reshow::default(),
            reshow_video: ReshowVideo::default(),
            standalone: None,
        }));
    }

    /// Owns the selected CB2 for one visit. Game supplies its actual task and
    /// audio services; standalone callers below use the identical callback.
    pub(crate) fn single_party_frame(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        input: &InputState,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        seen: &[String],
        caught: &[String],
        readkeys: bool,
    ) -> bool {
        let Some(mut menu) = self.single_party.take() else {
            return false;
        };
        let mut battle_cb2 = false;
        let mut party_cb2 = false;
        let mut picking = false;
        let mut completed = false;
        match menu.phase {
            Phase::BattleOut => {
                battle_cb2 = true;
                if !menu.fade.as_ref().unwrap().active() {
                    tasks.reset(); // CB2_InitPartyMenu / ResetTasks
                    menu.video = Some(menu.create_video(self, false));
                    menu.fade = Some(PaletteFade::begin(-2, 16, 0, FadeColor::Black, false));
                    menu.visible_fade = menu.fade;
                    menu.phase = Phase::PartyIn;
                    battle_cb2 = false;
                }
            }
            Phase::PartyIn => {
                party_cb2 = true;
                if !menu.fade.as_ref().unwrap().active() {
                    menu.phase = Phase::Picking;
                    menu.fade = None;
                    picking = true;
                }
            }
            Phase::Picking => {
                party_cb2 = true;
                picking = true;
            }
            Phase::PartyOut => {
                party_cb2 = true;
                if !menu.fade.as_ref().unwrap().active() {
                    menu.phase = Phase::ReturnCallback;
                }
            }
            Phase::ReturnCallback => {
                menu.video = None;
                menu.phase = Phase::BeginReshow;
            }
            Phase::BeginReshow => {
                self.native_reshow_begin(&mut menu.reshow, &mut menu.reshow_video, tasks, sfx)
                    .expect("single party Reshow begin");
                menu.phase = Phase::Reshow;
            }
            Phase::Reshow => {
                if self
                    .native_reshow_callback(&mut menu.reshow, &mut menu.reshow_video, tasks, sfx)
                    .expect("single party Reshow resources")
                {
                    menu.phase = Phase::BattleIn;
                }
            }
            Phase::BattleIn => {
                battle_cb2 = true;
                if !self.native_reshow_fade_active() {
                    self.complete_single_party_response(
                        menu.purpose,
                        menu.response.expect("party response"),
                        dex,
                        chart,
                    );
                    completed = true;
                }
            }
        }
        if picking {
            if let Some(summary) = &mut menu.summary {
                match summary.update(dex, &menu.party, input, &mut self.pending_sfx) {
                    SummaryEvent::None => {}
                    SummaryEvent::ReleaseParty => menu.video = None,
                    SummaryEvent::ReloadParty(cursor) => {
                        menu.cursor = cursor as u8;
                        menu.navigation = Default::default();
                        menu.action = Some(0);
                        menu.video = Some(menu.create_video(self, true));
                        party_cb2 = false; // loading CB2 never recurses
                    }
                    SummaryEvent::Finished(cursor) => {
                        menu.cursor = cursor as u8;
                        menu.summary = None;
                        // The restored party task may process this frame's keys.
                        self.single_party_input(&mut menu, input, readkeys);
                    }
                }
            } else {
                self.single_party_input(&mut menu, input, readkeys);
            }
        }
        if battle_cb2 {
            self.native_menu_battle_cb2(input, tasks, sfx, &dex.growth(), seen, caught, None);
        }
        let party_visible = menu
            .summary
            .as_ref()
            .is_none_or(Summary::party_video_active);
        if party_cb2 && party_visible {
            if let Some(video) = &mut menu.video {
                for sound in video.run_text_tasks(input, sfx.native_se_playing()) {
                    apply_sound(sfx, sound);
                }
                video
                    .animate_and_build((menu.cursor != CANCEL).then_some(usize::from(menu.cursor)));
            }
        }
        if (battle_cb2 || party_cb2) && menu.summary.is_none() {
            if let Some(fade) = &mut menu.fade {
                fade.tick();
            }
        }
        for request in self.take_sfx_requests() {
            sfx.request(request);
        }
        if !completed {
            self.single_party = Some(menu);
        }
        true
    }

    pub(crate) fn single_party_vblank(&mut self) {
        if let Some(menu) = &mut self.single_party {
            if let Some(video) = &mut menu.video {
                video.vblank();
            }
            if let Some(summary) = &mut menu.summary {
                summary.vblank();
            }
            menu.visible_fade = menu.fade;
        }
    }

    pub(crate) fn single_party_battle_vblank(&self) -> bool {
        self.single_party.as_ref().is_none_or(|m| {
            m.phase == Phase::BattleOut
                || (m.phase == Phase::BattleIn && m.reshow_video.vblank == VBlank::Battle)
        })
    }

    pub(crate) fn battle_vblank_rng_active(&self) -> bool {
        !self.single_opening_initializing()
            && !(self.old_man && self.intro_frame == 0 && matches!(self.phase, BattlePhase::Intro))
            && !matches!(self.phase, BattlePhase::BagMenu)
            && self.dex_info.is_none()
    }

    pub(super) fn single_party_standalone(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        input: &InputState,
    ) -> bool {
        let Some(menu) = &mut self.single_party else {
            return false;
        };
        let mut host = menu.standalone.take().unwrap_or_else(|| {
            Box::new(Standalone {
                tasks: FieldTasks::default(),
                sfx: SfxBus::new(),
            })
        });
        self.single_party_vblank();
        if self.single_party_battle_vblank() {
            self.native_sendout_vblank();
        } else {
            self.native_reshow_global_dma();
        }
        self.single_party_frame(
            dex,
            chart,
            input,
            &mut host.tasks,
            &mut host.sfx,
            &[],
            &[],
            false,
        );
        if let Some(menu) = &mut self.single_party {
            menu.standalone = Some(host);
        }
        true
    }

    pub(super) fn draw_single_party(&self, fb: &mut FrameBuffer) -> bool {
        let Some(menu) = &self.single_party else {
            return false;
        };
        match menu.phase {
            Phase::BattleOut => return false,
            Phase::BeginReshow | Phase::Reshow => fb.clear(Rgba::BLACK),
            Phase::BattleIn => self.native_reshow_draw(fb),
            _ => {
                if let Some(summary) = &menu.summary {
                    let id = self.obedience.identity.as_ref().map_or(0, |(id, _)| *id);
                    if summary.draw(fb, &menu.party, &self.player_name, id) {
                        return true;
                    }
                }
                if let Some(video) = &menu.video {
                    let fade = menu
                        .summary
                        .as_ref()
                        .and_then(Summary::party_fade)
                        .or(menu.visible_fade.as_ref());
                    video.draw(fb, fade);
                } else {
                    fb.clear(Rgba::BLACK);
                }
            }
        }
        true
    }

    pub(super) fn single_party_out_fade(&self) -> Option<PaletteFade> {
        self.single_party
            .as_ref()
            .filter(|m| m.phase == Phase::BattleOut)
            .and_then(|m| m.visible_fade)
    }

    pub(super) fn single_party_leaving_action_menu(&self) -> bool {
        self.single_party
            .as_ref()
            .is_some_and(|m| m.phase == Phase::BattleOut && m.purpose == Purpose::Switch)
    }

    pub(super) fn single_party_cursor(&self) -> Option<usize> {
        self.single_party.as_ref().map(|m| {
            if m.cursor == CANCEL {
                6
            } else {
                usize::from(m.cursor)
            }
        })
    }

    pub(crate) fn single_party_debug(&self) -> Option<serde_json::Value> {
        let m = self.single_party.as_ref()?;
        Some(
            serde_json::json!({"phase":format!("{:?}",m.phase), "purpose":format!("{:?}",m.purpose),
            "cursor":m.cursor, "action":m.action, "refusal":m.refusal,
            "response":m.response.map(|r|format!("{r:?}")), "summary":m.summary.as_ref().map(Summary::debug),
            "reshow":[m.reshow.main_state,m.reshow.helper_state], "fade":m.fade.map(|f|[f.bg_coeff(),f.obj_coeff()]),
            "visible_fade":m.visible_fade.map(|f|[f.bg_coeff(),f.obj_coeff()]),
            "party":m.party.iter().map(|p|serde_json::json!({"species":p.species,"hp":p.hp,"moves":p.moves})).collect::<Vec<_>>(),
            "video":m.video.as_ref().map(Video::debug), "icons":m.video.as_ref().map(|v|v.sprites().debug())}),
        )
    }
}

fn apply_sound(sfx: &mut SfxBus, sound: crate::mail_message::Sound) {
    match sound {
        crate::mail_message::Sound::Bgm(id) => {
            sfx.bgm(id);
        }
        crate::mail_message::Sound::Se(id) => {
            sfx.play(id);
        }
        crate::mail_message::Sound::PauseMusic => {
            sfx.pause_bgm();
        }
        crate::mail_message::Sound::ResumeMusic => {
            sfx.resume_bgm();
        }
    }
}
