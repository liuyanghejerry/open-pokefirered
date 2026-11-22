//! Mart SELL owns the native Bag/Pouch loaders, list tasks and VBlank copies.
use super::*;
use super::party_bag_resources::{Adapter, Resources};
use crate::party_bag_parent::{Action, BagLocation, Callback, Context, Effect, Owner, Query, Screen, Services, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Container { Bag, Pouch, Tm }
pub(super) enum InventoryEvent { None, Item(String), Closed }
pub(super) struct ShopInventory {
    core: Owner,
    resources: Resources,
    container: Container,
    next: Option<Container>,
    tm: Option<Box<super::party_bag_tm_game::GameTm>>,
}

/// Intercept only item selection. Original loaders, navigation, pocket switch,
/// exit, sprite, palette and copy work still execute in the native owner.
struct SellAdapter<'a> {
    inner: Adapter<'a>,
    blocked: bool,
    text_vblank: bool,
    win0_during_vblank: bool,
    selected: Option<u16>,
    child: Option<Container>,
}
impl Services for SellAdapter<'_> {
    fn effect(&mut self, e: Effect) {
        if let Effect::SetWin0V(value) = e {
            if self.win0_during_vblank {
                self.inner.res.publish_win0_during_vblank(value);
                return;
            }
        }
        // CB2_LoadBagMenu crosses a display boundary while printing the
        // pocket and again while ListMenuInit draws the sale list. The shop's
        // retail state trace reaches states 10, 14, 14 and 18 on successive IRQs.
        if matches!(e, Effect::PrintBagPocketName | Effect::InitBagList { .. }) {
            self.text_vblank = true;
        }
        self.inner.effect(e);
    }
    fn query(&mut self, q: Query) -> i32 { self.inner.query(q) }
    fn should_yield_init(&mut self) -> bool {
        std::mem::take(&mut self.text_vblank) || self.inner.should_yield_init()
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if self.blocked && matches!(task, Task::BagInput | Task::PouchInput) { return Action::None; }
        let action = self.inner.run_ready_task(task);
        match action {
            Action::SelectBagItem(item) | Action::SelectPouchItem(item) => {
                let name = self.inner.game.items.iter().nth(usize::from(item)).map(|i| i.name.as_str());
                self.child = match name { Some("TM_CASE") => Some(Container::Tm), Some("BERRY_POUCH") => Some(Container::Pouch), _ => None };
                if self.child.is_some() { return Action::CancelBag; }
                self.inner.res.select_shop_item(item);
                self.selected = Some(item);
                Action::None
            }
            _ => action,
        }
    }
}
impl ShopInventory {
    pub(super) fn new(game: &FireRedGame) -> Self {
        let mut context = game.native_bag_context();
        context.origin = None;
        context.bag.location = BagLocation::Shop;
        context.bag.callback = Callback::Host(7);
        context.pouch.saved_callback = Callback::Host(7);
        Self::enter(context, Container::Bag)
    }
    fn enter(mut context: Context, container: Container) -> Self {
        context.selected_item = 0;
        if container==Container::Pouch {
            context.pouch.kind=crate::party_bag_parent::PouchKind::Other(2); // BERRYPOUCH_FROMMARTSELL
            context.pouch.allow_select=false;
        }
        let screen = if container == Container::Pouch { Screen::BerryPouch } else { Screen::Bag };
        let callback = if container == Container::Pouch { Callback::InitPouch } else { Callback::InitBag };
        let mut resources = Resources::new(screen, context);
        resources.initialized = false;
        Self { core: Owner::new(context, callback), resources, container, next: None, tm: None }
    }
    fn remember(&mut self, game: &mut FireRedGame) {
        if self.core.callback==Callback::RunBag && self.resources.screen==Screen::Bag {
            let p=usize::from(self.resources.bag_pocket.min(2));
            self.core.context.bag.pocket=self.resources.bag_pocket;
            self.core.context.bag.cursor[p]=self.resources.bag_row[p];
            self.core.context.bag.scroll[p]=self.resources.bag_scroll[p];
        }
        if self.core.callback==Callback::RunPouch && self.resources.screen==Screen::BerryPouch {
            self.core.context.pouch.row=self.resources.context.pouch.row;
            self.core.context.pouch.scroll=self.resources.context.pouch.scroll;
        }
        // InitBag sanitizes ALL pockets. Publish those results to the live
        // navigation caches as well, including pockets not currently shown.
        self.resources.bag_row=self.core.context.bag.cursor;
        self.resources.bag_scroll=self.core.context.bag.scroll;
        self.resources.context=self.core.context;
        game.remember_native_bag_context(self.core.context);
    }
    pub(super) fn tick(&mut self, game: &mut FireRedGame, input: &InputState, blocked: bool) -> InventoryEvent {
        if let Some(tm) = &mut self.tm {
            let idle = InputState::new();
            let outcome = tm.tick(game, if blocked { &idle } else { input });
            if let Some(item) = tm.take_sale_selection() {
                return game.items.iter().nth(usize::from(item)).map_or(InventoryEvent::None, |i| InventoryEvent::Item(i.name.clone()));
            }
            if outcome.is_some() {
                let context = self.core.context;
                *self = Self::enter(context, Container::Bag);
            }
            return InventoryEvent::None;
        }
        self.resources.context = self.core.context;
        let (selected, child) = {
            // Starting the exit fade runs the WIN0 write outside VBlank.
            // Retail queues it, then publishes both the pending and the next
            // direct write at scanlines 164 and 208 of the following refresh.
            let mut adapter = SellAdapter {
                inner: Adapter { game, res: &mut self.resources, input }, blocked,
                text_vblank: false, win0_during_vblank: self.core.callback == Callback::RunBag
                    && self.core.task != Task::StartBagExit,
                selected: None, child: None,
            };
            self.core.main_callback(&mut adapter);
            (adapter.selected, adapter.child)
        };
        if let Some(child) = child { self.next = Some(child); }
        if let Some(item) = selected { self.core.context.selected_item = item; }
        self.remember(game);
        if matches!(self.core.callback, Callback::Host(_)) {
            let context = self.core.context;
            if let Some(child) = self.next.take() {
                if child == Container::Tm {
                    let tm_context = crate::party_bag_tm::TmContext { mode: crate::party_bag_tm::Mode::Sell,
                        saved_callback: Callback::Host(7), allow_select_close: false, position: game.bag_menu_memory.tm };
                    self.container = Container::Tm;
                    self.tm = Some(Box::new(super::party_bag_tm_game::GameTm::enter(game, tm_context, 0)));
                } else { *self = Self::enter(context, child); }
            } else if self.container != Container::Bag {
                *self = Self::enter(context, Container::Bag);
            } else { return InventoryEvent::Closed; }
        }
        selected.and_then(|id| game.items.iter().nth(usize::from(id)))
            .map_or(InventoryEvent::None, |i| InventoryEvent::Item(i.name.clone()))
    }
    pub(super) fn resume(&mut self, game: &mut FireRedGame) {
        if let Some(tm) = &mut self.tm { tm.resume_sale_list(game); return; }
        self.core.context.selected_item = 0;
        self.resources.restore_shop_navigation();
        let idle = InputState::new();
        let mut a = Adapter { game, res: &mut self.resources, input: &idle };
        if self.container == Container::Pouch { a.effect(Effect::CreatePouchScrollArrows); }
        else {
            a.effect(Effect::CreateBagPocketScrollArrows);
            a.effect(Effect::CreateBagPocketSwitchArrows);
        }
        a.effect(Effect::DoScheduledBgCopies);
        self.remember(game);
    }
    pub(super) fn refresh_after_sale(&mut self, game: &mut FireRedGame) {
        if let Some(tm) = &mut self.tm { tm.refresh_after_sale(game); return; }
        let pouch = self.container == Container::Pouch;
        let mut a = Adapter { game, res: &mut self.resources, input: &InputState::new() };
        if pouch {
            a.effect(Effect::BuildPouchList);
            let total = a.query(Query::PouchItemCount) as u16 + 1;
            let mut row = self.core.context.pouch.row;
            let mut scroll = self.core.context.pouch.scroll;
            crate::party_bag_parent::sanitize_selection(&mut row, &mut scroll, total, total.min(7));
            self.core.context.pouch.row = row; self.core.context.pouch.scroll = scroll;
            a.effect(Effect::InitPouchList { row, scroll });
        } else {
            let pocket = self.core.context.bag.pocket;
            a.effect(Effect::BuildBagList(pocket));
            let total = a.query(Query::BagItemCount(pocket)) as u16 + 1;
            let p = usize::from(pocket);
            let (mut row, mut scroll) = (self.core.context.bag.cursor[p], self.core.context.bag.scroll[p]);
            crate::party_bag_parent::sanitize_selection(&mut row, &mut scroll, total, total.min(6));
            self.core.context.bag.cursor[p] = row; self.core.context.bag.scroll[p] = scroll;
            a.effect(Effect::InitBagList { pocket, cursor: row, scroll });
        }
        a.res.hold_shop_selection();
        // RunTasks wrote the new list; enqueue its copy before the next IRQ,
        // just as this callback's DoScheduledBgTilemapCopiesToVram does.
        a.effect(Effect::DoScheduledBgCopies);
        // FinalizeSale updates the module-static cursor in this callback,
        // before the receipt ACK can hand the Bag to another owner.
        self.remember(game);
    }
    pub(super) fn vblank(&mut self, game: &mut FireRedGame) {
        if let Some(tm) = &mut self.tm { tm.vblank(game); return; }
        let idle = InputState::new();
        self.core.vblank_callback(&mut Adapter { game, res: &mut self.resources, input: &idle });
        self.resources.vblank_dma();
    }
    pub(super) fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer) {
        if let Some(tm) = &self.tm { tm.draw(fb, &game.items); }
        else { self.resources.draw_bag_or_pouch(game, fb); }
    }
    pub(super) fn ready(&self) -> bool {
        self.tm.as_ref().map_or_else(|| self.resources.ready(&self.core), |tm| tm.ready())
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"ready":self.ready(),"container":format!("{:?}",self.container),"callback":format!("{:?}",self.core.callback),
            "task":format!("{:?}",self.core.task),"resources":self.resources.debug(),"tm":self.tm.as_ref().map(|t|t.debug())})
    }
}
impl FireRedGame {
    pub(super) fn shop_inventory_vblank(&mut self) {
        let Some(mut shop) = self.shop.take() else { return; };
        // InitBuyMenu has nulled VBlank. Its allocated CPU windows cannot
        // become visible until the final init callback installs the IRQ.
        if shop.phase==shop_menu::ShopPhase::BuyInit {self.shop=Some(shop);return;}
        shop.video.vblank();
        if let Some(inventory) = &mut shop.inventory { inventory.vblank(self); }
        if let Some(printer) = &mut shop.sell_printer { printer.vblank(); }
        shop.sell_windows.vblank(shop.sell_printer.as_ref().and_then(crate::mail_message::MailMessage::visible));
        if let Some(printer) = &mut shop.buy_printer { printer.vblank(); }
        shop.buy_windows.vblank(shop.buy_printer.as_ref().and_then(crate::mail_message::MailMessage::visible));
        shop.buy_list.vblank();
        if let Some(view)=&mut shop.buy_viewport {view.vblank();}
        if let Some(returning)=&mut shop.returning {returning.vblank(self);}
        self.shop = Some(shop);
    }
}
