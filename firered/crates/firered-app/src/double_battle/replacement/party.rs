//! PlayerHandleChoosePokemon → party CB2 → Reshow → WaitForMonSelection.
//! The response is retained until BattleMainCB2 and its hardware fade finish.
use super::*;
use crate::double_battle::{selection::BENCH_CANCEL, state::RequiredSummaryFlow};
use crate::{
    battle_reshow::{Reshow, VBlank, Video},
    fade::{FadeColor, PaletteFade},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::Growth;
mod choice;
use choice::{Purpose, Response};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Requested,
    BattleOut,
    PartyIn,
    Picking,
    PartyOut,
    ReturnCallback,
    BeginReshow,
    Reshow,
    BattleIn,
}

pub(super) struct Menu {
    phase: Phase,
    purpose: Purpose,
    response: Option<Response>,
    fade: Option<PaletteFade>,
    visible_fade: Option<PaletteFade>,
    visible_summary_fade: Option<PaletteFade>,
    visible_battle_bg: u8,
    reshow: Reshow,
    video: Video,
    battle_cb2: bool,
    party_cb2: bool,
    party: Option<crate::party_menu::video::Video>,
}

impl DoubleBattle {
    pub(in crate::double_battle) fn open_required_party_transition(&mut self, hide: bool) {
        if !self.replacement.connected {
            return;
        }
        let id = battler_index(Side::Player, self.forced_replacement_slot.unwrap());
        self.open_party_transition(Purpose::Replacement, hide.then_some(id));
    }

    fn open_party_transition(&mut self, purpose: Purpose, hide: Option<usize>) {
        assert!(self.replacement.menu.is_none());
        if self.replacement.scene().is_none() {
            self.replacement.menu_scene = Some(self.create_replacement_scene(hide));
        }
        self.replacement.menu = Some(Box::new(Menu {
            phase: Phase::Requested,
            purpose,
            response: None,
            fade: None,
            visible_fade: None,
            visible_summary_fade: None,
            visible_battle_bg: 0,
            reshow: Reshow::default(),
            video: Video::default(),
            battle_cb2: true,
            party_cb2: false,
            party: None,
        }));
    }

    /// Called after the native seed/old controller pass, before CB2's palette
    /// update. A still-running entry palette task must release its own fade.
    pub(crate) fn required_party_begin_fade(&mut self) {
        let Some(menu) = &mut self.replacement.menu else {
            return;
        };
        if menu.phase != Phase::Requested {
            return;
        }
        let scene = self
            .replacement
            .active
            .as_mut()
            .map(|r| &mut r.scene)
            .or(self.replacement.menu_scene.as_mut())
            .or(self.replacement.idle_scene.as_mut())
            .unwrap();
        if scene.seed.is_some() || scene.task_pending || scene.owner.state.exec_mask != 0 {
            return;
        }
        if scene
            .owner
            .palettes
            .begin_normal(u32::MAX, 0, 0, 16, FadeColor::Black)
        {
            menu.phase = Phase::BattleOut;
        }
    }

    pub(in crate::double_battle) fn required_party_input_ready(&self) -> bool {
        self.replacement
            .menu
            .as_ref()
            .is_none_or(|m| m.phase == Phase::Picking)
    }

    pub(in crate::double_battle) fn defer_required_party_selection(
        &mut self,
        index: usize,
    ) -> bool {
        if self.replacement.menu.is_none() { return false; }
        self.close_party_with_response(Response::Member(index));
        true
    }

    fn close_party_with_response(&mut self, response: Response) {
        let menu = self.replacement.menu.as_mut().expect("party response owner");
        assert_eq!(menu.phase, Phase::Picking);
        menu.response = Some(response);
        menu.phase = Phase::PartyOut;
        menu.fade = Some(PaletteFade::begin(-2, 0, 16, FadeColor::Black, false));
        // BeginNormalPaletteFade's immediate PLTT transfer precedes the
        // ordinary party UpdatePaletteFade at this frame's callback tail.
        menu.visible_fade = menu.fade;
    }

    /// True means this callback consumed the frame. Picking delegates only
    /// to the existing required-party input/summary owner, never the battle.
    pub(crate) fn required_party_callback(
        &mut self,
        dex: &Pokedex,
        chart: &firered_data::TypeChart,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        let Some(mut menu) = self.replacement.menu.take() else {
            return false;
        };
        let mut consumed = true;
        menu.battle_cb2 = false;
        menu.party_cb2 = false;
        match menu.phase {
            Phase::Requested => menu.battle_cb2 = true,
            Phase::BattleOut => {
                if self.replacement.scene().unwrap().owner.palettes.active() {
                    menu.battle_cb2 = true;
                } else {
                    // OpenPartyMenuToChooseMon installs CB2_InitPartyMenu in
                    // CB1. Its resident ShowPartyMenu loaders complete in the
                    // same CB2; no synthetic number of loading frames.
                    assert!(tasks.pool.slots.iter().all(|t| !t.active));
                    tasks.reset();
                    self.bench_t = 0;
                    menu.party = Some(self.create_required_party_video(false, menu.purpose.is_switch()));
                    menu.fade = Some(PaletteFade::begin(-2, 16, 0, FadeColor::Black, false));
                    menu.visible_fade = menu.fade;
                    menu.phase = Phase::PartyIn;
                }
            }
            Phase::PartyIn => {
                menu.party_cb2 = true;
                if !menu.fade.as_ref().unwrap().active() {
                    menu.phase = Phase::Picking;
                    consumed = false;
                } else {
                    self.bench_t = self.bench_t.saturating_add(1);
                }
            }
            Phase::Picking => {
                menu.party_cb2 = true;
                consumed = false;
            }
            Phase::PartyOut => {
                menu.party_cb2 = true;
                self.bench_t = self.bench_t.saturating_add(1);
                if !menu.fade.as_ref().unwrap().active() {
                    // Task_ClosePartyMenuAndSetCB2 restores the field order
                    // here. The menu has used a view of that order throughout.
                    menu.phase = Phase::ReturnCallback;
                }
            }
            Phase::ReturnCallback => {
                menu.party = None;
                menu.phase = Phase::BeginReshow;
            }
            Phase::BeginReshow => {
                let scene = &mut self.replacement.scene_mut().unwrap().owner;
                scene.palettes.published.fill(0);
                menu.reshow
                    .begin(&mut reshow::Resources {
                        battle: self,
                        tasks,
                        sfx,
                        growth,
                        seen,
                        caught,
                        video: &mut menu.video,
                    })
                    .expect("double required party Reshow begin");
                menu.phase = Phase::Reshow;
            }
            Phase::Reshow => {
                if menu
                    .reshow
                    .callback(&mut reshow::Resources {
                        battle: self,
                        tasks,
                        sfx,
                        growth,
                        seen,
                        caught,
                        video: &mut menu.video,
                    })
                    .expect("double required party Reshow resources")
                {
                    // case 20 installs BattleMainCB2; it does not recurse.
                    menu.phase = Phase::BattleIn;
                }
            }
            Phase::BattleIn => {
                menu.battle_cb2 = true;
                if !self.replacement.scene().unwrap().owner.palettes.active() {
                    self.complete_party_response(menu.purpose, menu.response.expect("ChoosePokemon response"), dex, chart);
                    return true;
                }
            }
        }
        self.replacement.menu = Some(menu);
        consumed
    }

    pub(crate) fn required_party_runs_battle(&self) -> bool {
        self.replacement.menu.as_ref().is_none_or(|m| m.battle_cb2)
    }

    fn create_required_party_video(&self, returning_from_summary: bool, shift: bool) -> crate::party_menu::video::Video {
        let order = self.bench_order();
        let party: Vec<_> = order.iter().map(|&slot| &self.player_party[slot]).collect();
        let build = if returning_from_summary { crate::party_menu::video::Video::summary_return }
            else { crate::party_menu::video::Video::send_out };
        let mut video = build(
            firered_data::party_menu::Layout::Double, &party,
            (self.cursor != BENCH_CANCEL).then_some(self.cursor),
            self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),
            self.studio_items.as_deref().unwrap_or_else(||firered_data::ItemDb::shared()),
        );
        if shift { video.use_shift_actions(); }
        video
    }

    pub(in crate::double_battle) fn reload_required_party_video(&mut self) {
        if self.replacement.menu.is_none() { return; }
        let party = self.create_required_party_video(true, self.ordinary_party_slot().is_some());
        let menu = self.replacement.menu.as_mut().unwrap();
        menu.party = Some(party);
        // CB2_InitPartyMenu finishes loading, but never recurses into the
        // newly installed CB2_UpdatePartyMenu in the same frame.
        menu.party_cb2 = false;
    }

    pub(in crate::double_battle) fn release_required_party_video(&mut self) {
        if let Some(menu) = &mut self.replacement.menu { menu.party = None; }
    }

    pub(crate) fn required_party_video_tail(&mut self) {
        let party_screen = self.required_summary.is_none()
            || matches!(self.required_summary_flow, Some(RequiredSummaryFlow::PartyOut));
        if !party_screen { return; }
        if let Some(menu) = &mut self.replacement.menu {
            if menu.party_cb2 {
                if let Some(party) = &mut menu.party {
                    party.animate_and_build((self.cursor != BENCH_CANCEL).then_some(self.cursor));
                }
            }
        }
    }

    pub(crate) fn required_party_text_tasks(&mut self, input: &dotzuki_renderer::input::InputState, se_playing: bool)
        -> Vec<crate::mail_message::Sound>
    {
        let party_screen = self.required_summary.is_none()
            || matches!(self.required_summary_flow, Some(RequiredSummaryFlow::PartyOut));
        if !party_screen { return Vec::new(); }
        if let Some(menu) = &mut self.replacement.menu {
            if menu.party_cb2 {
                if let Some(party) = &mut menu.party { return party.run_text_tasks(input, se_playing); }
            }
        }
        Vec::new()
    }

    pub(in crate::double_battle) fn required_party_video_mut(&mut self) -> Option<&mut crate::party_menu::video::Video> {
        self.replacement.menu.as_mut()?.party.as_mut()
    }

    pub(in crate::double_battle) fn required_party_refuse(&mut self, index: usize, reason: crate::party_menu::video::Refusal) {
        if let Some(menu) = &mut self.replacement.menu {
            if let Some(party) = &mut menu.party { party.refuse(&self.player_party[index], reason, self.text_speed); }
        }
    }

    pub(in crate::double_battle) fn publish_summary_party_fade_begin(&mut self, fade: PaletteFade) {
        // BeginNormalPaletteFade copies its immediate first pass to PLTT;
        // later UpdatePaletteFade passes wait for the actual VBlank.
        if let Some(menu) = &mut self.replacement.menu { menu.visible_summary_fade = Some(fade); }
    }

    pub(in crate::double_battle) fn required_party_sprites(&self)
        -> Option<&crate::party_menu::sprites::PartySprites>
    {
        self.replacement.menu.as_ref()?.party.as_ref().map(|party| party.sprites())
    }

    pub(in crate::double_battle) fn required_party_video(&self)
        -> Option<&crate::party_menu::video::Video>
    {
        // Authored layouts permit arbitrary pixel origins. They retain their
        // existing renderer until they can use native window tile placement.
        if crate::studio_ui::party_menu().is_some() { return None; }
        self.replacement.menu.as_ref()?.party.as_ref()
    }

    pub(crate) fn required_party_palette_tail(&mut self) {
        if let Some(menu) = &mut self.replacement.menu {
            if menu.party_cb2 {
                if let Some(fade) = &mut menu.fade {
                    fade.tick();
                }
            }
        }
    }

    pub(super) fn required_party_vblank(&mut self) {
        let battle_bg = self
            .replacement
            .scene()
            .and_then(|s| s.owner.palettes.fade)
            .map_or(0, |f| f.bg_coeff());
        if let Some(menu) = &mut self.replacement.menu {
            if let Some(party) = &mut menu.party { party.vblank(); }
            menu.visible_fade = menu.fade;
            menu.visible_summary_fade = self.required_summary_fade;
            menu.visible_battle_bg = battle_bg;
        }
    }

    pub(in crate::double_battle) fn required_party_battle_vblank(&self) -> bool {
        self.replacement.menu.as_ref().is_none_or(|m| {
            matches!(m.phase, Phase::Requested | Phase::BattleOut)
                || (m.phase == Phase::BattleIn && m.video.vblank == VBlank::Battle)
        })
    }

    pub(in crate::double_battle) fn required_party_fade(&self) -> Option<&PaletteFade> {
        let menu = self.replacement.menu.as_ref()?;
        menu.visible_summary_fade.as_ref().or(menu.visible_fade.as_ref())
    }

    pub(in crate::double_battle) fn required_party_transition_phase(&self) -> Option<&'static str> {
        self.replacement.menu.as_ref().and_then(|m| match m.phase {
            Phase::Requested | Phase::BattleOut => Some("battle_to_party"),
            Phase::PartyIn => Some("party_enter"),
            Phase::Picking => None,
            Phase::PartyOut | Phase::ReturnCallback => Some("party_to_battle"),
            Phase::BeginReshow | Phase::Reshow => Some("battle_reshow"),
            Phase::BattleIn => Some("battle_enter"),
        })
    }

    pub(in crate::double_battle) fn draw_required_party_transition(
        &self,
        fb: &mut dotzuki_engine::render::FrameBuffer,
    ) -> bool {
        use dotzuki_engine::render::Rgba;
        let Some(menu) = &self.replacement.menu else {
            return false;
        };
        match menu.phase {
            Phase::Requested | Phase::BattleOut | Phase::BattleIn => {
                fb.clear(Rgba::BLACK);
                let owner = &self.replacement.scene().unwrap().owner;
                if owner.sprites.published_oam.is_empty() {
                    self.draw_field(fb);
                } else {
                    owner.draw_objects(fb);
                }
                if matches!(menu.phase, Phase::Requested | Phase::BattleOut) {
                    // The current printer/window remains BG0 during the
                    // outbound fade. Its RGBA view reads the same BG bank.
                    let mut layer = dotzuki_engine::render::FrameBuffer::new(
                        dotzuki_engine::render_config::RenderConfig::new(240, 160),
                        Rgba::new(0, 0, 0, 0),
                    );
                    self.draw_message_frame(&mut layer);
                    let coefficient = menu.visible_battle_bg;
                    for (i, pixel) in layer.data.chunks_exact(4).enumerate() {
                        if pixel[3] != 0 {
                            fb.set_pixel(
                                (i % 240) as u32,
                                (i / 240) as u32,
                                crate::fade::blend_rgb(
                                    Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]),
                                    FadeColor::Black,
                                    coefficient,
                                ),
                            );
                        }
                    }
                }
                true
            }
            Phase::BeginReshow | Phase::Reshow => {
                fb.clear(Rgba::BLACK);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn required_party_debug(&self) -> Option<serde_json::Value> {
        let menu = self.replacement.menu.as_ref()?;
        let scene = self.replacement.scene()?;
        Some(serde_json::json!({
            "phase": format!("{:?}", menu.phase),
            "purpose": format!("{:?}", menu.purpose),
            "cursor": self.cursor,
            "rows": self.bench_order().into_iter().map(|index| {
                let mon = self.slot_party_index.iter().position(|&i| i == index)
                    .map(|slot| &self.player[slot].mon).unwrap_or(&self.player_party[index]);
                serde_json::json!({"index": index, "sp": mon.species,
                    "hp": mon.hp, "max": mon.max_hp, "is_egg": mon.is_egg,
                    "eligible": self.player_bench_candidate(index)})
            }).collect::<Vec<_>>(),
            "selected": menu.response.and_then(|r| match r {Response::Member(i)=>Some(i),Response::Cancel=>None}),
            "cancelled": matches!(menu.response, Some(Response::Cancel)),
            "action_cursor": self.required_action_cursor, "refusal": self.required_refusal,
            "reshow": [menu.reshow.main_state, menu.reshow.helper_state],
            "battle_cb2": menu.battle_cb2, "party_cb2": menu.party_cb2,
            "fade_active": scene.owner.palettes.active(),
            "mon_sprites": scene.owner.state.mon_sprites,
            "mon_count": scene.owner.sprites.slots.iter().filter(|s| s.in_use && s.image_bank.is_some()).count(),
            "party_indexes": scene.owner.state.party_indexes,
            "behind_substitute": scene.owner.state.behind_substitute,
            "forms": scene.owner.state.forms,
            "visible_fade": menu.visible_fade.map(|f| [f.bg_coeff(), f.obj_coeff()]),
            "summary_fade": self.required_summary_fade.map(|f| [f.bg_coeff(), f.obj_coeff()]),
            "visible_summary_fade": menu.visible_summary_fade.map(|f| [f.bg_coeff(), f.obj_coeff()]),
            "icons": menu.party.as_ref().map(|party| party.sprites().debug()),
            "backgrounds": menu.party.as_ref().map(|party| party.debug()),
        }))
    }
}
