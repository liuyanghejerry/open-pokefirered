//! Pure seven-callback party TAKE MAIL controller.
//!
//! A callback is one `tick`. Printer completion, inventory acceptance and link
//! state are explicit host services. Messages never acknowledge themselves.
//! NativeMailBank/MailMon below are the actual firered-data types, not legacy
//! inline mail reconstructed from words, names or the current player.
use firered_data::native_mail::{item_is_mail, Access, MailError, MailMon, NativeMailBank};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Task {
    Take = 0,
    WaitSendQuestion = 1,
    SendQuestionInput = 2,
    WaitDiscardQuestion = 3,
    DiscardQuestionInput = 4,
    UpdateHeldSprite = 5,
    ReturnAfterText = 6,
    ChooseMon = 7,
    WaitForLink = 8,
}
impl Task {
    pub fn native_name(self) -> &'static str {
        match self {
            Self::Take => "CursorCB_TakeMail",
            Self::WaitSendQuestion => "Task_SendMailToPCYesNo",
            Self::SendQuestionInput => "Task_HandleSendMailToPCYesNoInput",
            Self::WaitDiscardQuestion => "Task_LoseMailMessageYesNo",
            Self::DiscardQuestionInput => "Task_HandleLoseMailMessageYesNoInput",
            Self::UpdateHeldSprite => "Task_UpdateHeldItemSprite",
            Self::ReturnAfterText => "Task_ReturnToChooseMonAfterText",
            Self::ChooseMon => "Task_HandleChooseMonInput",
            Self::WaitForLink => "Task_WaitForLinkAndReturnToChooseMon",
        }
    }
    pub fn from_native_index(index: u8) -> Option<Self> {
        Some(match index {
            0 => Self::Take,
            1 => Self::WaitSendQuestion,
            2 => Self::SendQuestionInput,
            3 => Self::WaitDiscardQuestion,
            4 => Self::DiscardQuestionInput,
            5 => Self::UpdateHeldSprite,
            6 => Self::ReturnAfterText,
            7 => Self::ChooseMon,
            8 => Self::WaitForLink,
            _ => return None,
        })
    }
    pub fn is_handoff(self) -> bool {
        matches!(self, Self::ChooseMon | Self::WaitForLink)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Message {
    SendToPc = 1,
    SentToPc = 2,
    PcFull = 3,
    DiscardWarning = 4,
    Taken = 5,
    ExpandedBagFull = 6,
}
impl Message {
    pub fn native_name(self) -> &'static str {
        match self {
            Self::SendToPc => "gText_SendMailToPC",
            Self::SentToPc => "gText_MailSentToPC",
            Self::PcFull => "gText_PCMailboxFull",
            Self::DiscardWarning => "gText_MailMessageWillBeLost",
            Self::Taken => "gText_MailTakenFromPkmn",
            Self::ExpandedBagFull => "gStringVar4",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Sound(u16),
    RemoveWindow {
        role: u8,
        id: u8,
    },
    Message {
        text: Message,
        keep_open: bool,
    },
    PrinterActive(bool),
    CreateYesNo,
    Cursor {
        old: u8,
        new: u8,
    },
    DestroyYesNo,
    BagAdd {
        item: u16,
        count: u16,
        accepted: bool,
    },
    BufferBagFull {
        item: u16,
    },
    HeldSprite {
        slot: u8,
        held_item: u16,
    },
    ClearFrame {
        window: u8,
        copy_to_vram: bool,
    },
    ClearTilemap(u8),
    LinkActive(bool),
    ChooseMonMessage,
}
impl Effect {
    /// Diagnostic serialization of the independent original-C service log.
    /// Native runtime code consumes the typed value instead of this string.
    pub fn original_trace(&self) -> String {
        let (name, a, b) = match *self {
            Self::Sound(id) => ("SE", u32::from(id), 0),
            Self::RemoveWindow { id, .. } => ("remove_window", u32::from(id), 0),
            Self::Message { text, keep_open } => ("message", text as u32, u32::from(keep_open)),
            Self::PrinterActive(active) => ("printer", u32::from(active), 0),
            Self::CreateYesNo => ("create_yesno", 0, 0),
            Self::Cursor { old, new } => ("cursor", u32::from(old), u32::from(new)),
            Self::DestroyYesNo => ("destroy_yesno", 0, 0),
            Self::BagAdd { item, accepted, .. } => {
                ("add_bag", u32::from(item), u32::from(accepted))
            }
            Self::BufferBagFull { item } => ("buffer_full", u32::from(item), 0),
            Self::HeldSprite { held_item, .. } => ("held_sprite", u32::from(held_item), 0),
            Self::ClearFrame {
                window,
                copy_to_vram,
            } => ("clear_frame", u32::from(window), u32::from(copy_to_vram)),
            Self::ClearTilemap(window) => ("clear_tilemap", u32::from(window), 0),
            Self::LinkActive(active) => ("link", u32::from(active), 0),
            Self::ChooseMonMessage => ("std_message", 0, 0),
        };
        format!("{name}:{a}:{b};")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Effect(Effect),
    Access(Access),
}

/// A service query may change its own state: notably the two original printer
/// queries in UpdateHeldSprite and its inline ReturnAfterText must stay two
/// separate calls. `add_bag` owns the inventory action; observe is notification
/// and must not perform that action again.
pub trait ServiceAdapter {
    fn observe(&mut self, _effect: &Effect) {}
    fn printer_active(&mut self) -> bool;
    fn add_bag(&mut self, item: u16, count: u16) -> bool;
    fn link_active(&mut self) -> bool;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    PartySlotOutOfRange(u8),
    SourceMailIdOutOfPartyRange(u8),
    NotHoldingMail(u16),
    InvalidCursor(u8),
    HandoffBoundary(Task),
    NativeMail(MailError),
}

pub struct PartyTake {
    pub task: Task,
    pub slot: u8,
    pub cursor: u8,
    pub windows: [u8; 2],
    pub bank: NativeMailBank,
    pub mon: MailMon,
    pub effects: Vec<Effect>,
    pub access: Vec<Access>,
    pub events: Vec<Event>,
}
impl PartyTake {
    /// `windows` are real host-owned PartyMenu window IDs, not oracle IDs 7/9.
    /// A valid native held-mail reference addresses one of six party records.
    pub fn new(
        bank: NativeMailBank,
        mon: MailMon,
        slot: u8,
        windows: [u8; 2],
    ) -> Result<Self, Error> {
        if slot >= 6 {
            return Err(Error::PartySlotOutOfRange(slot));
        }
        if mon.mail_id >= 6 {
            return Err(Error::SourceMailIdOutOfPartyRange(mon.mail_id));
        }
        if !item_is_mail(mon.held_item) {
            return Err(Error::NotHoldingMail(mon.held_item));
        }
        Ok(Self {
            task: Task::Take,
            slot,
            cursor: 0,
            windows,
            bank,
            mon,
            effects: Vec::new(),
            access: Vec::new(),
            events: Vec::new(),
        })
    }
    fn emit<S: ServiceAdapter>(&mut self, services: &mut S, effect: Effect) {
        services.observe(&effect);
        self.effects.push(effect.clone());
        self.events.push(Event::Effect(effect));
    }
    fn native_access(&mut self, values: Vec<Access>) {
        for value in values {
            self.access.push(value);
            self.events.push(Event::Access(value));
        }
    }
    fn sound<S: ServiceAdapter>(&mut self, services: &mut S) {
        self.emit(services, Effect::Sound(5));
    }
    fn printer<S: ServiceAdapter>(&mut self, services: &mut S) -> bool {
        let active = services.printer_active();
        self.emit(services, Effect::PrinterActive(active));
        active
    }
    fn message<S: ServiceAdapter>(&mut self, services: &mut S, text: Message, keep_open: bool) {
        self.emit(services, Effect::Message { text, keep_open });
    }
    fn create_yes_no<S: ServiceAdapter>(&mut self, services: &mut S) {
        self.cursor = 0;
        self.emit(services, Effect::CreateYesNo);
    }
    /// Actual Menu_ProcessInputNoWrapAround priority, followed by the original
    /// ClearOnChoose wrapper. A held key is not an input to this callback.
    fn yes_no_input<S: ServiceAdapter>(
        &mut self,
        services: &mut S,
        keys: u16,
    ) -> Result<i8, Error> {
        if self.cursor > 1 {
            return Err(Error::InvalidCursor(self.cursor));
        }
        let value = if keys & 1 != 0 {
            self.sound(services);
            self.cursor as i8
        } else if keys & 2 != 0 {
            -1
        } else if keys & 0x40 != 0 {
            let old = self.cursor;
            self.cursor = self.cursor.saturating_sub(1);
            self.emit(
                services,
                Effect::Cursor {
                    old,
                    new: self.cursor,
                },
            );
            if old != self.cursor {
                self.sound(services);
            }
            -2
        } else if keys & 0x80 != 0 {
            let old = self.cursor;
            self.cursor = (self.cursor + 1).min(1);
            self.emit(
                services,
                Effect::Cursor {
                    old,
                    new: self.cursor,
                },
            );
            if old != self.cursor {
                self.sound(services);
            }
            -2
        } else {
            -2
        };
        if value != -2 {
            self.emit(services, Effect::DestroyYesNo);
        }
        Ok(value)
    }
    fn return_after_text<S: ServiceAdapter>(&mut self, services: &mut S) {
        if !self.printer(services) {
            self.emit(
                services,
                Effect::ClearFrame {
                    window: 6,
                    copy_to_vram: false,
                },
            );
            self.emit(services, Effect::ClearTilemap(6));
            let active = services.link_active();
            self.emit(services, Effect::LinkActive(active));
            if active {
                self.task = Task::WaitForLink;
            } else {
                self.emit(services, Effect::ChooseMonMessage);
                self.task = Task::ChooseMon;
            }
        }
    }
    /// Invoke exactly one original task. UpdateHeldSprite deliberately calls
    /// ReturnAfterText inline, including its second printer query, in this tick.
    pub fn tick<S: ServiceAdapter>(
        &mut self,
        new_keys: u16,
        services: &mut S,
    ) -> Result<(), Error> {
        match self.task {
            Task::Take => {
                self.sound(services);
                for role in [1, 0] {
                    let id = self.windows[role];
                    self.emit(
                        services,
                        Effect::RemoveWindow {
                            role: role as u8,
                            id,
                        },
                    );
                    self.windows[role] = 255;
                }
                self.message(services, Message::SendToPc, true);
                self.task = Task::WaitSendQuestion;
            }
            Task::WaitSendQuestion => {
                if !self.printer(services) {
                    self.create_yes_no(services);
                    self.task = Task::SendQuestionInput;
                }
            }
            Task::SendQuestionInput => match self.yes_no_input(services, new_keys)? {
                0 => {
                    let mut access = Vec::new();
                    let destination = self
                        .bank
                        .take_to_pc(&mut self.mon, &mut access)
                        .map_err(Error::NativeMail)?;
                    self.native_access(access);
                    if destination != 255 {
                        self.message(services, Message::SentToPc, false);
                        self.task = Task::UpdateHeldSprite;
                    } else {
                        self.message(services, Message::PcFull, false);
                        self.task = Task::ReturnAfterText;
                    }
                }
                value @ (-1 | 1) => {
                    if value == -1 {
                        self.sound(services);
                    }
                    self.message(services, Message::DiscardWarning, true);
                    self.task = Task::WaitDiscardQuestion;
                }
                _ => {}
            },
            Task::WaitDiscardQuestion => {
                if !self.printer(services) {
                    self.create_yes_no(services);
                    self.task = Task::DiscardQuestionInput;
                }
            }
            Task::DiscardQuestionInput => match self.yes_no_input(services, new_keys)? {
                0 => {
                    let item = self.mon.held_item;
                    self.native_access(vec![Access::GetMon(12, u32::from(item))]);
                    let accepted = services.add_bag(item, 1);
                    self.emit(
                        services,
                        Effect::BagAdd {
                            item,
                            count: 1,
                            accepted,
                        },
                    );
                    if accepted {
                        let mut access = Vec::new();
                        self.bank
                            .take_erase(&mut self.mon, &mut access)
                            .map_err(Error::NativeMail)?;
                        self.native_access(access);
                        self.message(services, Message::Taken, false);
                        self.task = Task::UpdateHeldSprite;
                    } else {
                        self.emit(services, Effect::BufferBagFull { item });
                        self.message(services, Message::ExpandedBagFull, false);
                        self.task = Task::ReturnAfterText;
                    }
                }
                value @ (-1 | 1) => {
                    if value == -1 {
                        self.sound(services);
                    }
                    self.task = Task::ReturnAfterText;
                }
                _ => {}
            },
            Task::UpdateHeldSprite => {
                if !self.printer(services) {
                    self.emit(
                        services,
                        Effect::HeldSprite {
                            slot: self.slot,
                            held_item: self.mon.held_item,
                        },
                    );
                    self.return_after_text(services);
                }
            }
            Task::ReturnAfterText => self.return_after_text(services),
            boundary => return Err(Error::HandoffBoundary(boundary)),
        }
        Ok(())
    }
    pub fn drain_events(&mut self) -> Vec<Event> {
        self.effects.clear();
        self.access.clear();
        std::mem::take(&mut self.events)
    }
}

macro_rules! native_text {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/party_mail_native/", $name))
    };
}

/// Actual retail/source strings, including their terminal EOS and any printer
/// control (the result messages contain PAUSE_UNTIL_PRESS).
pub fn message_bytes(message: Message) -> Vec<u8> {
    match message {
        Message::SendToPc => native_text!("gText_SendMailToPC.bin").to_vec(),
        Message::SentToPc => native_text!("gText_MailSentToPC.bin").to_vec(),
        Message::PcFull => native_text!("gText_PCMailboxFull.bin").to_vec(),
        Message::DiscardWarning => native_text!("gText_MailMessageWillBeLost.bin").to_vec(),
        Message::Taken => native_text!("gText_MailTakenFromPkmn.bin").to_vec(),
        // Every valid stationery item is in POCKET_ITEMS. The original helper
        // expands its container name, gText_MenuBag, into STR_VAR_1.
        Message::ExpandedBagFull => mail_bag_full_message(),
    }
}
impl Message {
    pub fn native_bytes(self) -> Vec<u8> {
        message_bytes(self)
    }
}

pub fn bag_full_template() -> &'static [u8] {
    native_text!("gText_BagFullCouldNotRemoveItem.bin")
}
pub fn bag_name() -> &'static [u8] {
    native_text!("gText_MenuBag.bin")
}
pub fn choose_mon_message() -> &'static [u8] {
    native_text!("gText_ChoosePokemon.bin")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextError {
    UnterminatedPocketName,
    UnterminatedTemplate,
    TruncatedPlaceholder,
    UnsupportedPlaceholder(u8),
}

/// BufferBagFullCantTakeItemMessage's one variable is the bag/container name.
/// The host supplies native bytes if a different item pocket is ever reused;
/// no player name, sender, item name or nickname is invented here.
pub fn bag_full_message(pocket_name: &[u8]) -> Result<Vec<u8>, TextError> {
    let end = pocket_name
        .iter()
        .position(|byte| *byte == 255)
        .ok_or(TextError::UnterminatedPocketName)?;
    let template = bag_full_template();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&byte) = template.get(at) {
        at += 1;
        match byte {
            255 => {
                out.push(255);
                return Ok(out);
            }
            0xfd => {
                let variable = *template.get(at).ok_or(TextError::TruncatedPlaceholder)?;
                at += 1;
                if variable != 2 {
                    return Err(TextError::UnsupportedPlaceholder(variable));
                }
                out.extend_from_slice(&pocket_name[..end]);
            }
            _ => out.push(byte),
        }
    }
    Err(TextError::UnterminatedTemplate)
}

pub fn mail_bag_full_message() -> Vec<u8> {
    bag_full_message(bag_name()).expect("verified native BAG bytes and STR_VAR_1 template")
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/party_mail_take_original.rs"]
mod tests;
