//! Summary for single battles and field menus.

use super::*;

/// StatusToAilment's original ordering (pokemon_summary_screen.c:3470).
/// Confusion is volatile, and a zero-turn Sleep value has no primary bit.
pub(crate) fn summary_ailment(mon: &Mon) -> u8 {
    use firered_data::StatusCondition as S;
    if mon.hp == 0 { return 7; }
    match mon.status {
        Some(S::Poison) => 1,
        Some(S::Paralysis) => 2,
        Some(S::Sleep(n)) if n != 0 => 3,
        Some(S::Freeze) => 4,
        Some(S::Burn) => 5,
        _ if mon.pokerus_active() => 6,
        _ => 0,
    }
}

/// The four existing summary slots use their own PP Up bonuses.
pub(crate) fn summary_move_rows(mon: Option<&Mon>) -> Vec<crate::summary::MoveRow> {
    summary_move_rows_with_catalog(Pokedex::shared(), mon)
}

pub(crate) fn summary_move_rows_with_catalog(dex: &Pokedex, mon: Option<&Mon>) -> Vec<crate::summary::MoveRow> {
    (0..4)
        .map(|i| match mon.and_then(|m| m.moves.get(i)) {
            Some((name, cur)) => {
                let mv = dex.move_(name);
                crate::summary::MoveRow {
                    name: mv.and_then(|data| data.display_name.clone().or(data.display.clone())).unwrap_or_else(|| name.clone()),
                    cur_pp: *cur,
                    max_pp: mv.map(|mv| crate::bag_use::max_pp_with_bonus(
                        mv.pp, mon.and_then(|m| m.pp_ups.get(i)).copied().unwrap_or(0)))
                        .unwrap_or(0),
                    type_id: mv.map(|mv| mv.type_id).unwrap_or(255),
                    power: mv.map(|mv| mv.power as u16).unwrap_or(0),
                    accuracy: mv.map(|mv| mv.accuracy as u16).unwrap_or(0),
                    desc: mv.and_then(|data| data.description.as_deref()).or_else(|| firered_data::summary::move_text(name))
                        .unwrap_or("")
                        .to_string(),
                }
            }
            None => crate::summary::MoveRow {
                name: "-".to_string(),
                cur_pp: 0,
                max_pp: 0,
                type_id: 255,
                power: 0,
                accuracy: 0,
                desc: String::new(),
            },
        })
        .collect()
}

/// ChooseMove's max PP is calculated from the live battler's own bonuses.
/// Generate it when drawing so switches and temporary moves cannot leave an
/// opening-battle cache behind (battle_main.c:3173).
pub(crate) fn move_window_info(dex: &Pokedex, mon: &Mon) -> Vec<(u8, String)> {
    mon.moves.iter().enumerate().map(|(slot, (name, _))| {
        let data = dex.move_(name);
        (data.map(|m| crate::bag_use::max_pp_with_bonus(
            m.pp, mon.pp_ups.get(slot).copied().unwrap_or(0))).unwrap_or(0),
         data.map(|m| m.move_type.clone()).unwrap_or_else(|| "TYPE_NORMAL".into()))
    }).collect()
}

/// The summary opened in `PSS_MODE_SELECT_MOVE`
/// (`ShowSelectMovePokemonSummaryScreen`): it teaches `name` to member
/// `target`, and `item` is the bag item the lesson came from — `None` for a
/// level-up learn, which consumes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MoveSelect {
    pub target: usize,
    pub name: String,
    pub item: Option<String>,
    pub purpose: MovePurpose,
}

/// Why the summary is in `PSS_MODE_SELECT_MOVE`: what its answer means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MovePurpose {
    /// A bag item (TM/HM) is teaching the move: the pick goes through the
    /// bag's own `finish_move_choice` (`MenuAction::MoveChosen`).
    Bag,
    /// A level-up learn: the pick places the queued move
    /// (`MenuAction::LearnMove`, or `SkipLearn` to give it up).
    Learn,
    /// The MOVE DELETER (`PSS_MODE_FORGET_MOVE`): the pick just names the
    /// slot to delete (`MenuAction::ForgetMove`).
    Forget,
}

/// A page flip in flight (`PokeSum_FlipPages`): the summary screen's two page
/// layers slide over each other for twelve frames, then the incoming page's
/// windows are printed and the flip is over.
#[derive(Clone, Copy)]
pub(crate) struct SummaryFlip {
    /// The page the flip left.
    pub from: crate::summary::Page,
    /// True for a backward (LEFT) flip: its incoming page slides in from the
    /// right, where a forward one slides the outgoing page off to the right.
    pub back: bool,
    /// Frames since the key press; 0 is the press' own frame (the ROM's task
    /// starts on the next one, so its frame 1 is this 0).
    pub frame: u8,
}

/// Normal field-party SUMMARY callbacks. Show/Return/Load are separate CB2
/// handoffs, not extra iterations of the preceding screen's task.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FieldSummaryFlow {
    PartyOut,
    Show,
    Setup(crate::summary_transition::SummarySetup),
    EnterStart,
    WaitCry,
    Member { old: usize, target: usize, task: crate::summary_transition::MemberSwitch },
    ExitStart,
    ExitLink,
    ExitFade,
    PartyReturn,
    PartyLoad,
    PartyPopup,
    PartyIn,
}

impl FieldSummaryFlow {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::PartyOut => "party_to_summary",
            Self::Show | Self::Setup(_) => "summary_loading",
            Self::EnterStart | Self::WaitCry => "summary_enter",
            Self::Member { .. } => "summary_switch",
            Self::ExitStart | Self::ExitLink | Self::ExitFade => "summary_to_party",
            Self::PartyReturn => "party_return",
            Self::PartyLoad => "party_loading",
            Self::PartyPopup | Self::PartyIn => "party_enter",
        }
    }
}

impl StartMenu {

    pub(crate) fn update_field_summary_flow(&mut self, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) -> bool {
        self.update_field_summary_flow_with_catalog(Pokedex::shared(), party, sfx)
    }

    pub(crate) fn update_field_summary_flow_with_catalog(&mut self, dex: &Pokedex, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) -> bool {
        use FieldSummaryFlow as F;
        use crate::summary_transition::{MemberEvent as M, SetupEvent as E};
        let Some(flow) = self.field_summary_flow.take() else { return false; };
        let active = self.summary_palette_fade.as_ref().is_some_and(|f| f.active());
        let mut next = Some(flow);
        let mut tick = false;
        if matches!(flow, F::PartyOut | F::PartyPopup) || (matches!(flow, F::PartyIn) && active) {
            self.party_age = self.party_age.wrapping_add(1);
        }
        match flow {
            F::PartyOut => {
                if active { tick = true; }
                else { self.summary_palette_fade = None; next = Some(F::Show); }
            }
            F::Show => {
                // CB2_ShowPokemonSummaryScreen -> ShowPokemonSummaryScreen
                // only installs CB2_SetUpPSS; its step 0 is next callback.
                self.state = MenuState::Summary;
                self.party_page_open = false;
                self.summary_page = crate::summary::Page::Info;
                self.summary_flip = None;
                self.summary_vblank_dma_budget = true;
                self.summary_swap = None;
                self.summary_cursor_row = 0;
                self.summary_blink = 0;
                self.summary_move_refresh = 0;
                self.summary_detail_row = None;
                self.summary_hm_warning = 0;
                self.summary_pick_row = 0;
                self.summary_move_cursors = crate::summary_move_details::MoveCursors::default();
                self.summary_details_transition = None;
                self.summary_details_view = None;
                self.summary_generic_view = None;
                self.summary_queued_flip = None;
                self.summary_portrait_clock = None;
                let egg = party.get(self.party_cursor).is_some_and(|m| m.summary_is_egg());
                next = Some(F::Setup(crate::summary_transition::SummarySetup::new(egg)));
            }
            F::Setup(mut setup) => {
                // Converted assets are resident; no DMA copy is outstanding.
                match setup.tick(false) {
                    E::BeginFade => {
                        self.summary_portrait_clock = party.get(self.party_cursor)
                            .map(|m| crate::summary::sprites::PortraitClock::for_mon(m));
                        self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(
                            0, 16, 0, crate::fade::FadeColor::Black, false));
                    }
                    E::Done => next = Some(F::EnterStart),
                    E::Wait => {},
                }
                if !matches!(next, Some(F::EnterStart)) { next = Some(F::Setup(setup)); }
            }
            // CB2_RunPokemonSummaryScreen: RunTasks, then UpdatePaletteFade.
            F::EnterStart => { next = Some(F::WaitCry); tick = true; }
            F::WaitCry => {
                if active { tick = true; }
                else {
                    if let Some(mon) = party.get(self.party_cursor) {
                        if let Some(mode) = firered_data::cries::summary_mode(mon) {
                            sfx.cry(&mon.species, mode, 0);
                        }
                    }
                    self.summary_palette_fade = None;
                    next = None; // This callback returns without handling input.
                }
            }
            F::Member { old, target, mut task } => {
                match task.tick(false) {
                    M::Stop => {
                    sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(false));
                        self.summary_cursor_row = 0;
                        self.summary_swap = None;
                    }
                    M::Read => self.party_cursor = target,
                    M::Destroy => self.summary_portrait_clock = None,
                    M::Recreate => {
                        self.summary_portrait_clock = party.get(target)
                            .map(|m| crate::summary::sprites::PortraitClock::for_mon(m));
                        if let Some(mon) = party.get(target) {
                            if let Some(mode) = firered_data::cries::summary_mode(mon) {
                                sfx.cry(&mon.species, mode, 0);
                            }
                        }
                    }
                    M::Done => next = None,
                    M::Wait | M::Clear | M::Copy => {},
                }
                if next.is_some() { next = Some(F::Member { old, target, task }); }
            }
            F::ExitStart => {
                self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(
                    0, 0, 16, crate::fade::FadeColor::Black, false));
                next = Some(F::ExitLink);
                tick = true;
            }
            F::ExitLink => { next = Some(F::ExitFade); tick = true; }
            F::ExitFade => {
                if active { tick = true; }
                else {
                    sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(true));
                    self.summary_portrait_clock = None;
                    self.summary_palette_fade = None;
                    next = Some(F::PartyReturn);
                }
            }
            F::PartyReturn => {
                // CB2_ReturnToPartyMenuFromSummaryScreen -> InitPartyMenu.
                // LastViewedMonIndex is already our current party_cursor.
                self.sub_cursor = 0;
                self.party_layout_cursor = crate::mailbox_party_input::Cursor::new();
                if self.party_cursor >= party.len() { self.party_cursor = 0; }
                self.message.clear();
                next = Some(F::PartyLoad);
            }
            F::PartyLoad => {
                // CB2_InitPartyMenu loops resident loaders through stage 22.
                // The rebuilt icon is first animated on the next callback.
                self.party_age = 0;
                self.party_page_open = true;
                self.state = MenuState::Party;
                self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(
                    -2, 16, 0, crate::fade::FadeColor::Black, false));
                next = Some(F::PartyPopup);
            }
            F::PartyPopup => {
                // Task_TryCreateSelectionWindow has no fade gate or SE.
                // Its replacement input handler runs on the next callback.
                self.state = MenuState::MonMenu;
                self.sub_cursor = 0;
                next = Some(F::PartyIn);
                tick = true;
            }
            F::PartyIn => {
                if active { tick = true; }
                else {
                    self.summary_palette_fade = None;
                    return false; // Party's handler accepts input this callback.
                }
            }
        }
        if matches!(flow, F::EnterStart | F::WaitCry | F::Member { .. }
            | F::ExitStart | F::ExitLink | F::ExitFade) {
            self.animate_summary_portrait();
        }
        if tick {
            if let Some(fade) = self.summary_palette_fade.as_mut() { fade.tick(); }
        }
        self.field_summary_flow = next;
        true
    }

    pub(crate) fn animate_summary_portrait(&mut self) {
        if let Some(clock) = self.summary_portrait_clock.as_mut() { clock.tick(); }
    }

    pub(crate) fn summary_selection_state(&self) -> crate::summary_move_details::NormalSelection {
        crate::summary_move_details::NormalSelection {
            cursor: self.summary_cursor_row, picked: self.summary_pick_row,
            swapping: self.summary_swap.is_some(),
        }
    }

    pub(crate) fn summary_move_mask(&self, mon: Option<&Mon>) -> [bool; 5] {
        let mut mask = [false; 5];
        for (i, slot) in mask.iter_mut().take(4).enumerate() {
            *slot = mon.and_then(|m| m.moves.get(i))
                .is_some_and(|m| !m.0.is_empty() && m.0 != "NONE");
        }
        mask[4] = self.move_select.as_ref().is_some_and(|s|
            s.purpose != MovePurpose::Forget && !s.name.is_empty() && s.name != "NONE");
        mask
    }

    pub(crate) fn summary_animate_cursors(&mut self) {
        self.summary_move_cursors.animate(self.summary_page == crate::summary::Page::MovesInfo,
            self.summary_selection_state());
        self.summary_blink = self.summary_move_cursors.red_counter as u8;
        if let Some(view) = self.summary_details_view.as_mut() {
            let c = self.summary_move_cursors;
            view.set_cursors(c.red_row, c.red_visible, c.blue_row, c.blue_visible);
            view.commit_vblank();
        }
    }

    pub(crate) fn begin_summary_details(&mut self, party: &[&Mon]) {
        self.begin_summary_details_with_catalog(Pokedex::shared(), party)
    }

    pub(crate) fn begin_summary_details_with_catalog(&mut self, dex: &Pokedex, party: &[&Mon]) {
        let text = self.summary_text_with_catalog(dex, party.get(self.party_cursor).copied(), "", 0);
        self.summary_details_view = Some(Box::new(crate::summary::DetailsView::new(true, &text)));
        self.summary_page = crate::summary::Page::MovesInfo;
        self.summary_details_transition = Some(crate::summary_move_details::DetailsTransition::new(true, 0));
        self.summary_move_refresh = 0;
        self.summary_animate_cursors();
    }

    /// Full FromInfo/BackOut tasks and the normal selected-move task. Return
    /// Some even on an input-locked callback, with the original PlaySE count.
    pub(crate) fn update_summary_details(&mut self, input: &InputState, party: &[&Mon], can_swap: bool) -> Option<u8> {
        self.update_summary_details_with_catalog(Pokedex::shared(), input, party, can_swap)
    }

    pub(crate) fn update_summary_details_with_catalog(&mut self, dex: &Pokedex, input: &InputState, party: &[&Mon], can_swap: bool) -> Option<u8> {
        use crate::summary_move_details::{MoveAction, TransitionEvent};
        if let Some(mut task) = self.summary_details_transition.take() {
            let text = self.summary_text_with_catalog(dex, party.get(self.party_cursor).copied(), "", 0);
            let event = task.tick(false);
            if let TransitionEvent::Step(step) = event {
                if let Some(view) = self.summary_details_view.as_mut() {
                    view.apply_transition_step(task.entering, step, &text);
                }
                if task.entering && step == 2 { self.summary_move_cursors.show(false); }
                if task.entering && step == 10 { self.summary_move_cursors.show(true); }
                if !task.entering && step == 6 { self.summary_move_cursors.show(false); }
            }
            task.vblank();
            if let Some(view) = self.summary_details_view.as_mut() {
                view.set_slide(task.entering, task.hofs, task.flipping);
            }
            self.summary_animate_cursors();
            if event == TransitionEvent::Done {
                if !task.entering { self.summary_details_view = None; }
            } else { self.summary_details_transition = Some(task); }
            return Some(0);
        }
        if self.summary_page != crate::summary::Page::MovesInfo { return None; }
        let mon = party.get(self.party_cursor).copied();
        if self.summary_details_view.is_none() {
            self.summary_details_view = Some(Box::new(crate::summary::DetailsView::new(false,
                &self.summary_text_with_catalog(dex, mon, "", 0))));
        }
        if self.summary_move_refresh > 0 {
            let text = self.summary_text_with_catalog(dex, mon, "", 0);
            if self.summary_move_refresh == 2 {
                // State2 buffers RAM after the live mon mutation. Its graphics
                // remain the previous pane until state3's next upload.
                if let Some(view) = self.summary_details_view.as_mut() { view.buffer_refresh(&text); }
            } else {
                if let Some(view) = self.summary_details_view.as_mut() { view.commit_refresh(); }
                self.summary_detail_row = Some(self.summary_cursor_row);
            }
            self.summary_move_refresh -= 1;
            self.summary_animate_cursors();
            return Some(0);
        }
        let mut selected = self.summary_selection_state();
        let result = selected.input(self.summary_move_mask(mon), input, can_swap, false);
        self.summary_cursor_row = selected.cursor;
        self.summary_pick_row = selected.picked;
        self.summary_swap = selected.swapping.then_some(selected.picked);
        match result.action {
            MoveAction::Refresh | MoveAction::Swap { .. } => {
                self.summary_move_refresh = 2;
                // The cached graphics continue showing the old detail row.
                self.summary_detail_row = None;
                if let MoveAction::Swap { from, to } = result.action {
                    self.request = Some(MenuAction::SwapMoves(self.party_cursor, from, to));
                }
            }
            MoveAction::Return => {
                self.summary_page = crate::summary::Page::Moves;
                self.summary_move_cursors.show(false);
                // Preserve the committed CANCEL / selected detail pane through
                // the source's return task; do not reconstruct from reset row0.
                self.summary_details_transition = Some(crate::summary_move_details::DetailsTransition::new(false, 1));
            }
            MoveAction::None => {}
        }
        self.summary_animate_cursors();
        Some(result.select_sounds)
    }

    /// Task_GenericFlip child callbacks plus its source same-direction queue.
    /// Fifteen callbacks include the input callback; frame14 destroys the task.
    pub(crate) fn update_summary_generic(&mut self, input: &InputState, party: &[&Mon]) -> Option<u8> {
        self.update_summary_generic_with_catalog(Pokedex::shared(), input, party)
    }

    pub(crate) fn update_summary_generic_with_catalog(&mut self, dex: &Pokedex, input: &InputState, party: &[&Mon]) -> Option<u8> {
        use crate::summary::Page;
        use GbButton::*;
        if let Some(mut flip) = self.summary_flip {
            // The first child-creation callback is Info.state3 and reads no
            // input. Thereafter IsPageFlipInput checks RIGHT before LEFT;
            // a retained request is consumed before the inhibition gate.
            if flip.frame > 0 {
                let queued = if self.summary_queued_flip == Some(false) {
                    self.summary_queued_flip = None; Some(false)
                } else if !flip.back && input.is_just_pressed(Right) { Some(false) }
                else if self.summary_queued_flip == Some(true) {
                    self.summary_queued_flip = None; Some(true)
                } else if flip.back && input.is_just_pressed(Left) { Some(true) }
                else { None };
                if let Some(back) = queued { self.summary_queued_flip = Some(back); }
            }
            flip.frame += 1;
            let frame = flip.frame;
            let dma_budget = self.summary_vblank_dma_budget;
            let step = if dma_budget {
                match frame {
                    3 => Some(0),
                    4..=5 => Some(frame - 3),
                    6 => Some(3),
                    9 => Some(4),
                    10 => Some(5),
                    14 => Some(6),
                    15 => Some(7),
                    16 => Some(8),
                    21 => Some(9),
                    _ => None,
                }
            } else {
                match frame {
                    1..=6 => Some(frame - 1), 10 => Some(6),
                    11..=14 => Some(frame - 4), _ => None,
                }
            };
            let step7_text = (step == Some(7)).then(|| {
                self.summary_text_with_catalog(dex, party.get(self.party_cursor).copied(), "", 0)
            });
            if let Some(view) = self.summary_generic_view.as_mut() {
                if dma_budget && flip.back && frame == 5 {
                    view.set_vblank_header_only();
                }
                if let Some(step) = step {
                    if let Some(text) = step7_text.as_ref() {
                        view.apply_generic_step(step, text);
                    } else {
                        view.apply_generic_step_non_text(step);
                    }
                }
                let slide_start = if dma_budget { 10 } else { 6 };
                let moved = if frame < slide_start { 0 } else { (u16::from(frame - (slide_start - 1)) * 60).min(240) };
                view.set_generic_slide(if flip.back {240 - moved} else {moved}, 0);
                view.commit_vblank();
            }
            self.summary_animate_cursors();
            let end_frames = if dma_budget { 22 } else { crate::summary::FLIP_FRAMES };
            if frame + 1 >= end_frames {
                self.summary_flip = None;
                self.summary_generic_view = None;
            } else { self.summary_flip = Some(flip); }
            return Some(0);
        }
        if self.summary_page == Page::MovesInfo || self.summary_details_transition.is_some() { return None; }
        if party.get(self.party_cursor).is_some_and(|m| m.summary_is_egg()) { return None; }
        let direction = if self.summary_queued_flip == Some(false) {
            self.summary_queued_flip = None; Some(false)
        } else if input.is_just_pressed(Right) { Some(false) }
        else if self.summary_queued_flip == Some(true) {
            self.summary_queued_flip = None; Some(true)
        } else if input.is_just_pressed(Left) { Some(true) }
        else { None };
        let Some(back) = direction else { return None; };
        let to = match (self.summary_page, back) {
            (Page::Info, false) | (Page::Moves, true) => Page::Skills,
            (Page::Skills, false) => Page::Moves, (Page::Skills, true) => Page::Info,
            _ => self.summary_page,
        };
        if to == self.summary_page { return Some(0); }
        let from = self.summary_page;
        self.summary_generic_view = Some(Box::new(crate::summary::GenericPageView::new_generic(from, to, back,
            &self.summary_text_with_catalog(dex, party.get(self.party_cursor).copied(), "", 0))));
        self.summary_flip = Some(SummaryFlip {from, back, frame:0});
        self.summary_page = to;
        self.summary_details_view = None;
        self.summary_animate_cursors();
        Some(1)
    }

    /// Actual Show/setup callers use Internal ownership. Evolution's existing
    /// setup/fades remain its owner and adopt the source input task at state2.
    pub(crate) fn begin_move_selection(&mut self, external: bool) {
        use crate::summary_move_details::Mode;
        use crate::summary_selection::SelectionTask;
        let mode = if self.move_select.as_ref().is_some_and(|s| s.purpose == MovePurpose::Forget) {
            Mode::ForgetMove
        } else { Mode::SelectMove };
        self.summary_page = crate::summary::Page::MovesInfo;
        self.summary_cursor_row = 0;
        self.summary_pick_row = 0;
        self.summary_swap = None;
        self.summary_move_refresh = 0;
        self.summary_detail_row = None;
        self.summary_hm_warning = 0;
        self.summary_flip = None;
        self.summary_queued_flip = None;
        self.summary_details_transition = None;
        self.summary_details_view = None;
        self.summary_generic_view = None;
        self.field_summary_flow = None;
        self.summary_selection_external = external;
        self.summary_selection_return = None;
        self.summary_move_cursors = crate::summary_move_details::MoveCursors::default();
        self.summary_selection_setup = (!external).then(|| crate::summary_transition::SummarySetup::new(false));
        self.summary_portrait_clock = None;
        self.summary_selection_task = Some(if external { SelectionTask::external(mode, 0, 0) } else { SelectionTask::new(mode) });
        if external { self.summary_move_cursors.show(true); }
        else { self.summary_palette_fade = None; }
    }

    /// Original Summary state2 writes 8005 when A/B is accepted, before its
    /// exit fade. The field caller owns that variable; expose only the latch.
    pub(crate) fn summary_selection_latched_answer(&self) -> Option<usize> {
        self.summary_selection_task.as_ref().and_then(|task| task.answer)
    }

    pub(crate) fn finish_summary_selection(&mut self, select: MoveSelect, row: usize) {
        self.move_select = None;
        self.summary_selection_task = None;
        self.summary_selection_setup = None;
        self.summary_selection_return = None;
        self.summary_details_view = None;
        self.summary_palette_fade = None;
        self.summary_hm_warning = 0;
        self.message.clear();
        if row < 4 {
            self.request = Some(match select.purpose {
                MovePurpose::Bag => MenuAction::MoveChosen(select.target, row),
                MovePurpose::Learn => MenuAction::LearnMove(select.target, row),
                MovePurpose::Forget => MenuAction::DeleteMovePick(Some(row)),
            });
        } else {
            self.move_ctx = None;
            self.state = if select.purpose == MovePurpose::Bag {MenuState::Bag} else {MenuState::Root};
            self.request = match select.purpose {
                MovePurpose::Bag => None,
                MovePurpose::Learn => Some(MenuAction::SkipLearn(select.target)),
                MovePurpose::Forget => Some(MenuAction::DeleteMovePick(None)),
            };
        }
    }

    pub(crate) fn update_summary_selection(&mut self, input: &InputState, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) {
        self.update_summary_selection_with_catalog(Pokedex::shared(), input, party, sfx)
    }

    pub(crate) fn update_summary_selection_with_catalog(&mut self, dex: &Pokedex, input: &InputState, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) {
        use crate::summary_selection::{SelectionEvent as E, SelectionTask};
        if let Some((select, row)) = self.summary_selection_return.take() {
            self.finish_summary_selection(select, row);
            return;
        }
        if let Some(mut setup) = self.summary_selection_setup.take() {
            let stage = setup.step;
            let event = setup.tick(false);
            if event == crate::summary_transition::SetupEvent::BeginFade {
                self.summary_portrait_clock = party.get(self.party_cursor)
                    .map(|m| crate::summary::sprites::PortraitClock::for_mon(m));
                self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(0, 16, 0, crate::fade::FadeColor::Black, false));
            }
            if stage == 15 { self.summary_move_cursors.show(true); }
            if event != crate::summary_transition::SetupEvent::Done { self.summary_selection_setup = Some(setup); }
            return; // Setup owns this callback; RunTasks begins next callback.
        }
        let Some(select) = self.move_select.clone() else { return; };
        let mon = party.get(self.party_cursor).copied();
        if self.summary_portrait_clock.is_none() {
            self.summary_portrait_clock = mon.map(crate::summary::sprites::PortraitClock::for_mon);
        }
        if self.summary_details_view.is_none() {
            self.summary_details_view = Some(Box::new(crate::summary::DetailsView::new(false, &self.summary_text_with_catalog(dex, mon, "", 0))));
        }
        let mut task = self.summary_selection_task.take().unwrap_or_else(|| {
            let mode = if select.purpose == MovePurpose::Forget {crate::summary_move_details::Mode::ForgetMove}
                else {crate::summary_move_details::Mode::SelectMove};
            SelectionTask::external(mode, self.summary_cursor_row, self.summary_pick_row)
        });
        let mut hm = [false;4];
        for (i, slot) in hm.iter_mut().enumerate() {
            *slot = mon.and_then(|m| m.moves.get(i)).is_some_and(|m| crate::bag_use::is_summary_hm_move_name(&m.0));
        }
        let palette_active = self.summary_palette_fade.as_ref().is_some_and(|f| f.active());
        let result = task.tick(input, self.summary_move_mask(mon), hm, palette_active, false);
        self.summary_cursor_row = task.cursor;
        self.summary_pick_row = task.picked;
        self.summary_swap = task.swapping.then_some(task.picked);
        for _ in 0..result.select_sounds { sfx.play(firered_data::sfx::SE_SELECT); }
        if result.failure_sound { sfx.play(firered_data::sfx::SE_FAILURE); self.summary_hm_warning = 1; }
        match result.event {
            E::BeginFadeIn => self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(0,16,0,crate::fade::FadeColor::Black,false)),
            E::BeginFadeOut => self.summary_palette_fade = Some(crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false)),
            E::PlayCry => {
                if let Some(mon) = mon { if let Some(mode) = firered_data::cries::summary_mode(mon) { sfx.cry(&mon.species, mode, 0); } }
            }
            E::Buffer => {
                self.summary_hm_warning = 0;
                self.summary_detail_row = Some(self.summary_cursor_row);
                let text = self.summary_text_with_catalog(dex, mon, "", 0);
                if let Some(view) = self.summary_details_view.as_mut() { view.buffer_refresh(&text); }
            }
            E::Upload => {
                if let Some(view) = self.summary_details_view.as_mut() { view.commit_refresh(); }
                self.summary_detail_row = Some(self.summary_cursor_row);
            }
            E::HmWarning => {
                self.summary_hm_warning = 2;
                if let Some(view) = self.summary_details_view.as_mut() { view.buffer_hm_warning(); view.commit_hm_warning(); }
            }
            E::Destroy => {
                self.summary_portrait_clock = None;
                sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(true));
                self.summary_selection_return = Some((select, result.answer.unwrap_or(4)));
                self.summary_selection_task = None;
                self.summary_details_view = None;
                return; // Freed screen: saved caller runs next main callback.
            }
            E::Answer => {
                self.animate_summary_portrait();
                let view = self.summary_details_view.take();
                self.finish_summary_selection(select, result.answer.unwrap_or(4));
                self.summary_details_view = view;
                return; // External evolution caller owns fade/cry/cleanup.
            }
            E::None => {}
        }
        self.summary_selection_task = Some(task);
        if !self.summary_selection_external {
            if let Some(fade) = self.summary_palette_fade.as_mut() { fade.tick(); }
        }
        self.animate_summary_portrait();
        self.summary_animate_cursors();
    }

    pub(crate) fn update_normal_summary(&mut self, input: &InputState, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) {
        self.update_normal_summary_with_catalog(Pokedex::shared(), input, party, sfx)
    }

    pub(crate) fn update_normal_summary_with_catalog(&mut self, dex: &Pokedex, input: &InputState, party: &[&Mon], sfx: &mut crate::sfx::SfxBus) {
        use crate::summary::Page;
        use GbButton::*;
        if self.summary_portrait_clock.is_none() {
            self.summary_portrait_clock = party.get(self.party_cursor)
                .map(|m| crate::summary::sprites::PortraitClock::for_mon(m));
        }
        if let Some(sounds) = self.update_summary_generic_with_catalog(dex, input, party) {
            for _ in 0..sounds { sfx.play(firered_data::sfx::SE_SELECT); }
            self.animate_summary_portrait();
            return;
        }
        if let Some(sounds) = self.update_summary_details_with_catalog(dex, input, party, !self.summary_in_battle) {
            for _ in 0..sounds { sfx.play(firered_data::sfx::SE_SELECT); }
            self.animate_summary_portrait();
            return;
        }
        if input.is_just_pressed(Up) || input.is_just_pressed(Down) {
            let candidates: Vec<_> = if input.is_just_pressed(Up) {
                (0..self.party_cursor).rev().collect()
            } else { (self.party_cursor+1..party.len()).collect() };
            if let Some(target) = candidates.into_iter().find(|&i|
                self.summary_page == Page::Info || !party[i].is_egg) {
                self.field_summary_flow = Some(FieldSummaryFlow::Member {
                    old: self.party_cursor, target, task: crate::summary_transition::MemberSwitch::new(),
                });
                // Newly inserted priority-zero task runs later in RunTasks.
                self.update_field_summary_flow_with_catalog(dex, party, sfx);
                return; // Member's AnimateSprites already ran this callback.
            }
        } else if input.is_just_pressed(A) {
            if self.summary_page == Page::Info {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.field_summary_flow = Some(FieldSummaryFlow::ExitStart);
            } else if self.summary_page == Page::Moves {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.begin_summary_details_with_catalog(dex, party);
            }
        } else if input.is_just_pressed(B) {
            self.field_summary_flow = Some(FieldSummaryFlow::ExitStart);
        }
        // Task_InputHandler_Info does not handle START.
        self.animate_summary_portrait();
    }

    pub(crate) fn summary_text<'a>(&self,mon:Option<&'a Mon>,owner_name:&str,owner_id:u32)->crate::summary::PageText<'a> {
        self.summary_text_with_catalog(Pokedex::shared(), mon, owner_name, owner_id)
    }

    pub(crate) fn summary_text_with_catalog<'a>(&self,dex:&Pokedex,mon:Option<&'a Mon>,owner_name:&str,owner_id:u32)->crate::summary::PageText<'a> {
        crate::summary::PageText {
                    capture_ball: mon.map(crate::ball_anim::BallKind::from_mon).unwrap_or(crate::ball_anim::BallKind::Poke),
                    in_battle: self.summary_in_battle,
                    mode: match self.move_select.as_ref().map(|select| select.purpose) {
                        Some(MovePurpose::Forget) => crate::summary_move_details::Mode::ForgetMove,
                        Some(_) => crate::summary_move_details::Mode::SelectMove,
                        None => crate::summary_move_details::Mode::Normal,
                    },
                    name: mon.map(|m| m.display_name()).unwrap_or(""),
                    species_name: mon.map(|m| dex.species_label(&m.species).to_owned()).unwrap_or_default(),
                    level: mon.map(|m| m.level).unwrap_or(0),
                    female: mon.and_then(|m| {
                        // BufferMonInfo omits the separate gender symbol when
                        // the unmodified Nidoran name already contains it.
                        let species_name = firered_data::pokedex::species_display_name(&m.species);
                        if matches!(m.species.as_str(), "NIDORAN_F" | "NIDORAN_M") && m.display_name() == species_name {
                            None
                        } else {
                            m.female
                        }
                    }),
                    shiny: mon.map(|m| m.shiny).unwrap_or(false),
                    status_ailment: mon.map(summary_ailment).unwrap_or(0),
                    markings: mon.map(|m| m.markings).unwrap_or(0),
                    pokerus: mon.map(|m| m.pokerus).unwrap_or(0),
                    pokeball: mon.map(|m| m.pokeball).unwrap_or(4),
                    portrait_pose: self.summary_portrait_clock.map(|c| c.pose()).unwrap_or_default(),
                    trainer_memo: mon.map(|m| crate::summary::memo::for_mon(m, owner_id, owner_name)),
                    dex_no: mon
                        .and_then(|m| dex.national_no(&m.species))
                        .map(|n| format!("{:03}", n))
                        .unwrap_or_default(),
                    types: mon
                        .map(|m| {
                            m.type_ids
                                .iter()
                                .filter_map(|id| dex.type_name(*id))
                                .collect::<Vec<_>>()
                                .join("/")
                        })
                        .unwrap_or_default(),
                    type_ids: mon.map(|m| m.type_ids.clone()).unwrap_or_default(),
                    ot_name: mon.map(|m| m.ot_name.clone()).unwrap_or_default(),
                    ot_female: mon.and_then(|m| m.ot_female),
                    met_place: mon.map(|m| m.met_place.clone()).unwrap_or_default(),
                    met_level: mon.map(|m| m.met_level).unwrap_or(0),
                    nature: mon
                        .map(|m| {
                            firered_data::growth::NATURE_NAMES
                                .get(m.nature as usize)
                                .copied()
                                .unwrap_or("HARDY")
                                .to_string()
                        })
                        .unwrap_or_default(),
                    ot_id: mon.map(|m| u32::from(m.ot_id as u16)).unwrap_or(0),
                    item: mon
                        .and_then(|m| {
                            let id = m.held_item.as_deref()?;
                            if id == "ENIGMA_BERRY" {
                                if let Some(e) = m.enigma_berry.as_deref().filter(|e| e.is_valid()) {
                                    return Some(e.display_name());
                                }
                            }
                            Some(id.replace('_', " "))
                        })
                        .unwrap_or_else(|| "NONE".to_string()),
                    // The SKILLS page's numbers (`BufferMonSkills`): the HP
                    // pair, the five stats, the EXP total, the points left to
                    // the next level and the ability line. The mon's EXP sits
                    // at its level's band start unless something moved it.
                    hp: mon.map(|m| m.hp).unwrap_or(0),
                    max_hp: mon.map(|m| m.max_hp).unwrap_or(0),
                    stats: mon
                        .map(|m| [m.attack, m.defense, m.sp_atk, m.sp_def, m.speed])
                        .unwrap_or([0; 5]),
                    exp: mon.map(|m| m.exp).unwrap_or(0),
                    exp_to_next: mon
                        .map(|m| {
                            let growth = dex.growth();
                            growth
                                .exp_for_level(&m.species, m.level.saturating_add(1))
                                .saturating_sub(m.exp)
                        })
                        .unwrap_or(0),
                    exp_in_level: mon
                        .map(|m| {
                            let growth = dex.growth();
                            m.exp
                                .saturating_sub(growth.exp_for_level(&m.species, m.level))
                        })
                        .unwrap_or(0),
                    exp_band: mon
                        .map(|m| {
                            let growth = dex.growth();
                            growth
                                .exp_for_level(&m.species, m.level.saturating_add(1))
                                .saturating_sub(growth.exp_for_level(&m.species, m.level))
                        })
                        .unwrap_or(0),
                    ability: mon.map(|m|firered_data::studio_abilities::get_for(m).map(|a|a.name.clone()).or_else(||firered_data::authored_abilities::get_for(m).map(|a|a.display.clone())).unwrap_or_else(||m.ability.as_deref().map(firered_data::studio_abilities::display_name).unwrap_or_default())).unwrap_or_default(),
                    ability_desc: mon.and_then(|m|firered_data::studio_abilities::get_for(m).map(|a|a.description.as_str()).or_else(||firered_data::authored_abilities::get_for(m).map(|a|a.description.as_str())).or_else(||m.ability.as_deref().and_then(firered_data::summary::ability_text))).unwrap_or("").to_string(),
                    // An EGG's INFO page: its hatch-time line counts the
                    // cycles left (the ROM keeps them in the egg's friendship
                    // field), and its own memo replaces the trainer memo.
                    is_egg: mon.is_some_and(Mon::summary_is_egg),
                    egg_origin: mon.map(|m| firered_data::summary_egg::for_mon(m, owner_id, owner_name)).unwrap_or_default(),
                    egg_cycles_left: mon
                        .map(|m| if m.is_bad_egg { u8::MAX } else { m.egg_steps.min(u16::from(u8::MAX)) as u8 })
                        .unwrap_or(0),
                    // The KNOWN MOVES page's rows (`BufferMonMoveI`): the
                    // mon's own slots, padded to four with the ROM's "-"
                    // placeholder (whose PP the ROM does not print).
                    moves: summary_move_rows_with_catalog(dex, mon),
                    // `PSS_MODE_SELECT_MOVE`: the move being learned rides in
                    // the fifth slot, its own base PP for both figures
                    // (`BufferMonMoveI`'s `i >= 4` branch).
                    extra_move: self.move_select.as_ref().filter(|s| s.purpose != MovePurpose::Forget)
                        .map(|s| s.name.as_str()).map(|name| {
                        let mv = dex.move_(name);
                        crate::summary::MoveRow {
                            name: mv.and_then(|data| data.display_name.clone().or(data.display.clone())).unwrap_or_else(|| name.to_string()),
                            cur_pp: mv.map(|mv| mv.pp).unwrap_or(0),
                            max_pp: mv.map(|mv| mv.pp).unwrap_or(0),
                            type_id: mv.map(|mv| mv.type_id).unwrap_or(255),
                            power: mv.map(|mv| mv.power as u16).unwrap_or(0),
                            accuracy: mv.map(|mv| mv.accuracy as u16).unwrap_or(0),
                            desc: mv.and_then(|data| data.description.as_deref()).or_else(|| firered_data::summary::move_text(name))
                                .unwrap_or("")
                                .to_string(),
                        }
                    }),
                    // The cursor sits where the player left it
                    // (`sMoveSelectionCursorPos`) and blinks while a move is
                    // held (`SpriteCB_MoveSelectionCursor`'s 60-frame toggle).
                    move_cursor_visible: self.summary_move_cursors.red_visible,
                    move_swap_row: self.summary_swap,
                    move_cursor_row: self.summary_cursor_row,
                    hm_warning:self.summary_hm_warning==2,
                    move_detail_row:if self.move_select.is_some() || self.summary_move_refresh > 0 {self.summary_detail_row} else {None},
                }
    }
    pub(crate) fn draw_summary_member_switch(&self,fb:&mut FrameBuffer,party:&[Mon],old:usize,target:usize,step:u8,owner_name:&str,owner_id:u32) {
        self.draw_summary_member_switch_with_catalog(Pokedex::shared(), firered_data::IconDb::shared(), fb, party, old, target, step, owner_name, owner_id)
    }

    pub(crate) fn draw_summary_member_switch_with_catalog(&self, dex: &Pokedex, icons: &firered_data::IconDb,fb:&mut FrameBuffer,party:&[Mon],old:usize,target:usize,step:u8,owner_name:&str,owner_id:u32) {
        let old_mon=&party[old];let new_mon=&party[target];let old_text=self.summary_text_with_catalog(dex, Some(old_mon),owner_name,owner_id);let new_text=self.summary_text_with_catalog(dex, Some(new_mon),owner_name,owner_id);
        crate::summary::draw_member_switch_with_icons(icons, fb,if old_mon.summary_is_egg() {"EGG"} else {&old_mon.species},old_mon.personality,&old_text,if new_mon.summary_is_egg() {"EGG"} else {&new_mon.species},new_mon.personality,&new_text,self.summary_page,step);
    }

    pub(crate) fn draw_summary(&self,fb:&mut FrameBuffer,party:&[Mon],owner_name:&str,owner_id:u32) {
        self.draw_summary_with_catalog(Pokedex::shared(), firered_data::IconDb::shared(), fb, party, owner_name, owner_id)
    }

    pub(crate) fn draw_summary_with_catalog(&self, dex: &Pokedex, icons: &firered_data::IconDb,fb:&mut FrameBuffer,party:&[Mon],owner_name:&str,owner_id:u32) {
                if self.summary_selection_setup.is_some() || self.summary_selection_return.is_some() {
                    fb.clear(Rgba::BLACK);
                    return;
                }
                let mon = party.get(self.party_cursor);
                let species = match mon {
                    Some(m) if m.summary_is_egg() => "EGG",
                    Some(m) => m.species.as_str(),
                    None => "",
                };
                let personality = mon.map(|m| m.personality).unwrap_or(0);
                if let Some(view) = self.summary_generic_view.as_ref() {
                    let pose = self.summary_portrait_clock.map(|c| c.pose()).unwrap_or_default();
                    let memo = if view.needs_live_memo() {
                        mon.map(|m| crate::summary::memo::for_mon(m, owner_id, owner_name))
                    } else {
                        None
                    };
                    view.draw_live_with_icons(
                        icons,
                        fb,
                        species,
                        personality,
                        pose,
                        memo.as_ref(),
                        self.summary_palette_fade.as_ref(),
                    );
                    return;
                }
                let text=self.summary_text_with_catalog(dex, mon,owner_name,owner_id);
                if let Some(view) = self.summary_details_view.as_ref() {
                    if let Some(fade) = self.summary_palette_fade.as_ref() { view.draw_faded_with_icons(icons, fb, species, personality, &text, fade); }
                    else { view.draw_with_icons(icons, fb, species, personality, &text); }
                } else if let Some(fade) = self.summary_palette_fade.as_ref() {
                    crate::summary::draw_palette_faded_with_icons(icons, fb, species, personality, &text, self.summary_page, fade);
                } else { crate::summary::draw_with_icons(icons, fb, species, personality, &text, self.summary_page); }
    }

    pub(crate) fn draw_field_summary_flow(&self, fb: &mut FrameBuffer, party: &[Mon], owner_name: &str, owner_id: u32) -> bool {
        self.draw_field_summary_flow_with_catalog(Pokedex::shared(), firered_data::IconDb::shared(), fb, party, owner_name, owner_id)
    }

    pub(crate) fn draw_field_summary_flow_with_catalog(&self, dex: &Pokedex, icons: &firered_data::IconDb, fb: &mut FrameBuffer, party: &[Mon], owner_name: &str, owner_id: u32) -> bool {
        use FieldSummaryFlow as F;
        let Some(flow) = self.field_summary_flow else { return false; };
        match flow {
            F::Member { old, target, task } => {
                self.draw_summary_member_switch_with_catalog(dex, icons, fb, party, old, target, task.step, owner_name, owner_id);
            }
            F::Show | F::Setup(_) | F::PartyReturn | F::PartyLoad => fb.clear(Rgba::BLACK),
            F::PartyOut | F::PartyPopup | F::PartyIn => {
                let refs: Vec<_> = party.iter().collect();
                let rows = self.field_party_actions(&refs);
                let labels: Vec<_> = rows.iter().map(|(label, _)| label.as_str()).collect();
                // The chosen action window is removed before CursorCB_Summary.
                // The original "Do what with this POKéMON?" message remains.
                let action = if matches!(flow, F::PartyIn) {
                    crate::party_menu::ActionMenu::rows(&labels, self.sub_cursor)
                } else { crate::party_menu::ActionMenu::rows(&[], 0) };
                let screen = crate::party_menu::PartyScreen {
                    party: &refs, slot_id: Some(self.party_cursor), on_field: &[],
                    age: self.party_age, message: "", action_menu: Some(action),
                    move_window: None, field_move_desc: None,
                };
                if let Some(fade) = self.summary_palette_fade.as_ref() {
                    crate::party_menu::draw_palette_faded_with_icons(icons, fb, firered_data::party_menu::Layout::Single, &screen, fade);
                } else { crate::party_menu::draw_with_icons(icons, fb, firered_data::party_menu::Layout::Single, &screen); }
            }
            _ => return false, // Summary's renderer owns its own BG/OBJ fade.
        }
        true
    }
}
