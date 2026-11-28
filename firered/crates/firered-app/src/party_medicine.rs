//! FieldUseFunc_Medicine -> Party -> normal PSA -> MedicineStep -> Bag.
//! The no-effect check uses a copy; the saved callback owns the mutation.
use super::super::field_tutor_game::tm_animation::Animation;
use super::*;
use crate::bag_use::{self, ItemApplyOutcome};
use crate::mail_message::{MailMessage, Sound};
use crate::mailbox_party_input::{self, Cursor};
use crate::party_bag_parent::{Effect, Query, Services};

#[path = "party_pp_item.rs"]
mod pp;
#[path = "party_candy.rs"]
mod candy;
#[path = "party_candy_host.rs"]
mod candy_host;
#[path = "party_evolution_stone.rs"]
mod stone;
#[path = "party_sacred_ash.rs"]
mod ash;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Party,
    Movie,
    ReturnParty,
    Summary,
    SummaryReturn,
    Evolution,
    StoneCallback,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MedicineTask {
    Choose,
    MoveInput,
    Apply,
    Hp,
    HpMessage,
    AfterText,
    Candy,
    Ash,
}
pub(super) struct Medicine {
    stage: Stage,
    task: MedicineTask,
    item: u16,
    name: String,
    cursor: Cursor,
    movie_requested: bool,
    movie: Option<Animation>,
    printer: Option<MailMessage>,
    printer_task: bool,
    keep_open: bool,
    hp: u16,
    start_hp: u16,
    target_hp: u16,
    display_hp: Option<u16>,
    message: String,
    error: Option<String>,
    pp: Option<pp::PpItem>,
    candy: Option<candy::Candy>,
    stone: Option<stone::Stone>,
    ash: Option<ash::Ash>,
}
impl Medicine {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"stage":format!("{:?}",self.stage),"task":format!("{:?}",self.task),
            "item":self.item,"name":self.name,"slot":self.cursor.slot,"hp":self.hp,"start_hp":self.start_hp,
            "target_hp":self.target_hp,"display_hp":self.display_hp,"message":self.message,"error":self.error,
            "printer":self.printer.as_ref().map(MailMessage::debug_snapshot),"printer_task":self.printer_task,
            "movie":self.movie.as_ref().map(Animation::debug),"pp":self.pp.as_ref().map(pp::PpItem::debug),
            "candy":self.candy.as_ref().map(candy::Candy::debug),
            "stone":self.stone.as_ref().map(stone::Stone::debug),
            "ash":self.ash.as_ref().map(ash::Ash::debug)})
    }
    fn print(&mut self, game: &mut FireRedGame, res: &mut Resources, message: String, keep: bool) {
        let mut raw = firered_data::quest_log::text::encode_name(&message);
        raw.pop();
        raw.extend([252, 9, 255]);
        self.print_raw(game, res, raw, message, keep);
    }
    fn print_raw(&mut self, game: &mut FireRedGame, res: &mut Resources, raw: Vec<u8>, message: String, keep: bool) {
        game.native_enable_text_speedup();
        match MailMessage::party(raw, game.text_speed) {
            Ok(mut next) => {
                if let Some(previous) = &self.printer {
                    if let Err(e) = next.reuse_window(previous) {
                        self.error = Some(format!("Medicine text window: {e:?}"));
                        return;
                    }
                }
                self.printer = Some(next);
                self.printer_task = true;
                self.keep_open = keep;
                self.message = message;
                res.std_message_visible = false;
                if let Some(menu) = &mut game.menu {
                    menu.message.clear();
                }
            }
            Err(e) => self.error = Some(format!("Medicine Party text: {e:?}")),
        }
    }
    fn no_effect(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        self.print(game, res, "It won't have any effect.".into(), true);
        self.task = MedicineTask::AfterText;
    }
    fn step(&mut self, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        if self.error.is_some() {
            return Action::None;
        }
        match self.task {
            MedicineTask::Ash => return self.ash_step(game,res),
            MedicineTask::Choose => {
                let egg = game
                    .party
                    .get(self.cursor.slot as usize)
                    .is_some_and(|m| m.is_egg);
                let repeated = super::super::repeated_keys();
                let outcome = match self.cursor.step(
                    game.party.len() as u8,
                    input.pressed_mask(),
                    repeated,
                    mailbox_party_input::lr_from_repeat(game.button_mode, repeated),
                    egg,
                ) {
                    Ok(o) => o,
                    Err(e) => {
                        self.error = Some(format!("Medicine cursor: {e:?}"));
                        return Action::None;
                    }
                };
                if let Some(sound) = outcome.sound {
                    game.sfx.play(sound);
                }
                res.context.party.slot = self.cursor.slot;
                if let Some(menu) = &mut game.menu {
                    menu.party_cursor = self.cursor.slot as usize;
                }
                match outcome.action {
                    mailbox_party_input::Action::Cancel => return Action::CloseParty,
                    mailbox_party_input::Action::Choose(slot) => {
                        if self.stone.is_some() {
                            return self.stone_choose(game, res);
                        }
                        if self.candy.is_some() {
                            if game.party[slot as usize].level == 100 {
                                self.no_effect(game, res);
                            } else {
                                self.movie_requested = true;
                                return Action::CloseParty;
                            }
                            return Action::None;
                        }
                        if self.pp.is_some() {
                            return self.pp_choose(game, res);
                        }
                        let mut target = game.party[slot as usize].clone();
                        match bag_use::apply_item_to_pokemon(
                            &self.name,
                            &mut target,
                            &game.pokedex.growth(),
                            &game.pokedex,
                        ) {
                            ItemApplyOutcome::Used { .. } => {
                                let species = game
                                    .pokedex
                                    .native_species_id(game.party[slot as usize].species_data())
                                    .unwrap_or(0);
                                let payload = firered_data::quest_log::UsedItem {
                                    item: self.item,
                                    species,
                                    param: 0xffff,
                                }
                                .payload();
                                game.record_quest_log_event(
                                    firered_data::quest_log::USED_ITEM_EVENT,
                                    &payload,
                                );
                                self.movie_requested = true;
                                return Action::CloseParty;
                            }
                            _ => self.no_effect(game, res),
                        }
                    }
                    _ => {}
                }
            }
            MedicineTask::MoveInput => return self.pp_input(game, res, input),
            MedicineTask::Apply if self.candy.is_some() => self.candy_apply(game, res),
            MedicineTask::Candy => return self.candy_step(game, res, input),
            MedicineTask::Apply if self.pp.is_some() => self.pp_apply(game, res),
            MedicineTask::Apply => {
                let slot = self.cursor.slot as usize;
                self.start_hp = game.party[slot].hp;
                let healing =
                    bag_use::hp_heal_with_effect(&self.name, game.pokedex.item_effect(&self.name))
                        .is_some()
                        || bag_use::revive_spec_with_effect(
                            &self.name,
                            game.pokedex.item_effect(&self.name),
                        )
                        .is_some();
                let mut target = game.party[slot].clone();
                let result = bag_use::apply_item_to_pokemon(
                    &self.name,
                    &mut target,
                    &game.pokedex.growth(),
                    &game.pokedex,
                );
                match result {
                    ItemApplyOutcome::Used {
                        message,
                        consume,
                        sfx,
                    } => {
                        game.party[slot] = target;
                        game.apply_item_friendship(slot, &self.name);
                        if consume {
                            game.bag.take(&self.name);
                        }
                        game.sfx
                            .play(if sfx == Some(bag_use::ItemUseSfx::GlassFlute) {
                                firered_data::sfx::SE_GLASS_FLUTE
                            } else {
                                firered_data::sfx::SE_USE_ITEM
                            });
                        self.target_hp = game.party[slot].hp;
                        if healing && self.target_hp > self.start_hp {
                            self.hp = self.start_hp;
                            self.display_hp = Some(self.hp);
                            self.task = MedicineTask::Hp;
                        } else {
                            self.print(game, res, message, true);
                            self.task = MedicineTask::AfterText;
                        }
                    }
                    _ => {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                        self.no_effect(game, res);
                    }
                }
            }
            MedicineTask::Hp => {
                self.hp += 1;
                game.party[self.cursor.slot as usize].hp = self.hp;
                self.display_hp = Some(self.hp);
                if self.hp == self.target_hp {
                    self.task = MedicineTask::HpMessage;
                }
            }
            MedicineTask::HpMessage => {
                let name = game.party[self.cursor.slot as usize].display_name();
                let text = format!(
                    "{name}'s HP was restored\nby {} point(s).",
                    self.hp - self.start_hp
                );
                game.script_strings[0] = name.to_string();
                game.script_strings[1] = (self.hp - self.start_hp).to_string();
                self.print(game, res, text, false);
                self.task = MedicineTask::AfterText;
            }
            MedicineTask::AfterText if !self.printer_task => return Action::CloseParty,
            _ => {}
        }
        Action::None
    }
    fn printer_tick(&mut self, game: &mut FireRedGame, input: &InputState) {
        if !self.printer_task {
            return;
        }
        if let Some(p) = &mut self.printer {
            if let Err(e) = p.run(input, game.sfx.se_playing_after(0)) {
                self.error = Some(format!("Medicine printer: {e:?}"));
            }
            for sound in p.take_sounds() {
                match sound {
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
            if !p.active() {
                self.printer_task = false;
                if !self.keep_open {
                    self.printer = None;
                }
            }
        }
    }
}
struct MedicineServices<'a> {
    game: &'a mut FireRedGame,
    res: &'a mut Resources,
    m: &'a mut Medicine,
    input: &'a InputState,
}
impl Services for MedicineServices<'_> {
    fn query(&mut self, q: Query) -> i32 {
        Adapter {
            game: self.game,
            res: self.res,
            input: self.input,
        }
        .query(q)
    }
    fn effect(&mut self, e: Effect) {
        if e == Effect::AnimateSprites {
            self.m.printer_tick(self.game, self.input);
        }
        Adapter {
            game: self.game,
            res: self.res,
            input: self.input,
        }
        .effect(e);
        if e == Effect::DisplayPartyMessage(5) {
            if let Some(menu) = &mut self.game.menu {
                menu.message = "Use on which POKéMON?".into();
            }
        }
    }
    fn run_ready_task(&mut self, t: Task) -> Action {
        if t == Task::ChooseMon {
            self.m.step(self.game, self.res, self.input)
        } else {
            Adapter {
                game: self.game,
                res: self.res,
                input: self.input,
            }
            .run_ready_task(t)
        }
    }
    fn should_yield_init(&mut self) -> bool {
        Adapter {
            game: self.game,
            res: self.res,
            input: self.input,
        }
        .should_yield_init()
    }
}
impl PartyBagHost {
    pub(super) fn begin_medicine(&mut self, game: &mut FireRedGame, item: u16) {
        let name = game.items.iter().nth(item as usize).unwrap().name.clone();
        let pp = pp::PpItem::new(game, &name);
        let candy = (name == "RARE_CANDY").then(candy::Candy::new);
        let ash=(game.items.behavior_name(&name)=="SACRED_ASH").then(||ash::Ash::new(game));
        if let Some(ash)=&ash {self.core.context.party.slot=ash.slot;}
        let stone = game.items.get(&name).is_some_and(|i|
            i.field_use_func.as_deref() == Some("FieldUseFunc_EvoItem"))
            .then(stone::Stone::default);
        let m = Medicine {
            stage: Stage::Party,
            task: if ash.is_some() {MedicineTask::Ash} else {MedicineTask::Choose},
            item,
            name,
            cursor: Cursor::new(),
            movie_requested: false,
            movie: None,
            printer: None,
            printer_task: false,
            keep_open: true,
            hp: 0,
            start_hp: 0,
            target_hp: 0,
            display_hp: None,
            message: String::new(),
            error: None,
            pp,
            candy,
            stone,
            ash,
        };
        self.medicine = Some(Box::new(m));
        self.initialize_medicine_party(game, false);
    }
    fn initialize_medicine_party(&mut self, game: &mut FireRedGame, returning: bool) {
        let m = self.medicine.as_mut().unwrap();
        self.resources.context = self.core.context;
        self.resources.pending_action = None;
        self.core.init_party(
            0,
            Some(0),
            if returning { 0 } else { 1 },
            true,
            if returning || m.ash.is_some() { 127 } else { 5 },
            Task::ChooseMon,
            Callback::Host(40),
            &mut MedicineServices {
                game,
                res: &mut self.resources,
                m,
                input: &InputState::new(),
            },
        );
        m.cursor.slot = self.core.context.party.slot;
        self.resources.context = self.core.context;
        if let Some(menu) = &mut game.menu {
            menu.target_bag_slot = None;
            menu.party_pick = None;
            menu.party_cursor = m.cursor.slot as usize;
        }
    }
    pub(super) fn medicine_tick(&mut self, game: &mut FireRedGame, input: &InputState) -> bool {
        let Some(mut m) = self.medicine.take() else {
            return false;
        };
        match m.stage {
            Stage::Summary => self.candy_summary(game, &mut m, input),
            Stage::SummaryReturn => {
                m.stage = Stage::Party;
                m.candy.as_mut().unwrap().return_summary();
                self.medicine = Some(m);
                self.initialize_medicine_party(game, true);
                return true;
            }
            Stage::Evolution => {
                if !game.tick_evolution(input) {
                    game.menu = Some(game.new_start_menu());
                    self.return_from_medicine(game);
                    return true;
                }
            }
            Stage::StoneCallback => {
                m.movie = None;
                if !self.stone_after_movie(game, &mut m) {
                    return true;
                }
            }
            Stage::Movie => {
                if m.movie.as_mut().unwrap().tick(game, input).is_some() {
                    m.stage = if m.stone.is_some() { Stage::StoneCallback } else { Stage::ReturnParty };
                }
            }
            Stage::ReturnParty => {
                m.movie = None;
                m.stage = Stage::Party;
                m.task = MedicineTask::Apply;
                self.medicine = Some(m);
                self.initialize_medicine_party(game, true);
                return true;
            }
            Stage::Party if self.core.callback == Callback::Host(42) => {
                m.movie = Some(if m.stone.as_ref().is_some_and(|s|s.blocked) {
                    Animation::cant_evolve(game, m.cursor.slot, m.item)
                } else { Animation::medicine(game, m.cursor.slot, m.item) });
                m.stage = Stage::Movie;
            }
            Stage::Party if self.core.callback == Callback::Host(43) => {
                m.printer = None;
                m.printer_task = false;
                self.core.vblank = None;
                let c = m.candy.as_mut().unwrap();
                c.clear_windows();
                game.open_select_move_summary(m.cursor.slot as usize, c.move_name.clone());
                m.stage = Stage::Summary;
            }
            Stage::Party if self.core.callback == Callback::Host(40) => {
                self.return_from_medicine(game);
                return true;
            }
            Stage::Party => {
                self.resources.context = self.core.context;
                self.core.main_callback(&mut MedicineServices {
                    game,
                    res: &mut self.resources,
                    m: &mut m,
                    input,
                });
                self.core.context.party.slot = m.cursor.slot;
                if m.movie_requested {
                    self.core.exit_override = Some(Callback::Host(42));
                    m.movie_requested = false;
                }
                self.candy_handoff(game, &mut m, input);
                self.callbacks += 1;
                self.synchronize(game);
            }
        }
        self.medicine = Some(m);
        true
    }
    pub(super) fn medicine_vblank(&mut self, game: &mut FireRedGame) -> bool {
        let Some(m) = &mut self.medicine else {
            return false;
        };
        if let Some(movie) = &mut m.movie {
            movie.vblank();
        } else if m.stage == Stage::Party {
            self.core.vblank_callback(&mut Adapter {
                game,
                res: &mut self.resources,
                input: &InputState::new(),
            });
            if let Some(p) = &mut m.printer {
                p.vblank();
            }
            self.resources.vblank_dma();
            if let Some(pp) = &mut m.pp {
                pp.vblank();
            }
            if let Some(candy) = &mut m.candy {
                candy.vblank();
            }
        }
        true
    }
    pub(super) fn medicine_draw(&self, game: &FireRedGame, fb: &mut FrameBuffer) -> bool {
        let Some(m) = &self.medicine else {
            return false;
        };
        if let Some(movie) = &m.movie {
            movie.draw(game, fb);
            return true;
        }
        if !self.resources.initialized {
            fb.clear(Rgba::BLACK);
            return true;
        }
        if let Some(menu) = &game.menu {
            let mut party = game.party.clone();
            if let Some(hp) = m.display_hp {
                party[m.cursor.slot as usize].hp = hp;
            }
            let fade = self.resources.visible_fade.unwrap_or_else(|| {
                crate::fade::PaletteFade::begin(0, 0, 0, crate::fade::FadeColor::Black, false)
            });
            if m.draw_ash_effect_frame(game,fb,&fade,self.resources.std_message_visible) {
                // Sacred Ash updates ailment/level before its first HP redraw.
            } else if m.stone.is_some() {
                stone::draw_party(m, game, fb, &fade, self.resources.std_message_visible);
            } else {
                menu.draw_give_party_faded(fb, &party, &fade, self.resources.std_message_visible);
            }
            if let Some(pp) = &m.pp {
                pp.draw(game, fb, fade.bg_coeff());
            }
            if let Some(candy) = &m.candy {
                candy.draw(game, fb, fade.bg_coeff());
            }
            if let Some(w) = m.printer.as_ref().and_then(MailMessage::visible) {
                let mut layer = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::new(0, 0, 0, 0),
                );
                crate::battle::set_user_frame_type(game.frame_type);
                super::super::party_mail_game::draw_window(&mut layer, w, 8, 120);
                super::super::field_tutor_game::blend_layer(fb, &layer, fade.bg_coeff());
            }
        }
        true
    }
}
