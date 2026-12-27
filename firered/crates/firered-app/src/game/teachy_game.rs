//! Item/SELECT and nested callback ownership for the six original TV programs.
use super::teachy_party::TeachyParty;
use super::*;
use crate::fade::{FadeColor, FastBlackFade, PaletteFade as NativeFade};
use crate::storage_item_bag::teachy::TeachyBag;
use crate::teachy_demo::{Kind, Outcome};
use crate::teachy_tv::{Course, Effect, GraphicsOp, Inputs, ReturnTo, TeachyTv};
use crate::teachy_tv_render::TeachyTvGraphics;

enum BattleExit {
    Cancel(NativeFade),
    Natural(FastBlackFade),
}
impl BattleExit {
    fn tick(&mut self) {
        match self {
            Self::Cancel(f) => {
                f.tick();
            }
            Self::Natural(f) => f.tick(),
        }
    }
    fn active(&self) -> bool {
        match self {
            Self::Cancel(f) => f.active(),
            Self::Natural(f) => f.active(),
        }
    }
}

#[cfg(test)]
#[path = "../teachy_game_tests.rs"]
mod tests;
pub(super) struct TeachyOwner {
    tv: TeachyTv,
    graphics: TeachyTvGraphics,
    entry: Option<NativeFade>,
    returning: Option<(i8, Option<NativeFade>)>,
    text: Option<BattleLearnPage>,
    text_se_left: u32,
    battle: Option<Box<Battle>>,
    battle_started: bool,
    battle_exit: Option<BattleExit>,
    reshow: Option<crate::teachy_transition::PokedudeReshow>,
    transition: Option<crate::teachy_transition::TeachyTransition>,
    bag: Option<TeachyBag>,
    party: Option<TeachyParty>,
    demo_party: Vec<firered_data::Mon>,
    demo_bag: firered_data::Bag,
}

impl FireRedGame {
    #[inline(never)]
    pub(super) fn begin_teachy_tv(&mut self, return_to: ReturnTo) {
        if self.teachy_tv.is_some() {
            return;
        }
        // FieldUseFunc_TeachyTv records the item use before installing CB2.
        self.record_quest_log_event(4, &[110, 1, 255, 255, 255, 255]);
        if return_to == ReturnTo::Field {
            self.league_lighting = None;
        }
        self.teachy_tv = Some(Box::new(TeachyOwner {
            tv: TeachyTv::new(self.bag.count("TM_CASE") != 0, return_to),
            graphics: TeachyTvGraphics::new(),
            entry: Some(NativeFade::begin(
                if return_to == ReturnTo::Bag { -2 } else { 0 },
                0,
                16,
                FadeColor::Black,
                false,
            )),
            returning: None,
            text: None,
            text_se_left: 0,
            battle: None,
            battle_started: false,
            battle_exit: None,
            reshow: None,
            transition: None,
            bag: None,
            party: None,
            demo_party: Vec::new(),
            demo_bag: self.bag.clone(),
        }));
    }
    pub(super) fn teachy_tv_vblank(&mut self) {
        let Some(owner) = &mut self.teachy_tv else {
            return;
        };
        if owner.entry.is_some() || owner.returning.is_some() {
            return;
        }
        if let Some(party) = &mut owner.party {
            party.vblank();
            return;
        }
        if let Some(reshow) = &mut owner.reshow {
            reshow.vblank();
            return;
        }
        if owner.bag.is_some() || owner.battle_started {
            return;
        }
        if let Some(transition) = &mut owner.transition {
            transition.vblank();
        }
        for effect in owner.tv.vblank() {
            if let Effect::Graphics(op) = effect {
                owner.graphics.apply(op);
            }
        }
    }
    fn teachy_registered_id(&self) -> u16 {
        self.registered_item
            .as_ref()
            .and_then(|item| self.items.index_of(item))
            .unwrap_or(0) as u16
    }
    fn new_teachy_bag(&self, kind: Kind) -> TeachyBag {
        let mut bag = TeachyBag::new(
            kind,
            self.player_female,
            &self.bag,
            self.teachy_registered_id(),
            self.text_speed,
        );
        bag.set_window_frame(self.frame_type);
        bag
    }
    fn apply_teachy_effects(&mut self, owner: &mut TeachyOwner, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Graphics(GraphicsOp::StaticNoise) => {
                    let noise: Vec<u16> = (0..312).map(|_| self.rng.next(65536) as u16).collect();
                    owner.graphics.static_noise(&noise);
                }
                Effect::Graphics(op) => {
                    owner.graphics.apply(op);
                    if op == GraphicsOp::ClearText {
                        owner.text = None;
                    }
                }
                Effect::StartText(symbol) => {
                    let text = crate::teachy_tv_render::text_string(symbol)
                        .expect("native TV script")
                        .replace('\n', "\\n");
                    let per = [8, 4, 1][usize::from(if self.text_speed > 2 {
                        1
                    } else {
                        self.text_speed
                    })];
                    owner.text = Some(BattleLearnPage::new_script_wait(&text, 1, per));
                }
                Effect::RunTextPrinters => {}
                Effect::PlayMusic(song) => {
                    self.sfx.play_new_map_music(song);
                }
                Effect::PlayBattleMusic(song) => {
                    self.sfx.reset_map_music();
                    self.sfx.stop_all();
                    self.sfx.play_new_map_music(if song == 0 {
                        firered_data::sfx::MUS_VS_WILD
                    } else {
                        song
                    });
                }
                Effect::PlayMapMusic => self.play_special_map_music(),
                Effect::PlaySe(song) => {
                    self.sfx.play(song);
                }
                Effect::HelpContextBag => self.help.set_context_dont_check_battle(9),
                Effect::PrepareBattle(course) => {
                    let mut battle = Box::new(Battle::new_pokedude(
                        &self.pokedex,
                        course as u8,
                        self.rng.state(),
                        self.trainer_id,
                    ));
                    // Constructors receive an exact LCG state. Preserve the
                    // shared stream's draw count as well as its final value.
                    for _ in 0..battle.rng.calls() {
                        self.rng.next(65536);
                    }
                    debug_assert_eq!(battle.rng.state(), self.rng.state());
                    battle.rng = self.rng.clone();
                    battle.set_text_speed(self.text_speed);
                    battle.turn_actions = std::mem::take(&mut self.battle_actions);
                    owner.battle = Some(battle);
                }
                Effect::StartBattleTransition(kind) => {
                    let pan_x = self.field_shake.pan().0 as i16;
                    let camera_x = self.teachy_camera.ground_offset((pan_x, 0)).map(|p| p.0);
                    owner.transition =
                        Some(crate::teachy_transition::TeachyTransition::with_camera_x(
                            kind,
                            camera_x.unwrap_or(0),
                        ));
                }
                Effect::StartBattle(_) => {
                    owner.battle_started = true;
                    owner.transition = None;
                    owner.text = None;
                    self.help.set_context(23);
                }
                Effect::StartBagDemo(course) => {
                    let kind = match course {
                        Course::Register => Kind::RegisterBag,
                        Course::Tms => Kind::TmsBag,
                        _ => unreachable!(),
                    };
                    owner.bag = Some(self.new_teachy_bag(kind));
                }
                Effect::Return(_) => {
                    owner.returning = Some((-1, None));
                    owner.text = None;
                }
                // The player's real party is retained by FireRedGame for the
                // whole demonstration; only the independent battle is freed.
                Effect::RestorePlayerParty => {
                    if let Some(mut battle) = owner.battle.take() {
                        self.battle_actions = std::mem::take(&mut battle.turn_actions);
                    }
                    owner.battle_started = false;
                    owner.battle_exit = None;
                }
            }
        }
    }
    fn resume_teachy_tv(&mut self, owner: &mut TeachyOwner, cancelled: bool) {
        owner.bag = None;
        owner.party = None;
        owner.reshow = None;
        owner.battle_started = false;
        owner.battle_exit = None;
        owner.text = None;
        let effects = owner.tv.resume(cancelled);
        self.apply_teachy_effects(owner, effects);
    }
    fn teachy_demo_finished(&mut self, owner: &mut TeachyOwner, outcome: Outcome, cancelled: bool) {
        owner.bag = None;
        owner.party = None;
        match outcome {
            Outcome::Tv => self.resume_teachy_tv(owner, cancelled),
            Outcome::TmCase => owner.bag = Some(self.new_teachy_bag(Kind::TmCase)),
            Outcome::StatusParty => {
                owner.demo_party = owner
                    .battle
                    .as_ref()
                    .expect("TV battle retained")
                    .pokedude_party();
                owner.demo_bag = self.bag.clone();
                owner.party = Some(TeachyParty::new(Kind::StatusParty, self.text_speed));
            }
            Outcome::ResumeBattle => {
                if let Some(battle) = &mut owner.battle {
                    battle.prepare_pokedude_reshow();
                }
                owner.reshow = Some(crate::teachy_transition::PokedudeReshow::new());
                owner.battle_started = true;
                self.help.set_context(23);
            }
        }
    }
    pub(super) fn tick_teachy_tv(&mut self, input: &InputState) {
        let Some(mut owner) = self.teachy_tv.take() else {
            return;
        };
        if let Some(fade) = &mut owner.entry {
            if fade.active() {
                fade.tick();
            } else {
                owner.entry = None;
            }
        } else if owner.returning.is_some() {
            if self.tick_teachy_return(&mut owner) {
                return;
            }
        } else if let Some(bag) = &mut owner.bag {
            let next = bag.callback(input, &self.items, &mut self.sfx);
            self.help.set_context(bag.help_context());
            if let Some((outcome, cancelled)) = next {
                self.teachy_demo_finished(&mut owner, outcome, cancelled);
            }
        } else if let Some(party) = &mut owner.party {
            let next = party.callback(
                input,
                &mut owner.demo_party,
                &mut owner.demo_bag,
                &self.items,
                &mut self.sfx,
            );
            self.help.set_context(5);
            if let Some((outcome, cancelled)) = next {
                self.teachy_demo_finished(&mut owner, outcome, cancelled);
            }
        } else if owner.battle_started {
            if let Some(reshow) = &mut owner.reshow {
                if reshow.battle_callback_active() && input.is_held(GbButton::B) {
                    if let Some(battle) = &mut owner.battle {
                        battle.cancel_pokedude();
                    }
                    owner.reshow = None;
                    owner.battle_exit = Some(BattleExit::Cancel(NativeFade::begin(
                        0,
                        0,
                        16,
                        FadeColor::Black,
                        false,
                    )));
                } else if reshow.tick() {
                    if let Some(battle) = &mut owner.battle {
                        battle.rng = self.rng.clone();
                        battle.finish_pokedude_demo(&self.pokedex, &self.chart);
                        self.rng = battle.rng.clone();
                    }
                    owner.reshow = None;
                }
            } else if let Some(exit) = &mut owner.battle_exit {
                exit.tick();
                if !exit.active() {
                    let cancelled = owner
                        .battle
                        .as_deref()
                        .is_some_and(Battle::pokedude_cancelled);
                    self.resume_teachy_tv(&mut owner, cancelled);
                }
            } else if let Some(battle) = &mut owner.battle {
                battle.rng = self.rng.clone();
                battle.set_text_speed(self.text_speed);
                battle.update(&self.pokedex, &self.chart, input);
                self.rng = battle.rng.clone();
                for request in battle.take_sfx_requests() {
                    self.sfx.request(request);
                }
                if battle.outcome.is_some() {
                    owner.battle_exit = Some(if battle.pokedude_cancelled() {
                        BattleExit::Cancel(NativeFade::begin(0, 0, 16, FadeColor::Black, false))
                    } else {
                        self.sfx.fade_out_map_music(5);
                        BattleExit::Natural(FastBlackFade::begin(false))
                    });
                } else if let Some(request) = battle.take_pokedude_demo_request() {
                    use crate::teachy_battle::DemoRequest;
                    match request {
                        DemoRequest::StatusBag | DemoRequest::CatchingBag => {
                            owner.bag =
                                Some(self.new_teachy_bag(if request == DemoRequest::StatusBag {
                                    Kind::StatusBag
                                } else {
                                    Kind::CatchingBag
                                }))
                        }
                        DemoRequest::MatchupsParty => {
                            owner.demo_party = battle.pokedude_party();
                            owner.demo_bag = self.bag.clone();
                            owner.party =
                                Some(TeachyParty::new(Kind::MatchupsParty, self.text_speed));
                        }
                    }
                }
            }
        } else {
            if let Some(transition) = &mut owner.transition {
                transition.tick();
            }
            let keys = input.pressed_mask();
            let per = [8, 4, 1][usize::from(if self.text_speed > 2 {
                1
            } else {
                self.text_speed
            })];
            if owner.tv.wants_text_printer(keys) {
                if let Some(text) = &mut owner.text {
                    let (_, audio) =
                        text.update_with_line_height(per, input, &mut owner.text_se_left, 15);
                    for request in audio {
                        self.sfx.request(request);
                    }
                }
            }
            let effects = owner.tv.callback(Inputs {
                new_keys: keys,
                repeated_keys: repeated_keys(),
                text_printer_active: owner.text.as_ref().is_some_and(|p| !p.typed()),
                battle_transition_done: owner.transition.as_ref().is_some_and(|t| t.is_done()),
                ..Inputs::default()
            });
            self.apply_teachy_effects(&mut owner, effects);
            if let Some(text) = &owner.text {
                let lines = text.lines();
                let (top, scroll, _) = text.scroll_view();
                let visible: Vec<String> = lines.iter().skip(top).cloned().collect();
                let reveal = text
                    .revealed()
                    .saturating_sub(lines.iter().take(top).map(|s| s.chars().count()).sum());
                let arrow = text.native_prompt_waiting().then(|| {
                    let row = visible.len().saturating_sub(1).min(1);
                    (
                        crate::teachy_tv_render::male_text_width(&visible[row]),
                        1 + row as i32 * 15,
                    )
                });
                owner.graphics.set_arrow_phase(text.native_arrow_frame());
                owner
                    .graphics
                    .set_text_lines(&visible, reveal, scroll.max(0) as u8, arrow);
            }
        }
        self.teachy_tv = Some(owner);
    }
    fn tick_teachy_return(&mut self, owner: &mut TeachyOwner) -> bool {
        let (state, mut fade) = owner.returning.take().unwrap();
        match state {
            0 if owner.tv.return_to() == ReturnTo::Field => {
                let map = self.map.name().to_string();
                self.reset_field_sprites();
                self.run_map_script_now(&map, "on_resume");
                self.recreate_field_object_sprites();
                self.run_map_script_now(&map, "on_return_to_field");
                self.init_field_camera_helper();
                self.seed_return_ground_effects();
                self.camera_locked = false;
                self.center_camera();
                self.camera.update(0.0);
            }
            2 if owner.tv.return_to() == ReturnTo::Field => {
                self.tileset_anim_counters.clear();
                self.set_help_context_for_map();
            }
            3 => {
                if owner.tv.return_to() == ReturnTo::Field {
                    self.menu = None;
                } else if let Some(menu) = &mut self.menu {
                    menu.state = crate::battle::MenuState::Bag;
                    menu.message.clear();
                    menu.bag_menu = None;
                }
                fade = Some(NativeFade::begin(0, 16, 0, FadeColor::Black, false));
            }
            5 => {
                if let Some(fade) = &mut fade {
                    if !fade.active() {
                        if owner.tv.return_to() == ReturnTo::Field {
                            self.set_help_context_for_map();
                        } else {
                            self.help.set_context_dont_check_battle(9);
                        }
                        return true;
                    }
                    fade.tick();
                }
                owner.returning = Some((state, fade));
                return false;
            }
            _ => {}
        }
        owner.returning = Some((state + 1, fade));
        false
    }
    pub(super) fn teachy_field_coeffs(&self) -> Option<(u8, u8)> {
        let owner = self.teachy_tv.as_ref()?;
        owner
            .entry
            .as_ref()
            .or_else(|| owner.returning.as_ref().and_then(|(_, fade)| fade.as_ref()))
            .map(|f| (f.bg_coeff(), f.obj_coeff()))
    }
    pub(super) fn draw_teachy_tv(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(owner) = &mut self.teachy_tv else {
            return false;
        };
        if owner.entry.is_some() {
            return false;
        }
        if let Some((state, _)) = owner.returning {
            if state < 4 {
                fb.clear(Rgba::BLACK);
                return true;
            }
            return false;
        }
        if let Some(bag) = &owner.bag {
            bag.draw(fb, &self.items);
            return true;
        }
        if let Some(party) = &owner.party {
            party.draw(fb, &owner.demo_party);
            return true;
        }
        if owner.battle_started {
            if let Some(battle) = &mut owner.battle {
                let (normal, fast) = match &owner.battle_exit {
                    Some(BattleExit::Cancel(fade)) => {
                        (Some((fade.bg_coeff(), fade.obj_coeff())), None)
                    }
                    Some(BattleExit::Natural(fade)) => {
                        (None, Some((fade.bg_reduction(), fade.obj_reduction())))
                    }
                    None => (None, None),
                };
                battle.set_pokedude_exit_fade(normal, fast);
                battle.draw(fb);
                if let Some(reshow) = &owner.reshow {
                    reshow.draw(fb);
                }
            }
            return true;
        }
        let state = owner.tv.snapshot();
        let offsets = owner
            .transition
            .as_ref()
            .and_then(|transition| transition.bg_hofs());
        owner.graphics.draw_with_bg_scroll(
            fb,
            state.visible_fade_bg,
            state.visible_fade_obj,
            offsets.as_ref(),
        );
        if let Some(transition) = &owner.transition {
            transition.draw(fb);
        }
        true
    }
    pub(super) fn teachy_debug(&self) -> Option<serde_json::Value> {
        let owner = self.teachy_tv.as_ref()?;
        let state = owner.tv.snapshot();
        Some(
            serde_json::json!({"callback":format!("{:?}",state.callback),"task":format!("{:?}",state.task),"course":state.course as u8,
            "command":state.command,"timer":state.timer,"scroll":state.scroll,"row":state.row,"mode":state.mode,
            "fade_active":state.fade_active,"entry":owner.entry.is_some(),"returning":owner.returning.as_ref().map(|(state,_)|state),
            "bag":owner.bag.as_ref().map(|bag|bag.debug()),"party":owner.party.as_ref().map(|party|party.debug_state()),
            "battle":owner.battle.as_ref().and_then(|battle|battle.pokedude_debug()),"battle_started":owner.battle_started,
            "transition":owner.transition.as_ref().map(|transition|transition.debug_snapshot()),
            "camera":self.teachy_camera.debug_snapshot(),
            "reshow":owner.reshow.as_ref().map(|reshow|reshow.debug_snapshot()),
            "text":owner.text.as_ref().map(|text|serde_json::json!({"lines":text.visible_lines(),"revealed":text.revealed(),"active":!text.typed(),"waiting":text.native_prompt_waiting()})),
            "graphics":owner.graphics.debug_snapshot()}),
        )
    }
}
