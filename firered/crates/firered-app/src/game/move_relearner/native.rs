//! Original Move Relearner callback owner. The field script owns mushrooms;
//! this scene owns teaching, raw text, fades, Summary and its return result.
use super::super::field_party_return::{reset_field_palette_projection, FieldReturn};
use super::super::{FireRedGame, ScriptEngine, ScriptOverlay};
use crate::battle::MenuAction;
use crate::fade::{FadeColor, PaletteFade};
use crate::field_tasks::Function;
use crate::learn_move::{
    self,
    flow::{Effect, Flow, Services, Text},
    list::{self, Choice},
};
use crate::mail_message::{MailMessage, Sound};
use crate::storage_item_bag::BagPosition;
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use dotzuki_renderer::input::InputState;
use firered_data::{field_text_native, TextWindow};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    FieldEntry,
    Init,
    Menu,
    Summary,
    Resume,
    FieldReturn,
}

pub(in crate::game) struct Host {
    caller: ScriptEngine,
    scene: Scene,
    flow: Flow,
    mon: usize,
    moves: Vec<String>,
    position: BagPosition,
    selected: usize,
    slot: u8,
    printer: Option<MailMessage>,
    text: Option<Text>,
    yes_no: Option<u8>,
    yes_no_pending: bool,
    yes_no_visible: Option<TextWindow>,
    base: Option<Arc<FrameBuffer>>,
    base_pending: bool,
    base_visible: Option<Arc<FrameBuffer>>,
    fade: PaletteFade,
    visible_fade: (u8, u8),
    sprite_counter: u16,
    sprite_phase: u8,
    arrows: bool,
    visible_sprite: (u8, bool),
    returning: Option<FieldReturn>,
    error: Option<String>,
}
impl Host {
    fn new(caller: ScriptEngine) -> Self {
        Self {
            caller,
            scene: Scene::FieldEntry,
            flow: Flow::default(),
            mon: 0,
            moves: Vec::new(),
            position: BagPosition::default(),
            selected: 0,
            slot: 4,
            printer: None,
            text: None,
            yes_no: None,
            yes_no_pending: false,
            yes_no_visible: None,
            base: None,
            base_pending: false,
            base_visible: None,
            fade: PaletteFade::begin(0, 0, 16, FadeColor::Black, false),
            visible_fade: (0, 0),
            sprite_counter: 0,
            sprite_phase: 0,
            arrows: false,
            visible_sprite: (0, false),
            returning: None,
            error: None,
        }
    }
    fn initialize(&mut self, game: &mut FireRedGame, resume: bool) {
        if !game.retire_field_message_for_menu("Move Relearner initialization") {
            return;
        }
        reset_field_palette_projection(game);
        game.native_field_tasks.reset();
        game.menu = None;
        if !resume {
            self.mon = usize::from(game.vars.get("VAR_0x8004"));
        } else {
            self.slot = game.vars.get("VAR_0x8005") as u8;
        }
        let Some(mon) = game.party.get(self.mon) else {
            self.error = Some("Move Relearner selected an absent party member".into());
            return;
        };
        let known = mon.moves.iter().map(|m| m.0.clone()).collect::<Vec<_>>();
        self.moves = game
            .pokedex
            .growth()
            .relearner_moves(&mon.species, mon.level, &known)
            .into_iter()
            .map(str::to_string)
            .collect();
        game.script_strings[0] = mon.display_name().chars().take(10).collect();
        self.printer = None;
        self.text = None;
        self.yes_no = None;
        self.yes_no_pending = false;
        self.yes_no_visible = None;
        self.base = None;
        self.base_visible = None;
        self.base_pending = false;
        self.sprite_counter = 0;
        self.arrows = false;
        self.fade = PaletteFade::begin(0, 16, 16, FadeColor::Black, false);
        self.visible_fade = (16, 16);
        self.scene = Scene::Menu;
        self.tail(game, &InputState::new());
    }
    fn print(&mut self, game: &FireRedGame, text: Text, instant: bool) {
        let context = field_text_native::Context {
            player: firered_data::quest_log::text::encode_name(&game.player_name),
            rival: firered_data::quest_log::text::encode_name(&game.rival_name),
            strings: std::array::from_fn(|i| {
                firered_data::quest_log::text::encode_name(&game.script_strings[i])
            }),
            female: game.player_female,
        };
        let next = field_text_native::line(text.label(), &context).and_then(|raw| {
            MailMessage::relearner(
                raw,
                game.text_speed,
                instant,
                game.native_text_flags(),
                self.printer.as_ref(),
            )
            .map_err(|e| format!("{e:?}"))
        });
        match next {
            Ok(printer) => {
                self.printer = Some(printer);
                self.text = Some(text);
            }
            Err(error) => self.error = Some(format!("{}: {error}", text.label())),
        }
    }
    fn refresh_base(&mut self, game: &FireRedGame) {
        let name = self.moves.get(self.selected).map(String::as_str);
        let mv = name.and_then(|name| game.pokedex.move_(name));
        let screen = learn_move::LearnMoveScreen {
            rows: &self.moves,
            cursor: usize::from(self.position.scroll + self.position.row),
            scroll: usize::from(self.position.scroll),
            move_name: name,
            type_id: mv.map_or(255, |m| m.type_id),
            power: mv.map_or(0, |m| u16::from(m.power)),
            accuracy: mv.map_or(0, |m| u16::from(m.accuracy)),
            pp: mv.map_or(0, |m| u16::from(m.pp)),
            description: name
                .and_then(firered_data::summary::move_text)
                .unwrap_or(""),
            message: "",
            phase: 0,
            choice: None,
        };
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        crate::battle::set_user_frame_type(game.frame_type);
        learn_move::draw_base(&mut fb, &screen);
        self.base = Some(Arc::new(fb));
        self.base_pending = true;
    }
    fn tail(&mut self, game: &mut FireRedGame, input: &InputState) {
        if let Some(printer) = &mut self.printer {
            if printer.active() {
                if let Err(error) = printer.run(input, game.sfx.se_playing_after(0)) {
                    self.error = Some(format!("Move Relearner printer: {error:?}"));
                }
            }
            for sound in printer.take_sounds() {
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
        }
        // AnimateSprites stores Sin(data[1] * 10, 1), THEN increments data[1].
        self.sprite_phase = self.sprite_counter as u8;
        self.sprite_counter = self.sprite_counter.wrapping_add(1);
        self.fade.tick();
    }
    fn summary(&mut self, game: &mut FireRedGame, input: &InputState) {
        let Some(mut menu) = game.menu.take() else {
            self.error = Some("Move Relearner lost Summary".into());
            return;
        };
        let previous = menu.summary_selection_latched_answer();
        let refs = game.party.iter().collect::<Vec<_>>();
        let held = game
            .party
            .iter()
            .map(|m| m.held_item.is_some())
            .collect::<Vec<_>>();
        menu.update(
            input,
            &game.bag,
            &game.items,
            &game.dex_seen,
            &game.dex_caught,
            game.has_flag("FLAG_SYS_POKEDEX_GET"),
            game.party.len(),
            &held,
            &refs,
            game.registered_item.as_deref(),
            game.got_bike,
            &mut game.sfx,
        );
        if let Some(answer) = menu
            .summary_selection_latched_answer()
            .filter(|a| Some(*a) != previous)
        {
            game.vars.set("VAR_0x8005", answer as u16);
        }
        match menu.request.take() {
            Some(MenuAction::LearnMove(mon, _)) | Some(MenuAction::SkipLearn(mon))
                if mon == self.mon =>
            {
                self.scene = Scene::Resume;
            }
            Some(other) => {
                self.error = Some(format!("Unexpected Relearner Summary result: {other:?}"))
            }
            None => {}
        }
        game.menu = Some(menu);
    }
    pub(in crate::game) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"scene":format!("{:?}",self.scene),"stage":self.flow.stage,
            "mon":self.mon,"moves":self.moves,"scroll":self.position.scroll,"row":self.position.row,
            "selected":self.selected,"slot":self.slot,"yes_no":self.yes_no,
            "ready":self.scene==Scene::Menu && self.error.is_none() && !self.fade.active()
                && !self.base_pending && !self.yes_no_pending
                && self.printer.as_ref().is_none_or(|p|!p.active()),
            "text":self.text.map(Text::label),"printer":self.printer.as_ref().map(MailMessage::debug_snapshot),
            "fade_active":self.fade.active(),"cpu_fade":[self.fade.bg_coeff(),self.fade.obj_coeff()],
            "visible_fade":self.visible_fade,
            "sprite_counter":self.sprite_counter,"visible_sprite":self.visible_sprite,
            "field_return":self.returning.as_ref().map(|r|r.state),"error":self.error})
    }
}

struct Adapter<'a> {
    host: &'a mut Host,
    game: &'a mut FireRedGame,
    input: &'a InputState,
}
impl Services for Adapter<'_> {
    fn printer_active(&self) -> bool {
        self.host.printer.as_ref().is_some_and(MailMessage::active)
    }
    fn fade_active(&self) -> bool {
        self.host.fade.active()
    }
    fn fanfare_active(&self) -> bool {
        self.game.sfx.fanfare_task_active()
    }
    fn new_a(&self) -> bool {
        self.input.pressed_mask() & 1 != 0
    }
    fn summary_slot(&self) -> u8 {
        self.host.slot
    }
    fn yes_no(&mut self) -> i8 {
        let Some(cursor) = self.host.yes_no else {
            return -2;
        };
        let keys = self.input.pressed_mask();
        if keys & 3 != 0 {
            self.host.yes_no = None;
            self.host.yes_no_pending = true;
            if keys & 1 != 0 {
                self.game.sfx.play(firered_data::sfx::SE_SELECT);
                return cursor as i8;
            }
            return -1; // Menu_ProcessInputNoWrapAround's B has no SE.
        }
        let next = if keys & 64 != 0 {
            0
        } else if keys & 128 != 0 {
            1
        } else {
            cursor
        };
        if next != cursor {
            self.host.yes_no = Some(next);
            self.host.yes_no_pending = true;
            self.game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        -2
    }
    fn list_input(&mut self) -> Option<Choice> {
        let h = &mut self.host;
        let result = list::input(
            &mut h.position,
            h.moves.len(),
            self.input.pressed_mask(),
            crate::game::repeated_keys(),
        );
        if result.moved {
            h.selected = usize::from(h.position.scroll + h.position.row);
            h.refresh_base(self.game);
        }
        if result.moved || result.choice.is_some() {
            self.game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        h.arrows = h.moves.len() + 1 > 6; // source's scrollPositionMaybe remains zero
        result.choice
    }
    fn give_move(&mut self) -> bool {
        let name = &self.host.moves[self.host.selected];
        let pp = self.game.pokedex.move_(name).map_or(0, |m| m.pp);
        let mon = &mut self.game.party[self.host.mon];
        // GiveMoveToMon's already-known sentinel is also != 0xFFFF.
        if mon.moves.iter().any(|m| &m.0 == name) {
            return true;
        }
        if mon.moves.len() >= 4 {
            return false;
        }
        mon.moves.push((name.clone(), pp));
        true
    }
    fn effect(&mut self, effect: Effect) {
        let h = &mut self.host;
        match effect {
            Effect::FadeIn => h.fade = PaletteFade::begin(0, 16, 0, FadeColor::Black, false),
            Effect::FadeOut => h.fade = PaletteFade::begin(0, 0, 16, FadeColor::Black, false),
            Effect::SetupList { resume } => {
                if !resume {
                    h.print(self.game, Text::Which, true);
                }
                h.refresh_base(self.game);
            }
            Effect::RefreshList => {
                h.print(self.game, Text::Which, true);
                h.refresh_base(self.game);
            }
            Effect::YesNo => {
                h.yes_no = Some(0);
                h.yes_no_pending = true;
            }
            Effect::Print(text) => h.print(self.game, text, false),
            Effect::SelectMove(row) => {
                h.selected = row;
                self.game.script_strings[1] = crate::battle::move_label(&h.moves[row]).to_string();
            }
            Effect::Result(result) => self.game.vars.set("VAR_0x8004", u16::from(result)),
            Effect::Summary => {
                h.printer = None;
                h.text = None;
                h.base = None;
                h.yes_no = None;
                h.yes_no_visible = None;
                h.yes_no_pending = false;
                self.game.menu = Some(self.game.new_start_menu());
                self.game
                    .open_select_move_summary(h.mon, h.moves[h.selected].clone());
                h.scene = Scene::Summary;
            }
            Effect::Field => {
                h.printer = None;
                h.base = None;
                h.base_visible = None;
                h.yes_no = None;
                h.yes_no_visible = None;
                self.game.menu = None;
                h.returning = Some(FieldReturn::new());
                h.scene = Scene::FieldReturn;
            }
            Effect::Overwrite => {
                let name = &h.moves[h.selected];
                let pp = self.game.pokedex.move_(name).map_or(0, |m| m.pp);
                let mon = &mut self.game.party[h.mon];
                let slot = usize::from(h.slot);
                if slot >= mon.moves.len() {
                    h.error = Some("Move Relearner Summary returned an absent move slot".into());
                    return;
                }
                self.game.script_strings[2] =
                    crate::battle::move_label(&mon.moves[slot].0).to_string();
                mon.pp_ups[slot] = 0;
                mon.moves[slot] = (name.clone(), pp);
                self.game.script_strings[1] = crate::battle::move_label(name).to_string();
            }
            Effect::Fanfare => {
                self.game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
            }
            Effect::SelectSound => {
                self.game.sfx.play(firered_data::sfx::SE_SELECT);
            }
        }
    }
}

impl FireRedGame {
    pub(in crate::game) fn begin_move_relearner(&mut self, caller: ScriptEngine) {
        if self.native_move_relearner.is_some() {
            self.script_field_engine_fault(Some(caller), "Move Relearner already active".into());
            return;
        }
        if self
            .native_field_tasks
            .pool
            .slots
            .iter()
            .all(|task| task.active)
        {
            self.script_field_engine_fault(
                Some(caller),
                "Move Relearner task pool exhausted".into(),
            );
            return;
        }
        self.native_field_tasks
            .pool
            .create(Function::InitMoveRelearner, 10);
        self.script_lock = true;
        self.script_overlay = Some(ScriptOverlay::PartyPick);
        self.native_move_relearner = Some(Box::new(Host::new(caller)));
    }
    pub(in crate::game) fn run_move_relearner_field_task(&mut self, id: u8) {
        let Some(h) = &mut self.native_move_relearner else {
            return;
        };
        if h.scene == Scene::FieldEntry && !h.fade.active() {
            h.scene = Scene::Init;
            self.native_field_tasks.pool.destroy(id);
        }
    }
    pub(in crate::game) fn tick_move_relearner_field_fade(&mut self) {
        if let Some(h) = &mut self.native_move_relearner {
            if h.scene == Scene::FieldEntry {
                h.fade.tick();
            }
        }
    }
    pub(in crate::game) fn move_relearner_field_coeffs(&self) -> Option<(u8, u8)> {
        self.native_move_relearner
            .as_ref()
            .filter(|h| h.scene == Scene::FieldEntry)
            .map(|h| h.visible_fade)
    }
    pub(in crate::game) fn move_relearner_owns_callback(&self) -> bool {
        self.native_move_relearner
            .as_ref()
            .is_some_and(|h| h.scene != Scene::FieldEntry)
    }
    pub(in crate::game) fn tick_move_relearner(&mut self, input: &InputState) {
        let Some(mut h) = self.native_move_relearner.take() else {
            return;
        };
        match h.scene {
            Scene::FieldEntry => unreachable!("field retains the entry callback"),
            Scene::Init => h.initialize(self, false),
            Scene::Resume => h.initialize(self, true),
            Scene::Menu => {
                let mut flow = h.flow;
                flow.step(&mut Adapter {
                    host: &mut h,
                    game: self,
                    input,
                });
                h.flow = flow;
                h.tail(self, input);
            }
            Scene::Summary => h.summary(self, input),
            Scene::FieldReturn => {
                if h.returning.as_mut().unwrap().step(self) {
                    return;
                }
            }
        }
        if let Some(error) = &h.error {
            self.script_field_engine_fault(Some(h.caller), error.clone());
        }
        self.native_move_relearner = Some(h);
    }
    pub(in crate::game) fn move_relearner_vblank(&mut self) {
        let Some(mut h) = self.native_move_relearner.take() else {
            return;
        };
        if h.scene == Scene::FieldReturn {
            h.returning.as_mut().unwrap().vblank(self);
        } else if h.scene != Scene::Summary && h.scene != Scene::Resume {
            h.visible_fade = (h.fade.bg_coeff(), h.fade.obj_coeff());
            h.visible_sprite = (h.sprite_phase, h.arrows);
            if std::mem::take(&mut h.base_pending) {
                h.base_visible = h.base.clone();
            }
            if let Some(printer) = &mut h.printer {
                printer.vblank();
            }
            if std::mem::take(&mut h.yes_no_pending) {
                h.yes_no_visible = h.yes_no.map(|cursor| {
                    let mut w = TextWindow::new(48, 32, 1);
                    crate::mailbox_render::paint(
                        &mut w,
                        include_bytes!("../../../../../assets/mailbox_native/gText_YesNo.bin"),
                        8,
                        2,
                        1,
                        0,
                    )
                    .unwrap();
                    crate::mailbox_render::paint(&mut w, &[0xef, 255], 0, 2 + cursor * 14, 1, 0)
                        .unwrap();
                    w
                });
            }
        }
        self.native_move_relearner = Some(h);
    }
    pub(in crate::game) fn draw_move_relearner(&mut self, fb: &mut FrameBuffer) -> bool {
        if !self.move_relearner_owns_callback() {
            return false;
        }
        let h = self.native_move_relearner.take().unwrap();
        match h.scene {
            Scene::Summary | Scene::Resume => self.draw(fb),
            Scene::FieldReturn => {
                self.draw(fb);
                super::super::field_tutor_game::blend_field(
                    fb,
                    h.returning.as_ref().unwrap().visible,
                );
            }
            _ => {
                if let Some(base) = &h.base_visible {
                    fb.data.copy_from_slice(&base.data);
                } else {
                    fb.clear(Rgba::BLACK);
                }
                crate::battle::set_user_frame_type(self.frame_type);
                if let Some(w) = h.printer.as_ref().and_then(MailMessage::visible) {
                    learn_move::draw_window(fb, w, 16, 120);
                }
                if let Some(w) = &h.yes_no_visible {
                    learn_move::draw_window(fb, w, 168, 64);
                }
                super::super::field_tutor_game::blend_field(fb, h.visible_fade);
                let mut layer =
                    FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 0));
                learn_move::draw_indicators(&mut layer, h.visible_sprite.0, h.visible_sprite.1);
                super::super::field_tutor_game::blend_layer(fb, &layer, h.visible_fade.1);
            }
        }
        self.native_move_relearner = Some(h);
        true
    }
}
