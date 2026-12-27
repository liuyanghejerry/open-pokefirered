//! Native party TAKE tasks on the actual Game bank, Bag and party screen.
//! The seven original TAKE callbacks have no BeginNormalPaletteFade; the
//! existing party owner retains its fade and this overlay uses its coefficient.
use super::*;
use crate::mail_message::MailMessage;
use crate::party_mail_take::{self as take, Effect, Event, PartyTake, Task};
use firered_data::native_mail::{NativeMailBank, NO_MAIL};
use firered_data::TextWindow;
use std::borrow::Cow;

const YES_NO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/mailbox_native/gText_YesNo.bin"
));
const SELECTOR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/mailbox_native/gText_SelectorArrow2.bin"
));

#[derive(Debug)]
pub(super) enum HostError {
    MissingNativeBank,
    InvalidParty,
    InvalidWindows,
    ExternalBankChanged,
    ExternalReferenceChanged,
    Core(take::Error),
    Text(crate::mail_message::Error),
    Font(crate::mailbox_render::FontError),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handoff {
    ChooseMon,
    /// Original network owner is deliberately not executed by this offline host.
    WaitForLink,
}
#[derive(Clone, Copy)]
pub(super) struct Facts {
    /// Caller-owned MenuHelpers_IsLinkActive result; not a native constant.
    pub link_active: bool,
}
/// Original DisplayPartyMenuStdMessage/ShouldUseChooseMonText leaves. The
/// caller counts the six native party slots whose species is not NONE and
/// whose HP is nonzero OR isEgg, rather than counting only able battlers.
#[derive(Clone, Copy)]
pub(super) struct PromptFacts {
    pub choose_multiple: bool,
    pub action_send_out: bool,
    pub alive_or_egg: u8,
}
struct MessageHelper {
    printer: MailMessage,
    keep_open: bool,
    /// Actual helper task existence; the parent queries this, not glyph count.
    live: bool,
}
pub(super) struct PartyMailHost {
    core: PartyTake,
    helper: Option<MessageHelper>,
    yesno_cpu: Option<TextWindow>,
    yesno_queued: Option<Option<TextWindow>>,
    yesno_visible: Option<TextWindow>,
    original_held: Option<String>,
    held_sprite_deferred: bool,
    held_sprite_pending: bool,
    menu_removal_pending: bool,
    clear_message_at_vblank: bool,
    handoff: Option<Handoff>,
    callbacks: u64,
    events: Vec<Event>,
}

struct NativeServices<'a> {
    helper_live: bool,
    link_active: bool,
    bag: &'a mut firered_data::Bag,
}
impl take::ServiceAdapter for NativeServices<'_> {
    fn printer_active(&mut self) -> bool {
        self.helper_live
    }
    fn link_active(&mut self) -> bool {
        self.link_active
    }
    fn add_bag(&mut self, item: u16, count: u16) -> bool {
        item.checked_sub(121)
            .and_then(|i| firered_data::mail::MAIL_ITEMS.get(i as usize))
            .is_some_and(|name| self.bag.add(name, count.into()))
    }
}

impl PartyMailHost {
    /// None is the legacy/non-native route. An explicit reference with a missing
    /// bank is an error, never an invitation to allocate or invent its sender.
    /// Window IDs are supplied by the future party window adapter, not 7/9 from
    /// the oracle. Both original RemoveWindow effects retain those exact IDs.
    pub(super) fn begin(
        game: &mut FireRedGame,
        slot: usize,
        windows: [u8; 2],
        input: &InputState,
        facts: Facts,
    ) -> Result<Option<Box<Self>>, HostError> {
        let member = game.party.get(slot).ok_or(HostError::InvalidParty)?;
        let Some(id) = member.mail_id.filter(|id| *id != NO_MAIL) else {
            return Ok(None);
        };
        if windows.iter().any(|id| *id >= 32) || windows[0] == windows[1] {
            return Err(HostError::InvalidWindows);
        }
        let bank = game
            .native_mail
            .as_ref()
            .ok_or(HostError::MissingNativeBank)?;
        let mon = game
            .mail_mon_snapshot(slot)
            .ok_or(HostError::InvalidParty)?;
        if id != mon.mail_id {
            return Err(HostError::ExternalReferenceChanged);
        }
        let core = PartyTake::new(
            bank.clone(),
            mon,
            slot.try_into().map_err(|_| HostError::InvalidParty)?,
            windows,
        )
        .map_err(HostError::Core)?;
        let mut host = Box::new(Self {
            core,
            helper: None,
            yesno_cpu: None,
            yesno_queued: None,
            yesno_visible: None,
            original_held: member.held_item.clone(),
            held_sprite_deferred: false,
            held_sprite_pending: false,
            menu_removal_pending: false,
            clear_message_at_vblank: false,
            handoff: None,
            callbacks: 0,
            events: Vec::new(),
        });
        // CursorCB_TakeMail is invoked by the selected action now; do not
        // insert a new-frame delay before its new priority-one helper.
        host.tick_inner(game, input, facts, false)?;
        Ok(Some(host))
    }

    /// Priority0 owner first; priority1 helper second. The caller must return
    /// from this Game callback even if this call chooses the parent handoff.
    pub(super) fn tick(
        &mut self,
        game: &mut FireRedGame,
        input: &InputState,
        facts: Facts,
    ) -> Result<Option<Handoff>, HostError> {
        self.tick_inner(game, input, facts, true)
    }

    fn tick_inner(
        &mut self,
        game: &mut FireRedGame,
        input: &InputState,
        facts: Facts,
        animate: bool,
    ) -> Result<Option<Handoff>, HostError> {
        if let Some(handoff) = self.handoff {
            return Ok(Some(handoff));
        }
        if game.native_mail.as_ref() != Some(&self.core.bank) {
            return Err(HostError::ExternalBankChanged);
        }
        let slot = usize::from(self.core.slot);
        let before = game
            .mail_mon_snapshot(slot)
            .ok_or(HostError::InvalidParty)?;
        if before.mail_id != self.core.mon.mail_id || before.held_item != self.core.mon.held_item {
            return Err(HostError::ExternalReferenceChanged);
        }
        self.events.clear();
        self.callbacks += 1;
        let helper_live = self.helper.as_ref().is_some_and(|helper| helper.live);
        {
            let mut services = NativeServices {
                helper_live,
                link_active: facts.link_active,
                bag: &mut game.bag,
            };
            self.core
                .tick(input.pressed_mask(), &mut services)
                .map_err(HostError::Core)?;
        }
        // Native Get/Set happen during this callback, before its new helper's
        // first glyph. HeldSprite is an independent later visual effect.
        if game.native_mail.as_ref() != Some(&self.core.bank) {
            game.native_mail = Some(self.core.bank.clone());
        }
        if before.mail_id != self.core.mon.mail_id || before.held_item != self.core.mon.held_item {
            let member = game.party.get_mut(slot).ok_or(HostError::InvalidParty)?;
            member.mail_id = Some(self.core.mon.mail_id);
            member.held_item = self
                .core
                .mon
                .held_item
                .checked_sub(121)
                .and_then(|i| firered_data::mail::MAIL_ITEMS.get(i as usize))
                .map(|s| (*s).into());
            member.mail = None;
            self.held_sprite_deferred = true;
        }
        for event in self.core.drain_events() {
            if let Event::Effect(effect) = &event {
                self.apply(game, effect)?;
            }
            self.events.push(event);
        }
        // A helper created by the current owner is appended at priority1 and
        // runs later in this SAME RunTasks callback. Existing helpers run once.
        if let Some(helper) = &mut self.helper {
            if helper.live {
                let finished = helper
                    .printer
                    .run(input, game.sfx.se_playing_after(0))
                    .map_err(HostError::Text)?;
                for sound in helper.printer.take_sounds() {
                    match sound {
                        crate::mail_message::Sound::Se(id) => {
                            game.sfx.play(id);
                        }
                        crate::mail_message::Sound::Bgm(id) => {
                            game.sfx.bgm(id);
                        }
                        crate::mail_message::Sound::PauseMusic => {
                            game.sfx.pause_bgm();
                        }
                        crate::mail_message::Sound::ResumeMusic => {
                            game.sfx.resume_bgm();
                        }
                    }
                }
                if finished {
                    helper
                        .printer
                        .finish_party_helper(helper.keep_open)
                        .map_err(HostError::Text)?;
                    helper.live = false;
                    // FALSE clears only CPU pixels/tilemap. No copy/schedule
                    // occurs here, so the old latched message remains visible.
                }
            }
        }
        if animate {
            if let Some(menu) = &mut game.menu {
                menu.animate_mailbox_party();
            }
        }
        self.handoff = match self.core.task {
            Task::ChooseMon => Some(Handoff::ChooseMon),
            Task::WaitForLink => Some(Handoff::WaitForLink),
            _ => None,
        };
        Ok(self.handoff)
    }

    fn apply(&mut self, game: &mut FireRedGame, effect: &Effect) -> Result<(), HostError> {
        match effect {
            Effect::Sound(id) => {
                game.sfx.play(*id);
            }
            Effect::RemoveWindow { .. } => {
                // Removing CPU windows schedules BG2. The previous popup and
                // prompt remain on screen until that transfer's VBlank.
                self.menu_removal_pending = true;
            }
            Effect::Message { text, keep_open } => {
                game.native_enable_text_speedup(); // PartyMenuPrintText
                if game.text_speed > 2 {
                    game.text_speed = 1;
                }
                let mut printer = MailMessage::party(text.native_bytes(), game.text_speed)
                    .map_err(HostError::Text)?;
                if let Some(previous) = &self.helper {
                    printer
                        .reuse_window(&previous.printer)
                        .map_err(HostError::Text)?;
                }
                self.helper = Some(MessageHelper {
                    printer,
                    keep_open: *keep_open,
                    live: true,
                });
                self.clear_message_at_vblank = false;
            }
            Effect::CreateYesNo => {
                self.make_yesno(0)?;
            }
            Effect::Cursor { new, .. } => {
                self.make_yesno(*new)?;
            }
            Effect::DestroyYesNo => {
                self.yesno_cpu = None;
                self.yesno_queued = Some(None);
            }
            Effect::HeldSprite { .. } => {
                self.held_sprite_pending = true;
            }
            Effect::ClearFrame {
                window: 6,
                copy_to_vram,
            } => {
                if let Some(helper) = &mut self.helper {
                    helper
                        .printer
                        .finish_party_helper(false)
                        .map_err(HostError::Text)?;
                }
                if *copy_to_vram {
                    self.clear_message_at_vblank = true;
                }
            }
            // add_bag already performed the inventory mutation. BufferBagFull
            // is resolved by the real native BAG template in native_bytes().
            Effect::BagAdd { .. }
            | Effect::BufferBagFull { .. }
            | Effect::PrinterActive(_)
            | Effect::LinkActive(_) => {}
            Effect::ChooseMonMessage => {
                // DisplayPartyMenuStdMessage ends with ScheduleBgCopy(2).
                // This later schedule publishes the preceding FALSE clear.
                self.clear_message_at_vblank = true;
                if let Some(menu) = &mut game.menu {
                    menu.state = crate::battle::MenuState::Party;
                    menu.message.clear();
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn make_yesno(&mut self, row: u8) -> Result<(), HostError> {
        let mut window = TextWindow::new(48, 32, 1);
        crate::mailbox_render::paint(&mut window, YES_NO, 8, 2, 1, 0).map_err(HostError::Font)?;
        crate::mailbox_render::paint(&mut window, SELECTOR, 0, 2 + row * 14, 1, 0)
            .map_err(HostError::Font)?;
        self.yesno_cpu = Some(window.clone());
        self.yesno_queued = Some(Some(window));
        Ok(())
    }
    pub(super) fn vblank(&mut self) -> bool {
        let removed_menu = std::mem::take(&mut self.menu_removal_pending);
        if self.held_sprite_pending {
            self.held_sprite_deferred = false;
            self.held_sprite_pending = false;
        }
        if let Some(pending) = self.yesno_queued.take() {
            self.yesno_visible = pending;
        }
        if let Some(helper) = &mut self.helper {
            helper.printer.vblank();
        }
        if self.clear_message_at_vblank {
            self.helper = None;
            self.clear_message_at_vblank = false;
        }
        removed_menu
    }
    pub(super) fn owns_input(&self) -> bool {
        self.handoff != Some(Handoff::ChooseMon)
    }
    pub(super) fn ready_to_release(&self) -> bool {
        self.handoff == Some(Handoff::ChooseMon)
            && self.helper.is_none()
            && self.yesno_visible.is_none()
            && self.yesno_queued.is_none()
            && !self.clear_message_at_vblank
    }
    /// Caller uses the original standard window's prompt on ChooseMon return.
    /// Its small-window rendering is a parent owner, not another slow helper.
    pub(super) fn choose_mon_prompt(&self, facts: PromptFacts) -> &'static [u8] {
        if facts.choose_multiple {
            include_bytes!(
                "../../../../assets/party_mail_choose_native/gText_ChoosePokemonConfirm.bin"
            )
        } else if facts.action_send_out || facts.alive_or_egg > 1 {
            include_bytes!("../../../../assets/party_mail_choose_native/gText_ChoosePokemon.bin")
        } else {
            include_bytes!("../../../../assets/party_mail_choose_native/gText_ChoosePokemonCancel.bin")
        }
    }
    pub(super) fn displayed_party<'a>(
        &self,
        party: &'a [firered_data::Mon],
    ) -> Cow<'a, [firered_data::Mon]> {
        if !self.held_sprite_deferred {
            return Cow::Borrowed(party);
        }
        let mut shown = party.to_vec();
        if let Some(member) = shown.get_mut(usize::from(self.core.slot)) {
            member.held_item = self.original_held.clone();
        }
        Cow::Owned(shown)
    }
    pub(super) fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer) {
        let coefficient = game
            .menu
            .as_ref()
            .map_or(0, |menu| menu.fade_y().clamp(0, 16) as u8);
        let mut overlay = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 0),
        );
        crate::battle::set_user_frame_type(game.frame_type);
        if let Some(window) = self.helper.as_ref().and_then(|h| h.printer.visible()) {
            draw_window(&mut overlay, window, 8, 120);
        }
        if let Some(window) = &self.yesno_visible {
            draw_window(&mut overlay, window, 168, 72);
        }
        for y in 0..160 {
            for x in 0..240 {
                let pixel = overlay.get_pixel(x, y).unwrap();
                if pixel.a != 0 {
                    fb.set_pixel(
                        x,
                        y,
                        crate::fade::blend_rgb(pixel, crate::fade::FadeColor::Black, coefficient),
                    );
                }
            }
        }
    }
    pub(super) fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"task":self.core.task.native_name(),"slot":self.core.slot,"cursor":self.core.cursor,
            "helper_live":self.helper.as_ref().is_some_and(|h|h.live),"message":self.helper.as_ref().map(|h|h.printer.debug_snapshot()),
            "yesno_cpu":self.yesno_cpu.is_some(),"yesno_visible":self.yesno_visible.is_some(),"held_sprite_deferred":self.held_sprite_deferred,"held_sprite_pending":self.held_sprite_pending,"menu_removal_pending":self.menu_removal_pending,
            "callbacks":self.callbacks,"handoff":format!("{:?}",self.handoff),"owns_input":self.owns_input(),"ready_to_release":self.ready_to_release()})
    }
}

pub(super) fn draw_window(fb: &mut FrameBuffer, window: &TextWindow, x: i32, y: i32) {
    crate::battle::draw_user_window(fb, x, y, window.width() as i32, window.height() as i32);
    let palette = firered_data::text_codes::WINDOW_PALETTE;
    for py in 0..window.height() {
        for px in 0..window.width() {
            let c = palette[usize::from(window.at(px, py))];
            fb.set_pixel(
                (x + px as i32) as u32,
                (y + py as i32) as u32,
                Rgba::rgb(c[0], c[1], c[2]),
            );
        }
    }
}

impl FireRedGame {
    pub(super) fn begin_native_party_mail_take(&mut self, slot: usize, input: &InputState) {
        if self.native_party_mail_take.is_some() {
            return;
        }
        let native_record = self.party.get(slot).and_then(|member| {
            let id = member.mail_id.filter(|id| *id < 6)?;
            let item = member
                .held_item
                .as_deref()
                .and_then(firered_data::mail::index_of)
                .map(|index| 121 + index as u16)?;
            self.native_mail
                .as_ref()?
                .slot(id)
                .ok()
                .filter(|record| record.item() == item)
        });
        let ordinary_mail_menu = self
            .menu
            .as_ref()
            .is_some_and(|menu| matches!(menu.state, crate::battle::MenuState::MailMenu { .. }));
        if native_record.is_none() || !ordinary_mail_menu {
            self.party_mail_take_refusal();
            return;
        }
        // Single field layout reserves windows0..6 and CANCEL7. Selecting MAIL
        // removes the two prior windows then allocates popup8 and std-message9
        // in this order (CreateCancelConfirmWindows/DisplaySelectionWindow/
        // DisplayPartyMenuStdMessage). Other layouts need their own allocator.
        match PartyMailHost::begin(self, slot, [8, 9], input, Facts { link_active: false }) {
            Ok(Some(host)) => self.native_party_mail_take = Some(host),
            Ok(None) | Err(_) => self.party_mail_take_refusal(),
        }
    }

    fn party_mail_take_refusal(&mut self) {
        // An old string-only letter has no sender/record to copy into native
        // storage. Keep its entire payload rather than taking it destructively.
        if let Some(menu) = &mut self.menu {
            menu.show_party_refusal("This MAIL can't be taken.".into());
        }
    }

    pub(super) fn tick_native_party_mail_take(&mut self, input: &InputState) {
        let Some(mut host) = self.native_party_mail_take.take() else {
            return;
        };
        match host.tick(self, input, Facts { link_active: false }) {
            Ok(_) => self.native_party_mail_take = Some(host),
            Err(_) => self.party_mail_take_refusal(),
        }
    }

    pub(super) fn native_party_mail_take_vblank(&mut self) {
        let retire = if let Some(host) = &mut self.native_party_mail_take {
            if host.vblank() {
                if let Some(menu) = &mut self.menu {
                    menu.state = crate::battle::MenuState::Party;
                    menu.message.clear();
                }
            }
            host.ready_to_release()
        } else {
            false
        };
        if retire {
            // The saved ChooseMon task now accepts this callback's input; the
            // owner that scheduled it did not consume that input inline.
            self.native_party_mail_take = None;
        }
    }
}
