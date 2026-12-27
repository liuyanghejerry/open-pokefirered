//! Field-party and Bag GIVE tasks, including native switch confirmation.
//! Message helpers run after their priority-zero parent; video publication is
//! owned by the actual Game VBlank, rather than the text or draw callback.
use super::*;
use crate::mail_message::{MailMessage, Sound};
use firered_data::TextWindow;
use std::borrow::Cow;

const SWITCH: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_PkmnAlreadyHoldingItemSwitch.bin");
const SWITCHED: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_SwitchedPkmnItem.bin");
const GIVEN: &[u8] = include_bytes!("../../../../assets/party_item_native/gText_PkmnWasGivenItem.bin");
const TAKEN: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_ReceivedItemFromPkmn.bin");
const NOT_HOLDING: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_PkmnNotHolding.bin");
const REMOVE_MAIL: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_RemoveMailBeforeItem.bin");
const BAG_FULL: &[u8] =
    include_bytes!("../../../../assets/party_item_native/gText_BagFullCouldNotRemoveItem.bin");
const YES_NO: &[u8] = include_bytes!("../../../../assets/mailbox_native/gText_YesNo.bin");
const SELECTOR: &[u8] = include_bytes!("../../../../assets/mailbox_native/gText_SelectorArrow2.bin");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    WaitEntry,
    WaitCancelEntry,
    WaitQuestion,
    SwitchInput,
    UpdateHeld,
    ReturnAfterText,
    WriteAfterText,
    Close,
    ChooseMon,
    ParentHandoff,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handoff {
    Writer,
    Bag,
    ParentClose { writer: bool },
}
struct Helper {
    printer: MailMessage,
    keep_open: bool,
}

pub(super) struct PartyItemGive {
    mon: usize,
    item: String,
    previous: Option<String>,
    from_bag: bool,
    origin: Option<crate::party_bag_parent::GiveOrigin>,
    parent_handoff: Option<Handoff>,
    task: Task,
    helper: Option<Helper>,
    cursor: u8,
    yesno_queued: Option<Option<TextWindow>>,
    yesno_visible: Option<TextWindow>,
    held_deferred: bool,
    held_pending: bool,
    clear_pending: bool,
    reserved_mail: bool,
    close_to_writer: bool,
    callbacks: u64,
    taking: bool,
    remove_menu_pending: bool,
}

fn encoded(s: &str) -> Vec<u8> {
    firered_data::quest_log::text::encode_name(s)
}
fn expand(template: &[u8], first: &[u8], second: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&c) = template.get(at) {
        at += 1;
        if c == 0xff {
            break;
        }
        if c == 0xfd {
            let which = template[at];
            at += 1;
            let bytes = if which == 2 { first } else { second };
            out.extend(bytes.iter().copied().take_while(|b| *b != 0xff));
        } else {
            out.push(c);
        }
    }
    out.push(0xff);
    out
}
impl PartyItemGive {
    fn fresh(game: &FireRedGame, mon: usize, item: String, from_bag: bool) -> Self {
        Self {
            mon,
            item,
            previous: game.party[mon].held_item.clone(),
            from_bag,
            origin: None,
            parent_handoff: None,
            task: Task::ReturnAfterText,
            helper: None,
            cursor: 0,
            yesno_queued: None,
            yesno_visible: None,
            held_deferred: false,
            held_pending: false,
            clear_pending: false,
            reserved_mail: false,
            close_to_writer: false,
            callbacks: 0,
            taking: false,
            remove_menu_pending: false,
        }
    }
    fn active(&self) -> bool {
        self.helper.as_ref().is_some_and(|h| h.printer.active())
    }
    fn message(
        &mut self,
        game: &mut FireRedGame,
        bytes: Vec<u8>,
        keep_open: bool,
    ) -> Result<(), String> {
        game.native_enable_text_speedup(); // PartyMenuPrintText
        let mut printer =
            MailMessage::party(bytes, game.text_speed).map_err(|e| format!("{e:?}"))?;
        if let Some(old) = &self.helper {
            printer
                .reuse_window(&old.printer)
                .map_err(|e| format!("{e:?}"))?;
        }
        self.helper = Some(Helper { printer, keep_open });
        Ok(())
    }
    fn named_message(
        &mut self,
        game: &mut FireRedGame,
        template: &[u8],
        keep: bool,
    ) -> Result<(), String> {
        let name = encoded(game.party[self.mon].display_name());
        let new = encoded(&game.items.display_name(&self.item));
        let old = encoded(
            &game
                .items
                .display_name(self.previous.as_deref().unwrap_or("NONE")),
        );
        let (a, b) = if template == SWITCHED {
            (&new, &old)
        } else if template == SWITCH {
            (&name, &old)
        } else {
            (&name, &new)
        };
        if template == GIVEN || template == SWITCHED || template == TAKEN {
            let species = game
                .pokedex
                .native_species_id(game.party[self.mon].species_or_egg())
                .unwrap_or(0);
            let new_id = game.items.index_of(&self.item).unwrap_or(0) as u16;
            let mut payload = Vec::new();
            let id = if template == SWITCHED {
                let old_id = game
                    .items
                    .index_of(self.previous.as_deref().unwrap_or("NONE"))
                    .unwrap_or(0) as u16;
                payload.extend_from_slice(&old_id.to_le_bytes());
                payload.extend_from_slice(&new_id.to_le_bytes());
                9
            } else {
                payload.extend_from_slice(&new_id.to_le_bytes());
                if template == TAKEN {
                    8
                } else if self.from_bag {
                    6
                } else {
                    5
                }
            };
            payload.extend_from_slice(&species.to_le_bytes());
            game.record_quest_log_event(id, &payload);
        }
        self.message(game, expand(template, a, b), keep)
    }
    fn begin(
        game: &mut FireRedGame,
        mon: usize,
        item: String,
        from_bag: bool,
        input: &InputState,
    ) -> Result<Box<Self>, String> {
        let mut host = Box::new(Self::fresh(game, mon, item, from_bag));
        host.origin = game.native_party_give_origin;
        if let Some(origin) = host.origin {
            host.from_bag = origin.uses_new_party_picker();
        }
        if host
            .previous
            .as_deref()
            .is_some_and(|i| firered_data::mail::index_of(i).is_some())
        {
            host.message(game, REMOVE_MAIL.to_vec(), true)?;
            host.task = Task::UpdateHeld;
        } else if host.previous.is_some() {
            host.named_message(game, SWITCH, true)?;
            host.task = Task::WaitQuestion;
        } else {
            host.give(game)?;
        }
        if let Some(menu) = &mut game.menu {
            menu.state = crate::battle::MenuState::Party;
            menu.party_pick = None;
        }
        host.run_helper(game, input)?; // newly created priority-one task, same RunTasks
        if host.task == Task::Close {
            if let Some(menu) = &mut game.menu {
                menu.advance_owned_party_fade();
            }
        }
        Ok(host)
    }
    fn give(&mut self, game: &mut FireRedGame) -> Result<(), String> {
        let is_mail = firered_data::mail::index_of(&self.item).is_some();
        if !is_mail && self.previous.is_none() {
            // DisplayGaveHeldItemMessage records its Quest Log snapshot before
            // GiveItemToMon and RemoveBagItem, unlike the switch callback.
            self.named_message(game, GIVEN, false)?;
            game.party[self.mon].held_item = Some(self.item.clone());
            game.party[self.mon].bind_enigma_berry(game.enigma_berry.clone().map(std::sync::Arc::new));
            game.bag.take(&self.item);
            self.held_deferred = true;
            self.task = Task::UpdateHeld;
            return Ok(());
        }
        if is_mail && !game.native_mail_allocation_available() {
            // Invalid imported references are outside native C's valid domain;
            // do not consume an item or bind them to a new sender.
            self.message(game, encoded("There is no space for more MAIL."), false)?;
            self.task = Task::ReturnAfterText;
            return Ok(());
        }
        if !game.bag.take(&self.item) {
            return Err("The item is no longer in the BAG.".into());
        }
        if let Some(old) = &self.previous {
            if !game.bag.add(old, 1) {
                game.bag.add(&self.item, 1);
                let pocket = game.items.get(old).and_then(|d| d.pocket.as_deref());
                let container = match pocket {
                    Some("TM_CASE") => "TM CASE",
                    Some("BERRY_POUCH") => "BERRY POUCH",
                    _ => "BAG",
                };
                self.message(game, expand(BAG_FULL, &encoded(container), &[0xff]), false)?;
                self.task = if self.from_bag {
                    Task::UpdateHeld
                } else {
                    Task::ReturnAfterText
                };
                return Ok(());
            }
        }
        if is_mail {
            if self.from_bag {
                // Original Bag route reserves stationery now, but GiveMailToMon
                // does not allocate/write MON_DATA_MAIL until the exit callback.
                self.reserved_mail = true;
                self.start_close(game, true);
            } else {
                if !game.allocate_reserved_native_mail(self.mon, &self.item, self.previous.clone())
                {
                    return Err("The MAIL can't be given.".into());
                }
                self.held_deferred = true;
                self.task = Task::WriteAfterText;
            }
        } else {
            game.party[self.mon].held_item = Some(self.item.clone());
            game.party[self.mon].bind_enigma_berry(game.enigma_berry.clone().map(std::sync::Arc::new));
            self.held_deferred = true;
            self.named_message(
                game,
                if self.previous.is_some() {
                    SWITCHED
                } else {
                    GIVEN
                },
                self.previous.is_some(),
            )?;
            self.task = Task::UpdateHeld;
        }
        Ok(())
    }
    fn start_close(&mut self, game: &mut FireRedGame, writer: bool) {
        self.close_to_writer = writer;
        if self.origin.is_some() {
            self.task = Task::ParentHandoff;
            self.parent_handoff = Some(Handoff::ParentClose { writer });
            return;
        }
        self.task = Task::Close;
        if let Some(menu) = &mut game.menu {
            menu.begin_exit_fade();
        }
    }
    fn yesno(&mut self) -> Result<(), String> {
        let mut w = TextWindow::new(48, 32, 1);
        crate::mailbox_render::paint(&mut w, YES_NO, 8, 2, 1, 0).map_err(|e| format!("{e:?}"))?;
        crate::mailbox_render::paint(&mut w, SELECTOR, 0, 2 + self.cursor * 14, 1, 0)
            .map_err(|e| format!("{e:?}"))?;
        self.yesno_queued = Some(Some(w));
        Ok(())
    }
    fn return_choose(&mut self, game: &mut FireRedGame) {
        self.task = Task::ChooseMon;
        self.clear_pending = true;
        if let Some(helper) = &mut self.helper {
            let _ = helper.printer.finish_party_helper(false);
        }
        if let Some(menu) = &mut game.menu {
            menu.message.clear();
            menu.state = crate::battle::MenuState::Party;
        }
    }
    fn run_helper(&mut self, game: &mut FireRedGame, input: &InputState) -> Result<(), String> {
        if let Some(h) = &mut self.helper {
            if h.printer.active() {
                let done = h
                    .printer
                    .run(input, game.sfx.se_playing_after(0))
                    .map_err(|e| format!("{e:?}"))?;
                for sound in h.printer.take_sounds() {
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
                if done {
                    h.printer
                        .finish_party_helper(h.keep_open)
                        .map_err(|e| format!("{e:?}"))?;
                }
            }
        }
        Ok(())
    }
    fn tick(
        &mut self,
        game: &mut FireRedGame,
        input: &InputState,
    ) -> Result<Option<Handoff>, String> {
        self.callbacks += 1;
        let new = input.pressed_mask();
        let mut handoff = None;
        match self.task {
            Task::WaitCancelEntry => {
                let loading = game.menu.as_mut().is_some_and(|m| m.advance_owned_entry());
                if !loading {
                    if let Some(menu) = &mut game.menu {
                        menu.state = crate::battle::MenuState::MonMenu;
                    }
                    self.task = Task::ChooseMon;
                }
            }
            Task::WaitEntry => {
                let loading = game.menu.as_mut().is_some_and(|m| m.advance_owned_entry());
                if !loading {
                    self.named_message(
                        game,
                        if self.previous.is_some() {
                            SWITCHED
                        } else {
                            GIVEN
                        },
                        false,
                    )?;
                    self.task = Task::UpdateHeld;
                }
            }
            Task::WaitQuestion if !self.active() => {
                self.cursor = 0;
                self.yesno()?;
                self.task = Task::SwitchInput;
            }
            Task::SwitchInput => {
                // Original Menu_ProcessInputNoWrapClearOnChoose: A, B, Up, Down.
                if new & GbButton::A.bit_mask() != 0 {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.yesno_queued = Some(None);
                    if self.cursor == 0 {
                        self.give(game)?;
                    } else {
                        self.task = if self.from_bag {
                            Task::UpdateHeld
                        } else {
                            Task::ReturnAfterText
                        };
                    }
                } else if new & GbButton::B.bit_mask() != 0 {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.yesno_queued = Some(None);
                    self.task = if self.from_bag {
                        Task::UpdateHeld
                    } else {
                        Task::ReturnAfterText
                    };
                } else if new & GbButton::Up.bit_mask() != 0 {
                    if self.cursor != 0 {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    self.cursor = 0;
                    self.yesno()?;
                } else if new & GbButton::Down.bit_mask() != 0 {
                    if self.cursor != 1 {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    self.cursor = 1;
                    self.yesno()?;
                }
            }
            Task::UpdateHeld if !self.active() => {
                self.held_pending = true;
                if self.from_bag {
                    self.start_close(game, false);
                } else {
                    self.return_choose(game);
                }
            }
            Task::ReturnAfterText if !self.active() => self.return_choose(game),
            Task::WriteAfterText if !self.active() => self.start_close(game, true),
            Task::Close => {
                if game
                    .menu
                    .as_mut()
                    .is_none_or(|m| m.owned_party_fade_ready())
                {
                    if self.close_to_writer {
                        if self.reserved_mail
                            && !game.allocate_reserved_native_mail(
                                self.mon,
                                &self.item,
                                self.previous.clone(),
                            )
                        {
                            return Err("The MAIL can't be given.".into());
                        }
                        handoff = Some(Handoff::Writer);
                    } else {
                        handoff = Some(Handoff::Bag);
                    }
                }
            }
            _ => {}
        }
        self.run_helper(game, input)?;
        if let Some(menu) = &mut game.menu {
            if self.origin.is_none() {
                menu.animate_mailbox_party();
                if self.task == Task::Close {
                    menu.advance_owned_party_fade();
                }
            }
        }
        Ok(self.parent_handoff.take().or(handoff))
    }
    fn written_return(
        game: &mut FireRedGame,
        mon: usize,
        item: String,
        previous: Option<String>,
        from_bag: bool,
    ) -> Box<Self> {
        let mut host = Box::new(Self::fresh(game, mon, item, from_bag));
        host.previous = previous;
        host.task = Task::WaitEntry;
        if let Some(menu) = &mut game.menu {
            menu.state = crate::battle::MenuState::Party;
            menu.party_pick = None;
            menu.message.clear();
            menu.begin_owned_return(crate::battle::EntryPage::Party);
        }
        host
    }
    fn vblank(&mut self) -> bool {
        if self.held_pending {
            self.held_pending = false;
            self.held_deferred = false;
        }
        if let Some(w) = self.yesno_queued.take() {
            self.yesno_visible = w;
        }
        if let Some(h) = &mut self.helper {
            h.printer.vblank();
        }
        if std::mem::take(&mut self.clear_pending) {
            self.helper = None;
        }
        self.task == Task::ChooseMon
            && self.helper.is_none()
            && self.yesno_visible.is_none()
            && self.yesno_queued.is_none()
    }
    pub(super) fn displayed_party<'a>(
        &self,
        party: &'a [firered_data::Mon],
    ) -> Cow<'a, [firered_data::Mon]> {
        if !self.held_deferred {
            return Cow::Borrowed(party);
        }
        let mut shown = party.to_vec();
        if let Some(m) = shown.get_mut(self.mon) {
            m.held_item = self.previous.clone();
        }
        Cow::Owned(shown)
    }
    pub(super) fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer) {
        let fade = game
            .menu
            .as_ref()
            .map_or(0, |m| m.fade_y().clamp(0, 16) as u8);
        self.draw_with_fade(game, fb, fade);
    }

    pub(super) fn draw_with_fade(&self, game: &FireRedGame, fb: &mut FrameBuffer, fade: u8) {
        let mut layer = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 0),
        );
        crate::battle::set_user_frame_type(game.frame_type);
        if let Some(w) = self.helper.as_ref().and_then(|h| h.printer.visible()) {
            super::party_mail_game::draw_window(&mut layer, w, 8, 120);
        }
        if let Some(w) = &self.yesno_visible {
            super::party_mail_game::draw_window(&mut layer, w, 168, 72);
        }
        for y in 0..160 {
            for x in 0..240 {
                let p = layer.get_pixel(x, y).unwrap();
                if p.a != 0 {
                    fb.set_pixel(
                        x,
                        y,
                        crate::fade::blend_rgb(p, crate::fade::FadeColor::Black, fade),
                    );
                }
            }
        }
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"task":format!("{:?}",self.task),"mon":self.mon,"item":self.item,"previous_item":self.previous,
            "from_bag":self.from_bag,"cursor":self.cursor,"helper_live":self.active(),"message":self.helper.as_ref().map(|h|h.printer.debug_snapshot()),
            "yesno_visible":self.yesno_visible.is_some(),"yesno_pending":self.yesno_queued.is_some(),"held_sprite_deferred":self.held_deferred,
            "held_sprite_pending":self.held_pending,"clear_pending":self.clear_pending,"reserved_mail":self.reserved_mail,"callbacks":self.callbacks,
            "taking":self.taking,"menu_removal_pending":self.remove_menu_pending})
    }
}

impl FireRedGame {
    pub(super) fn begin_native_party_item_take(&mut self, mon: usize, input: &InputState) {
        let Some(member) = self.party.get(mon) else {
            return;
        };
        let item = member.held_item.clone().unwrap_or_else(|| "NONE".into());
        let mut host = Box::new(PartyItemGive::fresh(self, mon, item, false));
        host.taking = true;
        host.remove_menu_pending = true;
        host.task = Task::UpdateHeld;
        self.sfx.play(firered_data::sfx::SE_SELECT);
        let result = if host.previous.is_none() {
            host.named_message(self, NOT_HOLDING, true)
        } else if !self.bag.add(&host.item, 1) {
            let pocket = self.items.get(&host.item).and_then(|d| d.pocket.as_deref());
            let container = match pocket {
                Some("TM_CASE") => "TM CASE",
                Some("BERRY_POUCH") => "BERRY POUCH",
                _ => "BAG",
            };
            host.message(self, expand(BAG_FULL, &encoded(container), &[0xff]), true)
        } else {
            self.party[mon].held_item = None;
            host.held_deferred = true;
            host.named_message(self, TAKEN, true)
        };
        if result.and_then(|_| host.run_helper(self, input)).is_ok() {
            self.native_party_item_give = Some(host);
        }
    }
    pub(super) fn begin_native_party_item_give(
        &mut self,
        mon: usize,
        slot: usize,
        from_bag: bool,
        input: &InputState,
    ) {
        let Some((item, count)) = self.bag.slots.get(slot) else {
            return;
        };
        if *count == 0 || self.party.get(mon).is_none_or(|m| m.is_egg) {
            return;
        }
        let item = item.clone();
        self.pending_mail_give = None;
        match PartyItemGive::begin(self, mon, item, from_bag, input) {
            Ok(host) => self.native_party_item_give = Some(host),
            Err(_) => {
                if let Some(menu) = &mut self.menu {
                    menu.show_party_refusal("The item can't be given.".into());
                }
            }
        }
    }
    pub(super) fn tick_native_party_item_give(&mut self, input: &InputState) {
        let Some(mut host) = self.native_party_item_give.take() else {
            return;
        };
        match host.tick(self, input) {
            Ok(Some(Handoff::Writer)) => {
                self.open_mail_write(host.mon, &host.item, host.from_bag);
            }
            Ok(Some(Handoff::Bag)) => {
                if let Some(menu) = &mut self.menu {
                    menu.state = crate::battle::MenuState::Bag;
                    menu.party_pick = None;
                    menu.message.clear();
                    menu.begin_owned_return(crate::battle::EntryPage::Bag);
                }
            }
            Ok(Some(Handoff::ParentClose { writer })) => {
                self.native_party_item_give = Some(host);
                self.native_party_bag_child_close(writer);
            }
            Ok(None) => self.native_party_item_give = Some(host),
            Err(_) => {
                if let Some(menu) = &mut self.menu {
                    menu.show_party_refusal("The item can't be given.".into());
                }
            }
        }
    }
    pub(super) fn native_party_item_give_vblank(&mut self) {
        if self
            .native_party_item_give
            .as_mut()
            .is_some_and(|h| std::mem::take(&mut h.remove_menu_pending))
        {
            if let Some(menu) = &mut self.menu {
                menu.state = crate::battle::MenuState::Party;
                menu.message.clear();
            }
        }
        if self
            .native_party_item_give
            .as_mut()
            .is_some_and(|h| h.vblank())
        {
            self.native_party_item_give = None;
        }
    }
    pub(super) fn native_written_mail_return(
        &mut self,
        mon: usize,
        item: String,
        previous: Option<String>,
        from_bag: bool,
    ) {
        self.native_party_item_give = Some(PartyItemGive::written_return(
            self, mon, item, previous, from_bag,
        ));
    }
    pub(super) fn native_written_mail_cancel(&mut self, mon: usize, item: String, from_bag: bool) {
        if from_bag {
            if let Some(menu) = &mut self.menu {
                menu.state = crate::battle::MenuState::Bag;
                menu.party_pick = None;
                menu.message.clear();
                menu.begin_owned_return(crate::battle::EntryPage::Bag);
            }
        } else {
            let mut host = PartyItemGive::written_return(self, mon, item, None, false);
            host.task = Task::WaitCancelEntry;
            self.native_party_item_give = Some(host);
        }
    }

    /// A ready native parent runs this priority-zero child once. Its helper
    /// still runs at priority one in the same callback; parent owns the tail.
    pub(super) fn run_native_parent_item_child(
        &mut self,
        input: &InputState,
        just_created: bool,
    ) -> crate::party_bag_parent::Action {
        use crate::party_bag_parent::Action;
        let Some(mut host) = self.native_party_item_give.take() else {
            return Action::ChildReturnChoose;
        };
        let result = if just_created {
            Ok(host.parent_handoff.take())
        } else {
            host.tick(self, input)
        };
        let action = match result {
            Ok(Some(Handoff::ParentClose { writer })) => Action::ChildClose { writer },
            Ok(Some(Handoff::Writer)) => Action::ChildClose { writer: true },
            Ok(Some(Handoff::Bag)) => Action::ChildClose { writer: false },
            Ok(None) if host.task == Task::ChooseMon => Action::ChildReturnChoose,
            Ok(None) => Action::ChildContinue,
            Err(_) => {
                if let Some(menu) = &mut self.menu {
                    menu.show_party_refusal("The item can't be given.".into());
                }
                Action::ChildReturnChoose
            }
        };
        self.native_party_item_give = Some(host);
        action
    }

    pub(super) fn begin_native_parent_mail_receipt(
        &mut self,
        mon: usize,
        item: String,
        previous: Option<String>,
        origin: crate::party_bag_parent::GiveOrigin,
        input: &InputState,
    ) {
        let mut host = Box::new(PartyItemGive::fresh(
            self,
            mon,
            item,
            origin.uses_new_party_picker(),
        ));
        host.origin = Some(origin);
        host.previous = previous;
        host.task = Task::UpdateHeld;
        let template = if host.previous.is_some() {
            SWITCHED
        } else {
            GIVEN
        };
        if host
            .named_message(self, template, false)
            .and_then(|_| host.run_helper(self, input))
            .is_ok()
        {
            self.native_party_item_give = Some(host);
        }
    }
}
