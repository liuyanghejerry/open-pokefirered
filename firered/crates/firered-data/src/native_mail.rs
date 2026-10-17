//! Original FireRed Mail records and the six-party/ten-PC allocation bank.
//!
//! Raw bytes are authoritative. Clearing only an item ID intentionally retains
//! message/sender bytes, and native compaction may reorder empty records again.

pub const MAIL_BYTES: usize = 34;
pub const MAIL_WORDS: usize = 9;
pub const PC_SLOTS: usize = 10;
pub const PARTY_SLOTS: usize = 6;
pub const MAIL_SLOTS: usize = 16;
pub const NO_MAIL: u8 = 0xff;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct NativeMail(pub [u8; MAIL_BYTES]);

// Serde's fixed tuple visits every original byte, including empty-record stale
// payload, sender padding and unknown word/species values. No field-level
// decoding, omitted-record filtering or normalization is allowed here.
impl serde::Serialize for NativeMail {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeTuple;
        let mut tuple = serializer.serialize_tuple(MAIL_BYTES)?;
        for byte in self.0 {
            tuple.serialize_element(&byte)?;
        }
        tuple.end()
    }
}
impl<'de> serde::Deserialize<'de> for NativeMail {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RecordVisitor;
        impl<'de> serde::de::Visitor<'de> for RecordVisitor {
            type Value = NativeMail;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(formatter, "exactly {MAIL_BYTES} raw mail bytes")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let mut raw = [0; MAIL_BYTES];
                for (index, byte) in raw.iter_mut().enumerate() {
                    *byte = seq
                        .next_element()?
                        .ok_or_else(|| serde::de::Error::invalid_length(index, &self))?;
                }
                if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                    return Err(serde::de::Error::invalid_length(MAIL_BYTES + 1, &self));
                }
                Ok(NativeMail(raw))
            }
        }
        deserializer.deserialize_tuple(MAIL_BYTES, RecordVisitor)
    }
}

impl NativeMail {
    pub fn cleared() -> Self {
        let mut raw = [0; MAIL_BYTES];
        raw[..26].fill(0xff);
        raw[30] = 1;
        Self(raw)
    }
    pub fn clear(&mut self) {
        *self = Self::cleared();
    }
    /// One of the nine raw Easy Chat IDs; neither unknown IDs nor FFFF are
    /// resolved or changed here. Invalid indices must not address sender bytes.
    pub fn word(&self, i: usize) -> u16 {
        assert!(i < MAIL_WORDS, "mail word index {i} is outside nine slots");
        u16::from_le_bytes([self.0[i * 2], self.0[i * 2 + 1]])
    }
    pub fn set_word(&mut self, i: usize, value: u16) {
        assert!(i < MAIL_WORDS, "mail word index {i} is outside nine slots");
        self.0[i * 2..i * 2 + 2].copy_from_slice(&value.to_le_bytes());
    }
    pub fn words(&self) -> [u16; MAIL_WORDS] {
        std::array::from_fn(|i| self.word(i))
    }
    pub fn set_words(&mut self, words: [u16; MAIL_WORDS]) {
        for (i, word) in words.into_iter().enumerate() {
            self.set_word(i, word);
        }
    }
    pub fn species(&self) -> u16 {
        u16::from_le_bytes([self.0[30], self.0[31]])
    }
    pub fn set_species(&mut self, value: u16) {
        self.0[30..32].copy_from_slice(&value.to_le_bytes());
    }
    pub fn item(&self) -> u16 {
        u16::from_le_bytes([self.0[32], self.0[33]])
    }
    pub fn set_item(&mut self, value: u16) {
        self.0[32..34].copy_from_slice(&value.to_le_bytes());
    }
    pub fn sender(&self) -> &[u8] {
        &self.0[18..26]
    }
    pub fn trainer_id(&self) -> &[u8] {
        &self.0[26..30]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MailOwner {
    pub name: [u8; 8],
    pub trainer_id: [u8; 4],
}

/// Independent snapshot adapter, deliberately separate from the game's Mon.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MailMon {
    pub species: u16,
    pub personality: u32,
    pub held_item: u16,
    pub mail_id: u8,
    pub guard: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MailError {
    BankIndexOutOfRange(u8),
    OverlappingPcMove(u8),
    UnencodedUnownIcon,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    GetMon(u8, u32),
    GetBox(u8, u32),
    SetMon(u8, u32),
}

fn held(mon: &MailMon, trace: &mut Vec<Access>) -> u16 {
    trace.push(Access::GetMon(12, u32::from(mon.held_item)));
    mon.held_item
}
fn mail_id(mon: &MailMon, trace: &mut Vec<Access>) -> u8 {
    trace.push(Access::GetMon(64, u32::from(mon.mail_id)));
    mon.mail_id
}
fn set_held(mon: &mut MailMon, item: u16, trace: &mut Vec<Access>) {
    mon.held_item = item;
    trace.push(Access::SetMon(12, u32::from(item)));
}
fn set_mail_id(mon: &mut MailMon, id: u8, trace: &mut Vec<Access>) {
    mon.mail_id = id;
    trace.push(Access::SetMon(64, u32::from(id)));
}

pub fn item_is_mail(item: u16) -> bool {
    matches!(item, 121..=132)
}

pub fn mon_has_mail(mon: &MailMon, trace: &mut Vec<Access>) -> bool {
    // Predicate itself does not dereference the bank, as in original C.
    item_is_mail(held(mon, trace)) && mail_id(mon, trace) != NO_MAIL
}

/// All sixteen original records, including unoccupied records' stale bytes.
/// A missing legacy bank is represented by `SaveState::native_mail == None`,
/// never by a newly cleared bank guessed from inline legacy words.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct NativeMailBank(pub [NativeMail; MAIL_SLOTS]);

impl NativeMailBank {
    /// Native ClearMailData for a genuinely new game; not a legacy migration.
    pub fn cleared() -> Self {
        Self([NativeMail::cleared(); MAIL_SLOTS])
    }
    pub fn slot(&self, id: u8) -> Result<&NativeMail, MailError> {
        self.0
            .get(usize::from(id))
            .ok_or(MailError::BankIndexOutOfRange(id))
    }
    pub fn clear(&mut self) {
        for mail in &mut self.0 {
            mail.clear();
        }
    }
    pub fn clear_item(&mut self, id: u8) -> Result<(), MailError> {
        self.slot_mut(id)?.set_item(0);
        Ok(())
    }
    pub fn slot_mut(&mut self, id: u8) -> Result<&mut NativeMail, MailError> {
        self.0
            .get_mut(usize::from(id))
            .ok_or(MailError::BankIndexOutOfRange(id))
    }
    pub fn give(
        &mut self,
        mon: &mut MailMon,
        owner: &MailOwner,
        item: u16,
        trace: &mut Vec<Access>,
    ) -> u8 {
        let Some(id) = self.0[..PARTY_SLOTS]
            .iter()
            .position(|mail| mail.item() == 0)
        else {
            return NO_MAIL;
        };
        let mail = &mut self.0[id];
        for word in 0..9 {
            mail.set_word(word, 0xffff);
        }
        let mut i = 0;
        while i < 7 && owner.name[i] != 0xff {
            mail.0[18 + i] = owner.name[i];
            i += 1;
        }
        while i <= 5 {
            mail.0[18 + i] = 0;
            i += 1;
        }
        mail.0[18 + i] = 0xff;
        mail.0[26..30].copy_from_slice(&owner.trainer_id);
        trace.push(Access::GetBox(11, u32::from(mon.species)));
        trace.push(Access::GetBox(0, mon.personality));
        mail.set_species(species_to_mail_species(mon.species, mon.personality));
        mail.set_item(item);
        set_mail_id(mon, id as u8, trace);
        set_held(mon, item, trace);
        id as u8
    }
    pub fn give_foreign(
        &mut self,
        mon: &mut MailMon,
        owner: &MailOwner,
        foreign: NativeMail,
        trace: &mut Vec<Access>,
    ) -> u8 {
        let item = foreign.item();
        let id = self.give(mon, owner, item, trace);
        if id == NO_MAIL {
            return NO_MAIL;
        }
        self.0[usize::from(id)] = foreign;
        set_mail_id(mon, id, trace);
        set_held(mon, item, trace);
        id
    }
    pub fn take_erase(
        &mut self,
        mon: &mut MailMon,
        trace: &mut Vec<Access>,
    ) -> Result<(), MailError> {
        if mon_has_mail(mon, trace) {
            let id = mail_id(mon, trace);
            self.slot_mut(id)?.set_item(0);
            set_mail_id(mon, NO_MAIL, trace);
            set_held(mon, 0, trace);
        }
        Ok(())
    }
    pub fn take_to_pc(
        &mut self,
        mon: &mut MailMon,
        trace: &mut Vec<Access>,
    ) -> Result<u8, MailError> {
        let Some(destination) = (PARTY_SLOTS..MAIL_SLOTS).find(|&i| self.0[i].item() == 0) else {
            return Ok(NO_MAIL);
        };
        let source = mail_id(mon, trace);
        let Some(record) = self.0.get(usize::from(source)).copied() else {
            return Err(MailError::BankIndexOutOfRange(source));
        };
        if usize::from(source) == destination {
            return Err(MailError::OverlappingPcMove(source));
        }
        self.0[destination] = record;
        let source = mail_id(mon, trace);
        self.0[usize::from(source)].set_item(0);
        set_mail_id(mon, NO_MAIL, trace);
        set_held(mon, 0, trace);
        Ok(destination as u8)
    }
    pub fn count_pc(&self) -> u8 {
        self.0[PARTY_SLOTS..]
            .iter()
            .filter(|mail| mail.item() != 0)
            .count() as u8
    }
    pub fn compact_pc(&mut self) {
        for i in PARTY_SLOTS..MAIL_SLOTS - 1 {
            for j in i + 1..MAIL_SLOTS {
                if self.0[i].item() == 0 {
                    self.0.swap(i, j);
                }
            }
        }
    }
}

pub fn unown_letter(personality: u32) -> u16 {
    if personality == 0 {
        0
    } else {
        ((((personality & 0x0300_0000) >> 18)
            | ((personality & 0x0003_0000) >> 12)
            | ((personality & 0x0000_0300) >> 6)
            | (personality & 3))
            % 28) as u16
    }
}
pub fn species_to_mail_species(species: u16, personality: u32) -> u16 {
    if species == 201 {
        30000 + unown_letter(personality)
    } else {
        species
    }
}
pub fn mail_species_to_species(stored: u16, letter: &mut u16) -> u16 {
    if (30000..30028).contains(&stored) {
        *letter = stored - 30000;
        201
    } else {
        stored
    }
}
pub fn mail_species_to_icon_species(stored: u16) -> Result<u16, MailError> {
    if stored == 201 {
        return Err(MailError::UnencodedUnownIcon);
    }
    if (30000..30028).contains(&stored) {
        let letter = stored - 30000;
        Ok(if letter == 0 { 201 } else { 412 + letter })
    } else {
        Ok(if stored > 412 { 0 } else { stored })
    }
}

#[cfg(test)]
mod original_replay;
#[cfg(test)]
mod tests;
