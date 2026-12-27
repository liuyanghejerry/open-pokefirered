//! Game attachment for the original Party/Bag/Pouch Give callback owner.
//! Runtime menu memory belongs to the parent and survives resource teardown.

use super::party_bag_resources::{Adapter, Resources};
use super::*;
use crate::party_bag_parent::{
    Action, BagLocation, Callback, Context, GiveOrigin, Owner, PouchKind, Screen, Task,
};

const NATIVE_POCKETS: [usize; 3] = [0, 4, 1];

#[path = "../party_bag_field_tm.rs"]
mod field_tm;
#[path = "../party_bag_field.rs"]
mod field_bag;
#[path = "../party_medicine.rs"]
mod medicine;
#[path = "../party_pouch_use.rs"]
mod pouch_use;

pub(super) struct PartyBagHost {
    pub(super) core: Owner,
    pub(super) resources: Resources,
    callbacks: u64,
    tm: Option<Box<super::party_bag_tm_game::GameTm>>,
    parked_tm: Option<Box<super::party_bag_tm_game::GameTm>>,
    field_tm: Option<field_tm::FieldTm>,
    field_bag: Option<field_bag::FieldBag>,
    medicine: Option<Box<medicine::Medicine>>,
    pouch_use: Option<pouch_use::PouchUse>,
}

impl PartyBagHost {
    fn new(context: Context, screen: Screen, pending: Action) -> Self {
        let callback = match screen {
            Screen::Party => Callback::RunParty,
            Screen::Bag => Callback::RunBag,
            Screen::BerryPouch => Callback::RunPouch,
        };
        let mut resources = Resources::new(screen, context);
        resources.pending_action = Some(pending);
        Self {
            core: Owner::new(context, callback),
            resources,
            callbacks: 0,
            tm: None,
            parked_tm: None,
            field_tm: None,
            field_bag: None,
            medicine: None,
            pouch_use: None,
        }
    }

    fn synchronize(&mut self, game: &mut FireRedGame) {
        // UI ListMenu positions and the core's loader-produced positions use
        // the same row/scroll representation. InitList replaces these caches
        // after the original sanitize/offset operations have finished.
        if self.core.callback == Callback::RunBag && self.resources.screen == Screen::Bag {
            self.core.context.bag.pocket = self.resources.bag_pocket;
            let pocket = self.resources.bag_pocket.min(2) as usize;
            self.core.context.bag.cursor[pocket] = self.resources.bag_row[pocket];
            self.core.context.bag.scroll[pocket] = self.resources.bag_scroll[pocket];
        }
        self.resources.bag_row = self.core.context.bag.cursor;
        self.resources.bag_scroll = self.core.context.bag.scroll;
        if let Some(pouch) = &game.pouch {
            if self.core.callback == Callback::RunPouch {
                self.core.context.pouch.row = pouch.row;
                self.core.context.pouch.scroll = pouch.scroll;
            }
        }
        self.resources.context = self.core.context;
        if self.resources.return_requested
            && self.resources.ready(&self.core)
            && matches!(self.core.callback, Callback::RunBag | Callback::RunPouch)
        {
            self.resources.returned = true;
        }
        game.remember_native_bag_context(self.core.context);
        game.native_party_bag_memory = self.core.context;
        game.native_party_give_origin = self.core.context.origin;
        if let Some(menu) = &mut game.menu {
            if self.resources.screen == Screen::Bag {
                menu.bag_pocket = NATIVE_POCKETS[self.core.context.bag.pocket.min(2) as usize];
                let pocket = self.core.context.bag.pocket.min(2) as usize;
                menu.bag_first = usize::from(self.core.context.bag.scroll[pocket]);
                menu.cursor = menu.bag_first + usize::from(self.core.context.bag.cursor[pocket]);
            }
        }
    }

    fn ready_to_release(&self, game: &FireRedGame) -> bool {
        if !self.resources.ready(&self.core) {
            return false;
        }
        match (self.core.callback, self.core.task, self.core.context.origin) {
            (
                Callback::RunParty,
                Task::ChooseMon | Task::SelectionInput,
                Some(GiveOrigin::PartySelected { .. }),
            ) => game.native_party_item_give.is_none(),
            (Callback::RunBag, Task::BagInput, Some(GiveOrigin::NormalBag { .. })) => {
                self.resources.returned
            }
            (Callback::RunPouch, Task::PouchInput, Some(GiveOrigin::NormalPouch { .. })) => {
                self.resources.returned
            }
            // A refused GIVE with no Party never left the originating screen.
            (Callback::RunBag, Task::BagInput, None)
            | (Callback::RunPouch, Task::PouchInput, None) => true,
            _ => false,
        }
    }

    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({
            "callback":format!("{:?}",self.core.callback),
            "task":format!("{:?}",self.core.task),
            "main_state":self.core.main_state,"sub_state":self.core.sub_state,
            "ready":self.tm.as_ref().map_or_else(||self.resources.ready(&self.core),|tm|tm.ready()),
            "callbacks":self.callbacks,"origin":format!("{:?}",self.core.context.origin),
            "party_slot":self.core.context.party.slot,
            "selected_item":self.core.context.selected_item,
            "bag_pocket":self.core.context.bag.pocket,
            "bag_row":self.core.context.bag.cursor,"bag_scroll":self.core.context.bag.scroll,
            "pouch_kind":format!("{:?}",self.core.context.pouch.kind),
            "pouch_row":self.core.context.pouch.row,"pouch_scroll":self.core.context.pouch.scroll,
            "vblank":format!("{:?}",self.core.vblank),
            "win0":self.core.win0.map(|win|[win.position,win.speed]),
            "resources":self.resources.debug(),
            "tm":self.tm.as_ref().map(|tm|tm.debug()),
            "field_tm":self.field_tm.as_ref().map(|field|field.debug()),
            "field_bag":self.field_bag.as_ref().map(|field|field.debug()),
            "medicine":self.medicine.as_ref().map(|m|m.debug()),
            "pouch_use":self.pouch_use.as_ref().map(|p|p.debug()),
        })
    }
}

impl FireRedGame {
    fn give_parent_context(&self) -> Context {
        let mut context = self.native_bag_context();
        context.origin = None;
        if let Some(menu) = &self.menu {
            context.party.menu_type = 0;
            context.party.layout = 0;
            context.party.action = 0;
            context.party.slot = menu.party_cursor.min(5) as u8;
            context.party.exit_callback = Callback::Host(0);
            if menu.state == crate::battle::MenuState::Bag {
                if let Some(pocket) = NATIVE_POCKETS.iter().position(|p| *p == menu.bag_pocket) {
                    context.bag.pocket = pocket as u8;
                    context.bag.scroll[pocket] = menu.bag_first as u16;
                    context.bag.cursor[pocket] = menu.cursor.saturating_sub(menu.bag_first) as u16;
                }
            }
        }
        context
    }

    fn install_give_parent(
        &mut self,
        context: Context,
        screen: Screen,
        action: Action,
        input: &InputState,
        pouch_sprites: Option<&crate::storage_item_bag_render::BagSprites>,
    ) {
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        let state = match screen {
            Screen::Party => crate::battle::MenuState::Party,
            Screen::Bag | Screen::BerryPouch => crate::battle::MenuState::Bag,
        };
        if let Some(menu) = &mut self.menu {
            // Keep the Party ITEM popup on the closing callback's framebuffer.
            let old_state = menu.state;
            menu.adopt_give_parent_screen(state);
            if screen == Screen::Party {
                menu.state = old_state;
            }
        }
        let inherited=self.native_party_bag_parent.as_mut().and_then(|old|old.field_bag.take());
        let mut host = Box::new(PartyBagHost::new(context, screen, action));
        if let Some(mut field)=inherited{field.inherit_pouch_give();host.field_bag=Some(field);}
        host.resources.adopt_existing_screen(self);
        if let Some(sprites)=pouch_sprites {host.resources.adopt_pouch_sprites(sprites);}
        self.native_party_bag_parent = Some(host);
        // This replaces the rest of the originating menu's current callback.
        // Its ready task consumes the already selected action once, then runs
        // the original AnimateSprites/copy/palette tail in this same frame.
        self.tick_native_party_bag(input);
    }

    pub(super) fn begin_native_party_select_bag(&mut self, mon: usize, input: &InputState) {
        if self.party.get(mon).is_none_or(|member| member.is_egg) {
            return;
        }
        let mut context = self.give_parent_context();
        context.party.slot = mon as u8;
        context.bag.bag_open = false;
        self.install_give_parent(context, Screen::Party, Action::PartyItemGive, input, None);
    }

    pub(super) fn begin_native_bag_give(&mut self, name: String, _slot: usize, input: &InputState) {
        let mut context = self.give_parent_context();
        context.selected_item = self.items.index_of(&name).unwrap_or(0) as u16;
        context.bag.location = BagLocation::Field;
        context.bag.callback = Callback::Host(0);
        context.bag.bag_open = true;
        self.install_give_parent(context, Screen::Bag, Action::NormalBagGive, input, None);
    }

    pub(super) fn begin_native_pouch_give(
        &mut self,
        name: String,
        pouch: &PouchMenu,
        input: &InputState,
    ) {
        let mut context = self.give_parent_context();
        context.selected_item = self.items.index_of(&name).unwrap_or(0) as u16;
        context.pouch.kind = PouchKind::Normal;
        context.pouch.allow_select = true;
        context.pouch.saved_callback = Callback::Host(0);
        context.pouch.row = pouch.row;
        context.pouch.scroll = pouch.scroll;
        self.install_give_parent(context, Screen::BerryPouch, Action::NormalPouchGive, input, Some(&pouch.sprites));
    }

    /// Imported/older callers can already be on the ordinary berry picker.
    /// They still use the native transaction and the Pouch return callback.
    pub(super) fn resume_native_pouch_give_pick(
        &mut self,
        name: String,
        row: usize,
        mon: usize,
        input: &InputState,
    ) {
        let pouch = PouchMenu::reopen(row, &self.bag, &self.items);
        let mut context = self.give_parent_context();
        context.pouch.kind = PouchKind::Normal;
        context.pouch.row = pouch.row;
        context.pouch.scroll = pouch.scroll;
        context.pouch.saved_callback = Callback::Host(0);
        context.selected_item = self.items.index_of(&name).unwrap_or(0) as u16;
        context.party.bag_item = context.selected_item;
        context.party.action = 5;
        context.party.slot = if mon == usize::MAX {
            0
        } else {
            mon.min(5) as u8
        };
        context.party.exit_callback = Callback::ReturnToBerryPouch;
        context.origin = Some(GiveOrigin::NormalPouch {
            pouch: context.pouch,
        });
        self.install_give_parent(
            context,
            Screen::Party,
            if mon == usize::MAX {
                Action::CancelParty
            } else {
                Action::SelectMon(mon as u8)
            },
            input,
            None,
        );
    }

    pub(super) fn tick_native_party_bag(&mut self, input: &InputState) {
        let Some(mut host) = self.native_party_bag_parent.take() else {
            return;
        };
        if host.medicine_tick(self,input) {self.native_party_bag_parent=Some(host);return;}
        if let Some(finished)=host.pouch_use_tick(self,input) {
            if !finished {self.native_party_bag_parent=Some(host);}return;
        }
        if let Some(finished)=host.field_bag_tick(self,input){
            if !finished{self.native_party_bag_parent=Some(host);}return;
        }
        match host.tick_field_tm_transition(self) {
            field_tm::Transition::Finished => return,
            field_tm::Transition::Owned => {
                self.native_party_bag_parent = Some(host);
                return;
            }
            field_tm::Transition::None => {}
        }
        if let Some(tm) = &mut host.tm {
            let field = tm.mode() == crate::party_bag_tm::Mode::Field;
            let outcome = tm.tick(self, input);
            if let Some(outcome) = outcome {
                if field {
                    host.finish_field_tm(self, outcome);
                    host.callbacks += 1;
                    self.native_party_bag_parent = Some(host);
                    return;
                }
                let (item, callback) = match outcome {
                    crate::party_bag_tm::Outcome::Selected(item) => (item, Callback::GiveHoldItem),
                    crate::party_bag_tm::Outcome::Cancelled => (0, Callback::ReturnToSelectingBag),
                    // This owner only creates GiveParty leaves below. Field
                    // USE must be routed by its own item-use continuation.
                    crate::party_bag_tm::Outcome::Use(_) => {
                        unreachable!("Party GIVE cannot produce a TM USE outcome")
                    }
                };
                host.core.context.selected_item = item;
                host.core.callback = callback;
                host.core.main_state = 0;
                host.parked_tm = host.tm.take();
            }
            host.callbacks += 1;
            self.native_party_bag_parent = Some(host);
            return;
        }
        host.resources.context = host.core.context;
        if host.field_bag.is_some(){host.field_bag_main(self,input);}else{
            let mut services=Adapter{game:self,res:&mut host.resources,input};host.core.main_callback(&mut services);
        }
        host.field_bag_after(self);
        if let Some(request) = host.resources.tm_requested.take() {
            if request == Callback::GoToTmCaseGive {
                let position = self.bag_menu_memory.tm;
                let context = crate::party_bag_tm::TmContext {
                    mode: crate::party_bag_tm::Mode::GiveParty,
                    saved_callback: Callback::ReturnToSelectingBag,
                    allow_select_close: false,
                    position,
                };
                host.tm = Some(Box::new(super::party_bag_tm_game::GameTm::enter(
                    self,
                    context,
                    host.core.context.selected_item,
                )));
            } else if let Some(mut tm) = host.parked_tm.take() {
                tm.reopen(self);
                host.tm = Some(tm);
            } else {
                // The old field TM tab has no native TM owner to reopen.
                // Keep that explicit compatibility path separate from the
                // fully owned PARTY container callback implemented above.
                if let Some(menu) = &mut self.menu {
                    menu.adopt_give_parent_screen(crate::battle::MenuState::Bag);
                    menu.bag_pocket = 2;
                }
                host.core.callback = Callback::Host(0);
            }
        }
        host.callbacks += 1;
        host.synchronize(self);
        if host.field_bag.is_none() && (host.ready_to_release(self) || matches!(host.core.callback, Callback::Host(_))) {
            if host.core.callback == Callback::RunParty {
                // Standard prompts become the generic Party renderer's normal
                // band again; its message field is reserved for result ACKs.
                if let Some(menu) = &mut self.menu {
                    menu.message.clear();
                }
            }
            self.native_party_give_origin = None;
            self.native_party_bag_memory.origin = None;
            return;
        }
        self.native_party_bag_parent = Some(host);
    }

    pub(super) fn native_party_bag_vblank(&mut self) {
        let Some(mut host) = self.native_party_bag_parent.take() else {
            return;
        };
        if host.medicine_vblank(self) {self.native_party_bag_parent=Some(host);return;}
        if host.field_bag_vblank(self){self.native_party_bag_parent=Some(host);return;}
        if host.field_tm_vblank(self) {
            self.native_party_bag_parent = Some(host);
            return;
        }
        if let Some(tm) = &mut host.tm {
            tm.vblank(self);
            host.resources.vblank_dma();
            self.native_party_bag_parent = Some(host);
            return;
        }
        if host.resources.tm_vblank_retained {
            if let Some(tm) = &mut host.parked_tm {
                tm.vblank(self);
                host.resources.vblank_dma();
                self.native_party_bag_parent = Some(host);
                return;
            }
        }
        let input = InputState::default();
        let mut services = Adapter {
            game: self,
            res: &mut host.resources,
            input: &input,
        };
        host.core.vblank_callback(&mut services);
        // VBlankIntr runs the scene OAM/palette callback before the global
        // DMA3 manager. Global copies also progress when the scene is NULL.
        host.resources.vblank_dma();
        self.native_party_bag_parent = Some(host);
    }

    pub(super) fn native_party_bag_child_close(&mut self, writer: bool) {
        let Some(mut host) = self.native_party_bag_parent.take() else {
            return;
        };
        let input = InputState::default();
        let mut services = Adapter {
            game: self,
            res: &mut host.resources,
            input: &input,
        };
        if writer {
            host.core.exit_override = Some(
                if host
                    .core
                    .context
                    .origin
                    .is_some_and(GiveOrigin::uses_new_party_picker)
                {
                    Callback::WriteMailToGiveMonFromBag
                } else {
                    Callback::WriteMailToGiveMon
                },
            );
        }
        host.core.close_party(&mut services);
        self.native_party_bag_parent = Some(host);
    }

    pub(super) fn native_parent_mail_finished(
        &mut self,
        wrote: bool,
        previous: Option<String>,
    ) -> bool {
        let Some(mut host) = self.native_party_bag_parent.take() else {
            return false;
        };
        host.resources.previous_item = previous;
        let input = InputState::default();
        let mut services = Adapter {
            game: self,
            res: &mut host.resources,
            input: &input,
        };
        host.core.written_mail_return(wrote, &mut services);
        self.native_party_bag_parent = Some(host);
        true
    }

    pub(super) fn update_native_parent_menu(
        &mut self,
        input: &InputState,
    ) -> Option<crate::battle::MenuAction> {
        let got_dex = self.has_flag("FLAG_SYS_POKEDEX_GET");
        let refs: Vec<_> = self.party.iter().collect();
        let held: Vec<_> = self
            .party
            .iter()
            .map(|member| member.held_item.is_some())
            .collect();
        let menu = self.menu.as_mut()?;
        menu.update_menu_input(
            input,
            &self.bag,
            &self.items,
            &self.dex_seen,
            &self.dex_caught,
            got_dex,
            self.party.len(),
            &held,
            &refs,
            self.registered_item.as_deref(),
            self.got_bike,
            &mut self.sfx,
        );
        menu.request.take()
    }

    pub(super) fn draw_native_party_bag(&mut self, fb: &mut FrameBuffer) -> bool {
        if self.native_party_bag_parent.as_ref().is_some_and(|h| h.medicine_uses_summary()) {
            return self.draw_active_menu(fb);
        }
        if let Some(drawn)=self.draw_field_bag_transition(fb){return drawn;}
        if let Some(drawn) = self.draw_field_tm_transition(fb) {
            return drawn;
        }
        let Some(host) = &self.native_party_bag_parent else {
            return false;
        };
        if host.medicine_draw(self,fb) {return true;}
        if let Some(tm) = &host.tm {
            tm.draw(fb, &self.items);
            return true;
        }
        if host.resources.tm_vblank_retained {
            if let Some(tm) = &host.parked_tm {
                tm.draw(fb, &self.items);
                return true;
            }
        }
        if host.resources.draw_bag_or_pouch(self, fb) {
            self.draw_field_bag_overlay(fb);
            return true;
        }
        if !host.resources.initialized {
            fb.clear(Rgba::BLACK);
            return true;
        }
        if let Some(menu) = &self.menu {
            let party = match &self.native_party_item_give {
                Some(child) => child.displayed_party(&self.party),
                None => std::borrow::Cow::Borrowed(self.party.as_slice()),
            };
            let fade = host.resources.visible_fade.unwrap_or_else(|| {
                crate::fade::PaletteFade::begin(0, 0, 0, crate::fade::FadeColor::Black, false)
            });
            menu.draw_give_party_faded(fb, &party, &fade, host.resources.std_message_visible);
            if let Some(child) = &self.native_party_item_give {
                child.draw_with_fade(self, fb, fade.bg_coeff());
            }
            host.resources.draw_message(fb);
        }
        true
    }
}
