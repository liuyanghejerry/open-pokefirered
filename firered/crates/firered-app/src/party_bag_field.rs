//! Field ownership around the shared native three-pocket Bag loader/list.
use super::super::field_party_return::FieldReturn;
use super::*;
use crate::fade::{FadeColor, PaletteFade};
use crate::party_bag_parent::{Effect, Query, Services};
use crate::storage_item_bag::{pocket_direction, BagPosition};
#[path = "field_repel.rs"]
mod repel;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Entry,
    Active,
    Give,
    PouchGive,
    Container,
    Compatibility,
    PartyEntry,
    RepelWait,
    Returning,
}
use crate::storage_item_bag_render::field_context::{Choice, Panel, View};
#[derive(Clone, Copy, Debug)]
enum Event {
    Use(u16),
}
pub(super) struct FieldBag {
    stage: Stage,
    ui: View,
    visible: View,
    selected_count: u16,
    event: Option<Event>,
    fade: Option<PaletteFade>,
    visible_fade: (u8, u8),
    returning: Option<FieldReturn>,
    child: u16,
    open_start_on_return: bool,
    field_use_after_return: Option<u16>,
    repel_task: Option<repel::Task>,
    repel_steps: u16,
    flute_task: Option<super::super::poke_flute::Task>,
    encounter_flute: Option<(u8, Vec<u8>)>,
    callback_message: bool,
}
impl FieldBag {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"stage":format!("{:?}",self.stage),"panel":format!("{:?}",self.ui.panel),"visible_panel":format!("{:?}",self.visible.panel),"cursor":self.ui.cursor,"choices":self.ui.choices.iter().map(|c|c.label()).collect::<Vec<_>>(),"quantity":self.ui.quantity,"selected_count":self.selected_count,"item":self.ui.item,"moving_source":self.ui.source,"text":self.ui.text,"repel_task":self.repel_task.map(|t|format!("{t:?}")),"flute_task":self.flute_task.map(|t|format!("{:?}",t.phase)),"encounter_flute_delay":self.encounter_flute.as_ref().map(|(delay,_)|delay),"transition_fade":self.visible_fade})
    }
    pub(super) fn inherit_pouch_give(&mut self) {
        self.stage = Stage::PouchGive;
    }
    pub(super) fn resume_pouch(&mut self) {
        self.stage = Stage::Compatibility;
    }
    fn clear(&mut self) {
        self.ui = View::default();
    }
    fn choices(game: &FireRedGame, pocket: u8, item: u16) -> Vec<Choice> {
        let name = game
            .items
            .iter()
            .nth(item as usize)
            .map_or("", |i| i.name.as_str());
        Self::choices_for(
            pocket,
            name,
            firered_data::mail::index_of(name).is_some(),
            game.registered_item.as_deref() == Some(name),
            game.bike_riding,
            game.map.name().contains("UnionRoom"),
        )
    }
    fn choices_for(
        pocket: u8,
        name: &str,
        mail: bool,
        registered: bool,
        biking: bool,
        restricted: bool,
    ) -> Vec<Choice> {
        use Choice::*;
        if restricted {
            return if matches!(name, "TM_CASE" | "BERRY_POUCH") {
                vec![Open, Cancel]
            } else if pocket == 1 {
                vec![Cancel]
            } else {
                vec![Give, Cancel]
            };
        }
        match pocket {
            0 => {
                if mail {
                    vec![Check, Give, Toss, Cancel]
                } else {
                    vec![Use, Give, Toss, Cancel]
                }
            }
            1 => vec![
                if matches!(name, "TM_CASE" | "BERRY_POUCH") {
                    Open
                } else if name == "BICYCLE" && biking {
                    Walk
                } else {
                    Use
                },
                if registered { Deselect } else { Register },
                Cancel,
            ],
            _ => vec![Give, Toss, Cancel],
        }
    }
}
struct FieldServices<'a> {
    game: &'a mut FireRedGame,
    res: &'a mut Resources,
    input: &'a InputState,
    field: &'a mut FieldBag,
}
impl FieldServices<'_> {
    fn adapter(&mut self) -> Adapter<'_> {
        Adapter {
            game: self.game,
            res: self.res,
            input: self.input,
        }
    }
    fn cancel(&mut self) -> Action {
        self.field.clear();
        self.adapter().field_refresh();
        Action::ReturnBagInput
    }
    fn selected_name(&self) -> String {
        self.game
            .items
            .iter()
            .nth(self.field.ui.item as usize)
            .map_or(String::new(), |i| i.name.clone())
    }
    fn quantity_input(qty: u16, max: u16, new: u16, repeat: u16) -> (u16, u8, bool) {
        let direction = match repeat & 0xf0 {
            64 => Some(Direction::Up),
            128 => Some(Direction::Down),
            16 => Some(Direction::Right),
            32 => Some(Direction::Left),
            _ => None,
        };
        let next = direction.map_or(qty, |d| crate::battle::adjust_quantity(qty, max, d));
        if next != qty {
            (next, 0, true)
        } else if new & 1 != 0 {
            (qty, 1, true)
        } else if new & 2 != 0 {
            (qty, 2, true)
        } else {
            (qty, 0, false)
        }
    }
    fn context(&mut self) -> Action {
        let new = self.input.pressed_mask();
        let repeat = super::super::repeated_keys();
        match self.field.ui.panel {
            Panel::None => {
                let item = self.res.context.selected_item;
                let name = self
                    .game
                    .items
                    .iter()
                    .nth(item as usize)
                    .map_or("", |i| i.name.as_str());
                self.field.selected_count = self.game.bag.count(name);
                self.field.ui.item = item;
                self.field.ui.choices = FieldBag::choices(self.game, self.res.bag_pocket, item);
                self.field.ui.panel = Panel::Context;
                self.field.ui.cursor = 0;
            }
            Panel::Context => {
                if new & 1 != 0 {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    match self.field.ui.choices[self.field.ui.cursor as usize] {
                        Choice::Cancel => return self.cancel(),
                        Choice::Give => {
                            self.field.clear();
                            self.field.stage = Stage::Give;
                            return Action::NormalBagGive;
                        }
                        Choice::Register | Choice::Deselect => {
                            let name = self.selected_name();
                            self.game.registered_item =
                                if self.game.registered_item.as_deref() == Some(&name) {
                                    None
                                } else {
                                    Some(name)
                                };
                            return self.cancel();
                        }
                        Choice::Toss => {
                            self.field.ui.quantity = 1;
                            self.field.ui.age = 0;
                            self.field.ui.panel = if self.field.selected_count == 1 {
                                Panel::Confirm
                            } else {
                                Panel::Quantity
                            };
                            self.field.ui.cursor = 0;
                        }
                        _ => {
                            let name = self.selected_name();
                            if self
                                .game
                                .items
                                .get(&name)
                                .and_then(|i| i.field_use_func.as_ref())
                                .is_none()
                            {
                                return Action::None;
                            }
                            let item = self.field.ui.item;
                            self.field.event = Some(Event::Use(item));
                            self.field.clear();
                        }
                    }
                } else if new & 2 != 0 {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    return self.cancel();
                } else {
                    let old = self.field.ui.cursor;
                    if new & 64 != 0 {
                        self.field.ui.cursor = self.field.ui.cursor.saturating_sub(1);
                    } else if new & 128 != 0 {
                        self.field.ui.cursor =
                            (self.field.ui.cursor + 1).min(self.field.ui.choices.len() as u8 - 1);
                    }
                    if old != self.field.ui.cursor {
                        self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                }
            }
            Panel::Quantity => {
                let (qty, outcome, sound) = Self::quantity_input(
                    self.field.ui.quantity,
                    self.field.selected_count,
                    new,
                    repeat,
                );
                self.field.ui.quantity = qty;
                if sound {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if outcome == 1 {
                    self.field.ui.panel = Panel::Confirm;
                    self.field.ui.cursor = 0;
                } else if outcome == 2 {
                    return self.cancel();
                }
            }

            Panel::Confirm => {
                if new & 3 != 0 {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    if new & 1 != 0 && self.field.ui.cursor == 0 {
                        self.field.ui.panel = Panel::Receipt;
                    } else {
                        return self.cancel();
                    }
                } else if new & 64 != 0 {
                    if self.field.ui.cursor != 0 {
                        self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    self.field.ui.cursor = 0;
                } else if new & 128 != 0 {
                    if self.field.ui.cursor != 1 {
                        self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    self.field.ui.cursor = 1;
                }
            }
            Panel::Receipt => {
                if new & 3 != 0 {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    let name = self.selected_name();
                    for _ in 0..self.field.ui.quantity {
                        self.game.bag.take(&name);
                    }
                    return self.cancel();
                }
            }
            Panel::Message => {
                if new & 1 != 0 {
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    return self.cancel();
                }
            }
            Panel::Moving => {
                let p = self.res.bag_pocket as usize;
                let total = self.res.field_rows().len() as u16 + 1;
                let mut pos = BagPosition {
                    row: self.res.bag_row[p],
                    scroll: self.res.bag_scroll[p],
                };
                let (answer, moved) = pos.process(new, repeat, total, total.min(6), false);
                self.res.bag_row[p] = pos.row;
                self.res.bag_scroll[p] = pos.scroll;
                self.field.ui.row = pos.row;
                self.field.ui.scroll = pos.scroll;
                if moved {
                    self.game.sfx.play(firered_data::sfx::SE_BAG_CURSOR);
                }
                if new & 4 != 0 || answer != -1 {
                    let destination = pos.row + pos.scroll;
                    let from = self.field.ui.source;
                    let execute = new & 4 != 0 || answer >= 0;
                    self.game.sfx.play(firered_data::sfx::SE_SELECT);
                    if execute && from != destination && from + 1 != destination {
                        self.adapter().field_move_item(from, destination);
                    }
                    if from < destination && self.res.bag_row[p] > 0 {
                        self.res.bag_row[p] -= 1;
                    }
                    return self.cancel();
                }
                self.res.field_projection();
            }
        }
        Action::None
    }
}
impl Services for FieldServices<'_> {
    fn effect(&mut self, e: Effect) {
        self.adapter().effect(e);
    }
    fn query(&mut self, q: Query) -> i32 {
        self.adapter().query(q)
    }
    fn should_yield_init(&mut self) -> bool {
        self.adapter().should_yield_init()
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if task == Task::BagWaitMessage {
            // Task_UsedBlackWhiteFlute increments once per Bag callback. The
            // eighth callback starts the sound and original two-page printer;
            // neither the field callback nor the list consumes these pads.
            if let Some((elapsed, text)) = self.field.encounter_flute.take() {
                if elapsed + 1 == 8 {
                    self.game.sfx.play(firered_data::sfx::SE_GLASS_FLUTE);
                    self.field.callback_message = true;
                    self.adapter().field_callback_message(text, 2);
                } else {
                    self.field.encounter_flute = Some((elapsed + 1, text));
                }
                return Action::None;
            }
            if self.field.callback_message {
                if self.adapter().field_callback_printer(true) {return Action::None;}
                self.field.callback_message=false;self.field.clear();self.adapter().field_callback_return();
                return Action::ReturnBagInput;
            }
            if let Some(mut flute) = self.field.flute_task.take() {
                use super::super::poke_flute::{Action as FluteAction, Message, Phase};
                let active = self.adapter().field_callback_printer(flute.printing());
                let ready = flute.phase == Phase::Fanfare && self.game.sfx.wait_polled_fanfare();
                match flute.step(active, ready) {
                    FluteAction::PlayFanfare => self.game.play_poke_flute_fanfare(),
                    FluteAction::PrintAwakened => self.adapter().field_callback_message(Message::Awakened.raw().to_vec(),2),
                    FluteAction::Finish => {
                        self.field.clear();
                        self.adapter().field_callback_return();
                        return Action::ReturnBagInput;
                    }
                    FluteAction::None => {},
                }
                self.field.flute_task = Some(flute);
                return Action::None;
            }
        }
        if task == Task::BagContext && self.field.stage == Stage::Active {
            return self.context();
        }
        if task == Task::BagInput
            && self.field.stage == Stage::Active
            && self.input.is_just_pressed(GbButton::Select)
            && pocket_direction(
                self.game.button_mode,
                self.res.bag_pocket,
                0,
                self.input.pressed_mask(),
            ) == 0
        {
            let p = self.res.bag_pocket as usize;
            let index = self.res.bag_row[p] + self.res.bag_scroll[p];
            if let Some(row) = self.res.field_rows().get(index as usize) {
                let id = row.item_id;
                self.field.ui = View {
                    panel: Panel::Moving,
                    item: id,
                    source: index,
                    row: self.res.bag_row[p],
                    scroll: self.res.bag_scroll[p],
                    ..View::default()
                };
                return Action::SelectBagItem(id);
            }
        }
        let action = self.adapter().run_ready_task(task);
        if task == Task::BagWaitMessage && action == Action::ReturnBagInput {
            self.field.clear();
            self.adapter().field_refresh();
        }
        action
    }
}
impl PartyBagHost {
    fn tick_field_repel(&mut self, game: &mut FireRedGame) {
        let field = self.field_bag.as_mut().unwrap();
        let effects = field.repel_task.as_mut().unwrap().step(game.repel_steps, game.sfx.native_se_playing());
        let item = field.child;
        let Some(name) = game.items.iter().nth(usize::from(item)).map(|i| i.name.clone()) else { return; };
        let mut display = String::new();
        let mut message = Vec::new();
        for effect in effects {
            use repel::Effect::*;
            match effect {
                PlaySound => { game.sfx.play(repel::data().sound); }
                RecordUse => {
                    let payload = firered_data::quest_log::UsedItem { item, species: 0xffff, param: 0xffff }.payload();
                    game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
                }
                SetSteps => game.repel_steps = u32::from(field.repel_steps),
                RemoveItem => { game.bag.take(&name); }
                Recount => Adapter { game, res: &mut self.resources, input: &InputState::new() }.field_recount(),
                Clamp => Adapter { game, res: &mut self.resources, input: &InputState::new() }.field_clamp_after_use(),
                CopyItemName => {
                    display = if name == "ENIGMA_BERRY" {
                        game.enigma_berry
                            .as_ref()
                            .filter(|e| e.is_valid())
                            .map(|e| e.display_name())
                            .unwrap_or_else(|| game.items.display_name(&name))
                    } else {
                        game.items.display_name(&name)
                    };
                }
                ExpandUsedText => message = repel::used_text(&game.player_name, &display),
                PrintUsed | PrintLinger => {
                    let text = if *effect == PrintLinger { repel::data().linger_text.clone() } else { std::mem::take(&mut message) };
                    Adapter { game, res: &mut self.resources, input: &InputState::new() }.field_native_message(text);
                    field.stage = Stage::Active;
                    field.repel_task = None;
                    self.core.task = Task::BagWaitMessage;
                }
            }
        }
    }
    pub(super) fn initialize_field_bag(&mut self, game: &mut FireRedGame) {
        if game.menu.is_none() {
            game.menu = Some(game.new_start_menu());
        }
        self.core.context = game.native_bag_context();
        self.core.context.origin = None;
        self.core.context.bag.location = BagLocation::Field;
        self.core.context.bag.callback = Callback::Host(40);
        self.resources.context = self.core.context;
        self.resources.pending_action = None;
        self.resources.returned = false;
        self.resources.return_requested = false;
        let input = InputState::new();
        self.core.init_bag(
            Some(BagLocation::Field),
            None,
            Some(Callback::Host(40)),
            &mut Adapter {
                game,
                res: &mut self.resources,
                input: &input,
            },
        );
        let field = self.field_bag.as_mut().unwrap();
        field.stage = Stage::Active;
        field.clear();
    }
    pub(super) fn field_bag_tick(
        &mut self,
        game: &mut FireRedGame,
        input: &InputState,
    ) -> Option<bool> {
        let field = self.field_bag.as_mut()?;
        match field.stage {
            Stage::RepelWait => {
                self.tick_field_repel(game);
                Some(false)
            }
            Stage::Entry => {
                let fade = field.fade.as_mut().unwrap();
                if fade.active() {
                    fade.tick();
                } else {
                    self.initialize_field_bag(game);
                }
                Some(false)
            }
            Stage::Returning => {
                let itemfinder=field.field_use_after_return.is_some_and(|id|game.items.iter().nth(id as usize)
                    .is_some_and(|item|item.field_use_func.as_deref()==Some("ItemUseOutOfBattle_Itemfinder")));
                let escape_rope=field.field_use_after_return.is_some_and(|id|game.items.iter().nth(id as usize)
                    .is_some_and(|item|matches!(game.pokedex.item_effect(&item.name),Some(firered_data::studio_items::Effect::Escape{..}))
                        || (item.field_use_func.as_deref()==Some("ItemUseOutOfBattle_EscapeRope") && game.pokedex.item_effect(&item.name).is_none())));
                let done=if itemfinder || escape_rope {field.returning.as_mut().unwrap().step_item(game)}
                    else {field.returning.as_mut().unwrap().step_shop(game, |_| {})};
                if done {
                    if let Some(item) = field.field_use_after_return.take() {
                        let name = game.items.iter().nth(item as usize).map(|i| i.name.clone());
                        if let Some(name) = name {
                            if itemfinder {game.begin_itemfinder();}
                            else {let _ = game.use_bag_item_on_mon(&name, 0);}
                        }
                    }
                    if field.open_start_on_return {
                        let mut menu = game.new_start_menu();
                        menu.cursor = menu
                            .root_items()
                            .iter()
                            .position(|s| *s == "BAG")
                            .unwrap_or(0);
                        game.menu = Some(menu);
                    } else {
                        game.menu = None;
                    }
                    Some(true)
                } else {
                    Some(false)
                }
            }
            Stage::Compatibility => {
                self.initialize_field_bag(game);
                Some(false)
            }
            Stage::PartyEntry => {
                self.resources.context = self.core.context;
                self.core.main_callback(&mut Adapter {
                    game,
                    res: &mut self.resources,
                    input,
                });
                if self.resources.ready(&self.core) {
                    let item = self.field_bag.as_ref().unwrap().child;
                    let name = game
                        .items
                        .iter()
                        .nth(item as usize)
                        .map_or("", |i| i.name.as_str());
                    let slot = game
                        .bag
                        .slots
                        .iter()
                        .position(|(n, _)| n == name)
                        .unwrap_or(0);
                    if let Some(menu) = &mut game.menu {
                        menu.target_bag_slot = Some(slot);
                        menu.party_pick = None;
                    }
                    self.field_bag.as_mut().unwrap().stage = Stage::Compatibility;
                }
                Some(false)
            }
            Stage::Active | Stage::Give | Stage::PouchGive | Stage::Container => None,
        }
    }
    pub(super) fn field_bag_main(&mut self, game: &mut FireRedGame, input: &InputState) {
        let field = self.field_bag.as_mut().unwrap();
        self.resources.context = self.core.context;
        let mut services = FieldServices {
            game,
            res: &mut self.resources,
            input,
            field,
        };
        self.core.main_callback(&mut services);
    }
    pub(super) fn field_bag_after(&mut self, game: &mut FireRedGame) {
        let Some(field) = &mut self.field_bag else {
            return;
        };
        if field.ui.panel == Panel::Quantity {
            field.ui.age = field.ui.age.wrapping_add(1);
        }
        if field.ui.panel == Panel::Moving {
            self.resources.field_moving();
        }
        if let Some(Event::Use(item)) = field.event.take() {
            let Some(name) = game.items.iter().nth(item as usize).map(|i| i.name.clone()) else {
                return;
            };
            let party = crate::battle::StartMenu::item_needs_target(&game.items, &name);
            let function = game.items.get(&name).and_then(|i| i.field_use_func.as_deref()).unwrap_or("").to_owned();
            if function == "FieldUseFunc_BlackWhiteFlute" {
                let payload = firered_data::quest_log::UsedItem {
                    item, species: 0xffff, param: 0xffff,
                }.payload();
                game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
                let text = game.prepare_encounter_flute(&name);
                match firered_data::field_text_native::authored_source(&text) {
                    Ok(raw) => field.encounter_flute = Some((0, raw)),
                    Err(error) => self.resources.error = Some(error),
                }
                field.clear();
                self.core.task = Task::BagWaitMessage;
                return;
            }
            if function == "FieldUseFunc_VsSeeker" {
                if game.vs_seeker_allowed_here() {
                    field.field_use_after_return=Some(item);
                    self.core.exit_override=Some(Callback::Host(42));
                    self.core.task=Task::StartBagExit;
                } else {
                    let text=super::super::vs_seeker::text("Oak",&game.player_name);
                    field.callback_message=true;
                    Adapter {game,res:&mut self.resources,input:&InputState::new()}.field_callback_message(text,4);
                    self.core.task=Task::BagWaitMessage;
                }
                return;
            }
            let authored_escape = match game.pokedex.item_effect(&name) {
                Some(firered_data::studio_items::Effect::Escape { all_maps, maps, .. }) => {
                    Some(*all_maps || maps.iter().any(|m| m == game.map.name()))
                }
                _ => None,
            };
            if authored_escape.is_some()
                || (function == "ItemUseOutOfBattle_EscapeRope"
                    && game.pokedex.item_effect(&name).is_none())
            {
                let map_allowed = authored_escape.unwrap_or_else(|| {
                    game.map
                        .instance_allow_escaping()
                        .unwrap_or_else(|| GameMap::allow_escaping(game.map.name()))
                });
                if map_allowed && game.escape_destination().is_some() {
                    if let Some(section) = firered_data::quest_log::native_map_section(game.map.name()) {
                        let payload = firered_data::quest_log::UsedItem {
                            item,
                            species: 0xffff,
                            param: section,
                        }
                        .payload();
                        game.record_quest_log_event(
                            firered_data::quest_log::USED_ITEM_EVENT,
                            &payload,
                        );
                    }
                    field.field_use_after_return = Some(item);
                    self.core.exit_override = Some(Callback::Host(42));
                    self.core.task = Task::StartBagExit;
                } else {
                    let text = super::super::vs_seeker::text("Oak", &game.player_name);
                    field.callback_message = true;
                    Adapter {
                        game,
                        res: &mut self.resources,
                        input: &InputState::new(),
                    }
                    .field_callback_message(text, 4);
                    self.core.task = Task::BagWaitMessage;
                }
                return;
            }
            if function == "FieldUseFunc_PokeFlute" {
                let (task, message) = game.start_poke_flute(item);
                field.flute_task = Some(task);
                field.clear();
                Adapter { game, res: &mut self.resources, input: &InputState::new() }
                    .field_callback_message(message.raw().to_vec(),2);
                self.core.task = Task::BagWaitMessage;
                return;
            }
            if function == "FieldUseFunc_Repel" && game.pokedex.item_effect(&name).is_none() {
                let behavior = game.items.behavior_name(&name);
                if let Some(entry) = repel::data().items.iter().find(|i| i.name == behavior) {
                    field.child = item;
                    field.repel_steps = entry.steps;
                    field.repel_task = Some(repel::Task::Start);
                    field.stage = Stage::RepelWait;
                    field.clear();
                    self.tick_field_repel(game);
                    return;
                }
            }
            if party && game.party.is_empty() {
                self.core.task = Task::BagWaitMessage;
                Adapter {
                    game,
                    res: &mut self.resources,
                    input: &InputState::new(),
                }
                .effect(Effect::PrintBagNoPokemon);
                return;
            }
            if name == "TM_CASE"
                || name == "BERRY_POUCH"
                || party
                || firered_data::mail::index_of(&name).is_some()
                || matches!(function.as_str(), "FieldUseFunc_TeachyTv" | "FieldUseFunc_TownMap" | "FieldUseFunc_FameChecker")
            {
                if function == "FieldUseFunc_FameChecker" {
                    game.record_fame_checker_use();
                }
                field.child = item;
                field.stage = Stage::Container;
                self.core.exit_override = Some(Callback::Host(41));
                self.core.task = Task::StartBagExit;
            } else {
                let defer = function == "ItemUseOutOfBattle_Itemfinder"
                    || (function == "FieldUseFunc_Bike"
                    && game.biking_allowed_here()
                    && !(game.bike_riding && game.has_flag("FLAG_SYS_ON_CYCLING_ROAD")))
                    || (matches!(name.as_str(), "OLD_ROD" | "GOOD_ROD" | "SUPER_ROD")
                        && game.can_fish());
                if defer {
                    if function == "ItemUseOutOfBattle_Itemfinder" {game.game_stats.increment("GAME_STAT_USED_ITEMFINDER");}
                    field.field_use_after_return = Some(item);
                    self.core.exit_override = Some(Callback::Host(42));
                    self.core.task = Task::StartBagExit;
                    return;
                }
                let text = game.use_bag_item_on_mon(&name, 0);
                field.clear();
                if text.is_empty() {
                    self.core.exit_override = Some(Callback::Host(42));
                    self.core.task = Task::StartBagExit;
                    return;
                }
                self.core.task = Task::BagWaitMessage;
                Adapter {
                    game,
                    res: &mut self.resources,
                    input: &InputState::new(),
                }
                .field_message(&text);
            }
        }
        if matches!(self.core.callback, Callback::Host(40) | Callback::Host(42)) {
            field.open_start_on_return = self.core.callback == Callback::Host(40);
            self.core.vblank = None;
            field.stage = Stage::Returning;
            field.returning = Some(FieldReturn::new());
            field.ui = View::default();
            game.menu = None;
        } else if self.core.callback == Callback::Host(41) {
            let item = field.child;
            let name = game
                .items
                .iter()
                .nth(item as usize)
                .map_or(String::new(), |i| i.name.clone());
            if name == "TM_CASE" {
                self.begin_field_bag_tm(game);
            } else if name == "BERRY_POUCH" {
                game.bag.sort_pocket(&game.items, "BERRY_POUCH");
                let mut position = game.bag_menu_memory.berry;
                let total = PouchMenu::rows(&game.bag, &game.items).len() as u16 + 1;
                crate::party_bag_parent::sanitize_selection(
                    &mut position.row,
                    &mut position.scroll,
                    total,
                    total.min(7),
                );
                crate::party_bag_parent::update_scroll_offset(
                    &mut position.row,
                    &mut position.scroll,
                    total,
                    total.min(7),
                    4,
                );
                let mut pouch = PouchMenu::reopen(0, &game.bag, &game.items);
                pouch.row = position.row;
                pouch.scroll = position.scroll;
                pouch.cursor = usize::from(position.row + position.scroll);
                pouch.sprites=crate::berry_pouch::new_sprites(
                    &PouchMenu::rows(&game.bag,&game.items),pouch.cursor,usize::from(pouch.scroll));
                game.pouch = Some(pouch);
                self.field_bag.as_mut().unwrap().stage = Stage::Compatibility;
            } else if matches!(game.items.get(&name).and_then(|i|i.field_use_func.as_deref()),
                Some("FieldUseFunc_Medicine" | "FieldUseFunc_Ether" | "FieldUseFunc_PpUp" | "FieldUseFunc_RareCandy" | "FieldUseFunc_EvoItem" | "FieldUseFunc_SacredAsh")) {
                self.begin_medicine(game,item);
            } else if crate::battle::StartMenu::item_needs_target(&game.items, &name) {
                let slot = game
                    .bag
                    .slots
                    .iter()
                    .position(|(n, _)| *n == name)
                    .unwrap_or(0);
                if game.party.is_empty() {
                    self.initialize_field_bag(game);
                    let field = self.field_bag.as_mut().unwrap();
                    field.ui = View {
                        panel: Panel::Message,
                        text: "There is no POKéMON.".into(),
                        ..View::default()
                    };
                    self.core.task = Task::BagContext;
                } else {
                    self.core.context.party.slot = 0;
                    self.resources.context = self.core.context;
                    self.core.init_party(
                        0,
                        Some(0),
                        1,
                        false,
                        0,
                        Task::ChooseMon,
                        Callback::Host(40),
                        &mut Adapter {
                            game,
                            res: &mut self.resources,
                            input: &InputState::new(),
                        },
                    );
                    if let Some(menu) = &mut game.menu {
                        menu.target_bag_slot = Some(slot);
                        menu.party_cursor = 0;
                    }
                    self.field_bag.as_mut().unwrap().stage = Stage::PartyEntry;
                }
            } else {
                let index = game
                    .bag
                    .slots
                    .iter()
                    .position(|(n, _)| *n == name)
                    .unwrap_or(0);
                // These read-only screens do not require a party. Preserve
                // their saved Bag callback while the child receives input.
                let function = game.items.get(&name).and_then(|i| i.field_use_func.as_deref());
                let text = if function == Some("FieldUseFunc_FameChecker") {
                    game.begin_native_fame_checker_from_bag();
                    String::new()
                } else if function == Some("FieldUseFunc_TownMap") {
                    game.use_bag_item_on_mon(&name, 0)
                } else {
                    game.use_bag_item_on(index, 0)
                };
                self.field_bag.as_mut().unwrap().stage = Stage::Compatibility;
                if !text.is_empty() {
                    self.initialize_field_bag(game);
                    let f = self.field_bag.as_mut().unwrap();
                    f.ui = View {
                        panel: Panel::Message,
                        text,
                        ..View::default()
                    };
                    self.core.task = Task::BagContext;
                }
            }
        } else if field.stage == Stage::PouchGive
            && self.core.callback == Callback::RunPouch
            && self.core.task == Task::PouchInput
            && self.resources.ready(&self.core)
        {
            self.resources.returned = false;
            self.resources.return_requested = false;
            self.core.context.origin = None;
            self.field_bag.as_mut().unwrap().stage = Stage::Compatibility;
        } else if field.stage == Stage::Give
            && self.core.callback == Callback::RunBag
            && self.core.task == Task::BagInput
            && self.resources.ready(&self.core)
        {
            self.resources.returned = false;
            self.resources.return_requested = false;
            self.core.context.origin = None;
            self.core.context.bag.callback = Callback::Host(40);
            self.field_bag.as_mut().unwrap().stage = Stage::Active;
        }
    }
    pub(super) fn field_bag_vblank(&mut self, game: &mut FireRedGame) -> bool {
        let Some(field) = &mut self.field_bag else {
            return false;
        };
        if field.stage == Stage::Compatibility {
            if let Some(pouch) = &game.pouch {
                game.bag_menu_memory.berry = BagPosition {
                    row: pouch.row,
                    scroll: pouch.scroll,
                };
            }
        }
        field.visible = field.ui.clone();
        if let Some(f) = &field.fade {
            field.visible_fade = (f.bg_coeff(), f.obj_coeff());
        }
        if let Some(r) = &mut field.returning {
            r.vblank(game);
            field.visible_fade = r.visible;
        }
        matches!(
            field.stage,
            Stage::Entry | Stage::Returning | Stage::Compatibility
        )
    }
}
impl FireRedGame {
    pub(in crate::game) fn begin_native_field_bag(&mut self) {
        if self.native_party_bag_parent.is_some() {
            return;
        }
        let context = self.native_bag_context();
        let mut host = Box::new(PartyBagHost::new(context, Screen::Bag, Action::None));
        host.resources.pending_action = None;
        host.field_bag = Some(FieldBag {
            stage: Stage::Entry,
            ui: View::default(),
            visible: View::default(),
            selected_count: 0,
            event: None,
            fade: Some(PaletteFade::begin(0, 0, 16, FadeColor::Black, false)),
            visible_fade: (0, 0),
            returning: None,
            child: 0,
            open_start_on_return: true,
            field_use_after_return: None,
            repel_task: None,
            repel_steps: 0,
            flute_task: None,
            encounter_flute: None,
            callback_message: false,
        });
        self.native_party_bag_parent = Some(host);
    }
    pub(in crate::game) fn native_field_bag_yields(&self) -> bool {
        self.native_party_bag_parent
            .as_ref()
            .and_then(|h| h.field_bag.as_ref())
            .is_some_and(|f| f.stage == Stage::Compatibility)
            && (self.pouch.is_some()
                || self.mail_view.is_some()
                || self.teachy_tv.is_some()
                || self.evolution_scene.is_some()
                || self.menu.as_ref().is_some_and(|m| {
                    m.state != crate::battle::MenuState::Bag
                        && m.state != crate::battle::MenuState::Root
                }))
    }
    pub(super) fn draw_field_bag_transition(&mut self, fb: &mut FrameBuffer) -> Option<bool> {
        let field = self.native_party_bag_parent.as_ref()?.field_bag.as_ref()?;
        if matches!(field.stage, Stage::Entry | Stage::Returning) {
            let fade = field.visible_fade;
            let host = self.native_party_bag_parent.take();
            self.draw(fb);
            super::super::field_tutor_game::blend_field(fb, fade);
            self.native_party_bag_parent = host;
            Some(true)
        } else if field.stage == Stage::Compatibility {
            Some(false)
        } else {
            None
        }
    }
    pub(super) fn draw_field_bag_overlay(&self, fb: &mut FrameBuffer) {
        if let Some(h) = &self.native_party_bag_parent {
            if let Some(f) = &h.field_bag {
                if f.stage == Stage::Active {
                    h.resources.draw_field_overlay(self, fb, &f.visible);
                }
            }
        }
    }
}

#[cfg(test)]
mod original_tests {
    use super::*;
    #[test]
    fn field_context_rows_match_432_original_c_cases() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/field_bag_native/original/cases.json"
        ))
        .unwrap();
        let cases = data["context"].as_array().unwrap();
        assert_eq!(cases.len(), 432);
        let game = FireRedGame::new("PalletTown").unwrap();
        let labels = [
            "USE", "TOSS", "REGISTER", "GIVE", "CANCEL", "USE", "CHECK", "OPEN", "OPEN", "WALK",
            "DESELECT", "",
        ];
        for row in cases {
            let n = |i: usize| row[i].as_u64().unwrap();
            let name = &game.items.iter().nth(n(1) as usize).unwrap().name;
            let actual = FieldBag::choices_for(
                n(0) as u8,
                name,
                n(6) != 0,
                n(2) == 1,
                n(3) != 0,
                n(4) != 0 || n(5) != 0,
            );
            let expected: Vec<_> = row[7]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| labels[i.as_u64().unwrap() as usize])
                .collect();
            assert_eq!(
                actual.iter().map(|c| c.label()).collect::<Vec<_>>(),
                expected,
                "{row}"
            );
        }
    }
    #[test]
    fn field_quantity_matches_768_original_c_new_repeat_precedence_cases() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/field_bag_native/original/cases.json"
        ))
        .unwrap();
        let cases = data["quantity"].as_array().unwrap();
        assert_eq!(cases.len(), 768);
        for row in cases {
            let n = |i: usize| row[i].as_u64().unwrap() as u16;
            let actual = FieldServices::quantity_input(n(0), n(1), n(2), n(3));
            assert_eq!(actual, (n(4), n(5) as u8, n(6) != 0), "{row}");
        }
    }
}
