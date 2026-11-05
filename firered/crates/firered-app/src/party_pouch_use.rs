//! Field Berry Pouch USE owns its fade, message and return callback.
use super::*;
use crate::party_bag_parent::{Effect, Query, Services};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage { Exit, Medicine, Message, Return }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route { Party, NoPokemon, Oak }

fn route(item_type: Option<&str>, function: Option<&str>, party_count: usize) -> Route {
    // Task_BerryPouch_Use checks the party before calling the item's function.
    if party_count == 0 && item_type == Some("PARTY_MENU") { return Route::NoPokemon; }
    match function {
        Some("FieldUseFunc_Medicine" | "FieldUseFunc_Ether" | "FieldUseFunc_PpUp"
            | "FieldUseFunc_RareCandy" | "FieldUseFunc_EvoItem") => Route::Party,
        _ => Route::Oak,
    }
}

pub(super) struct PouchUse {
    stage: Stage,
    item: u16,
    wait_a: bool,
    from_field: bool,
}
impl PouchUse {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"stage":format!("{:?}",self.stage),"item":self.item,
            "wait_a":self.wait_a,"from_field":self.from_field})
    }
}

fn oak_text(player: &str) -> Vec<u8> {
    let raw = include_bytes!("../../../assets/berry_pouch_use_native/OakForbidsUseOfItemHere.bin");
    let mut name = firered_data::quest_log::text::encode_name(player);
    name.pop();
    let mut text = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i..].starts_with(&[0xfd, 1]) { text.extend_from_slice(&name); i += 2; }
        else { text.push(raw[i]); i += 1; }
    }
    text
}

impl FireRedGame {
    pub(in crate::game) fn begin_native_pouch_use(&mut self, name: String, pouch: &PouchMenu, input: &InputState) {
        let item = self.items.index_of(&name).unwrap_or(0) as u16;
        let data = self.items.get(&name);
        let route = route(data.and_then(|d|d.item_type.as_deref()),
            data.and_then(|d|d.field_use_func.as_deref()), self.party.len());
        let from_field = self.menu.is_none();
        let mut context = self.give_parent_context();
        context.selected_item = item;
        context.pouch.kind = PouchKind::Normal;
        context.pouch.allow_select = true;
        context.pouch.saved_callback = Callback::Host(0);
        context.pouch.row = pouch.row;
        context.pouch.scroll = pouch.scroll;
        if self.menu.is_none() { self.menu = Some(self.new_start_menu()); }
        self.menu.as_mut().unwrap().adopt_give_parent_screen(crate::battle::MenuState::Bag);
        let inherited = self.native_party_bag_parent.as_mut().and_then(|old|old.field_bag.take());
        let mut host = Box::new(PartyBagHost::new(context, Screen::BerryPouch, Action::None));
        if let Some(mut field) = inherited {
            field.inherit_pouch_give();
            host.field_bag = Some(field);
        }
        host.resources.pending_action = None;
        host.resources.adopt_existing_screen(self);
        host.resources.adopt_pouch_sprites(&pouch.sprites);
        host.core.vblank = Some(Screen::BerryPouch);
        host.pouch_use = Some(PouchUse { stage: if route == Route::Party {Stage::Exit} else {Stage::Message},
            item, wait_a: route == Route::NoPokemon, from_field });
        if route == Route::Party {
            host.core.exit_override = Some(Callback::Host(44));
            host.core.task = Task::StartPouchExit;
        } else {
            host.core.task = Task::PouchWaitMessage;
            let mut adapter = Adapter { game: self, res: &mut host.resources, input };
            if route == Route::NoPokemon {
                adapter.effect(Effect::PrintPouchNoPokemon);
            } else {
                adapter.pouch_use_message(oak_text(&adapter.game.player_name), 4);
            }
        }
        self.native_party_bag_parent = Some(host);
        self.tick_native_party_bag(input);
    }
}

struct PouchServices<'a> {
    adapter: Adapter<'a>,
    wait_a: bool,
}
impl Services for PouchServices<'_> {
    fn effect(&mut self, e: Effect) { self.adapter.effect(e); }
    fn query(&mut self, q: Query) -> i32 { self.adapter.query(q) }
    fn should_yield_init(&mut self) -> bool { self.adapter.should_yield_init() }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if task == Task::PouchWaitMessage {
            if self.adapter.finish_pouch_use_message(self.wait_a) { Action::ReturnPouchInput }
            else { Action::None }
        } else { self.adapter.run_ready_task(task) }
    }
}

impl PartyBagHost {
    pub(super) fn return_from_medicine(&mut self, game: &mut FireRedGame) {
        let Some(pouch) = &mut self.pouch_use else { self.initialize_field_bag(game); return; };
        pouch.stage = Stage::Return;
        self.resources.pending_action = None;
        self.resources.returned = false;
        self.resources.return_requested = false;
        self.resources.context = self.core.context;
        self.core.init_pouch(None, None, None, &mut Adapter {
            game, res: &mut self.resources, input: &InputState::new(),
        });
    }
    pub(super) fn pouch_use_tick(&mut self, game: &mut FireRedGame, input: &InputState) -> Option<bool> {
        let use_ = self.pouch_use.as_ref()?;
        if use_.stage == Stage::Medicine { return None; }
        if use_.stage == Stage::Exit && self.core.callback == Callback::Host(44) {
            let item = use_.item;
            self.pouch_use.as_mut().unwrap().stage = Stage::Medicine;
            self.begin_medicine(game, item);
            return Some(false);
        }
        let wait_a = use_.wait_a;
        self.resources.context = self.core.context;
        self.core.main_callback(&mut PouchServices {
            adapter: Adapter { game, res: &mut self.resources, input }, wait_a,
        });
        self.callbacks += 1;
        self.synchronize(game);
        if matches!(self.pouch_use.as_ref().unwrap().stage, Stage::Message | Stage::Return)
            && self.core.callback == Callback::RunPouch && self.core.task == Task::PouchInput
            && self.resources.ready(&self.core) {
            let use_ = self.pouch_use.take().unwrap();
            if use_.from_field { game.menu = None; }
            if let Some(field) = &mut self.field_bag { field.resume_pouch(); }
            return Some(self.field_bag.is_none());
        }
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn berry_pouch_use_routes_match_original_c_for_all_ordinary_berries() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/berry_pouch_use_native/cases.json")).unwrap();
        let game = FireRedGame::new("PalletTown").unwrap();
        let rows = cases["routes"].as_array().unwrap();
        assert_eq!(rows.len(), 294);
        for row in rows {
            let name = row["item"].as_str().unwrap();
            let item = game.items.get(name).unwrap();
            assert_eq!(item.field_use_func.as_deref(), row["function"].as_str(), "{name}");
            assert_eq!(item.item_type.as_deref(), Some(if row["type"] == 1 {"PARTY_MENU"} else {"BAG_MENU"}));
            let expected = match row["result"].as_u64().unwrap() {
                1 => Route::Party, 2 => Route::NoPokemon, 3 => Route::Oak, _ => panic!("{row}"),
            };
            assert_eq!(route(item.item_type.as_deref(), item.field_use_func.as_deref(),
                row["party_count"].as_u64().unwrap() as usize), expected, "{row}");
        }
        for case in cases["return_positions"].as_array().unwrap() {
            let n=|key:&str|case[key].as_u64().unwrap() as u16;
            let (mut row,mut scroll)=(n("row"),n("scroll"));
            let total=n("count")-n("removed")+1;
            crate::party_bag_parent::sanitize_selection(&mut row,&mut scroll,total,total.min(7));
            crate::party_bag_parent::update_scroll_offset(&mut row,&mut scroll,total,total.min(7),4);
            assert_eq!((row,scroll),(n("after_row"),n("after_scroll")),"{case}");
        }
    }
}
