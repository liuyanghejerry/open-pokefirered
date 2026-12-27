//! Native Mail read callback handoff. Legacy string-only records stay separate
//! until their missing sender and word identity can be represented honestly.
use super::*;
use crate::mail_read::{Effect as MailEffect, MailRead};
use firered_data::native_mail::{MailMon, MailOwner, NativeMail, NativeMailBank, NO_MAIL};

pub(super) struct MailGive {
    pub(super) mon: usize,
    pub(super) item: String,
    pub(super) previous_item: Option<String>,
}

pub(super) struct NativeMailView {
    pub(super) reader: MailRead,
    back: MailBack,
}

impl FireRedGame {
    pub(super) fn mail_mon_snapshot(&self, mon: usize) -> Option<MailMon> {
        let member = self.party.get(mon)?;
        self.mail_mon_snapshot_for(member)
    }

    pub(super) fn mail_mon_snapshot_for(&self, member: &firered_data::Mon) -> Option<MailMon> {
        Some(MailMon {
            species: self.pokedex.native_species_id(&member.species)?,
            personality: member.personality,
            held_item: member
                .held_item
                .as_deref()
                .and_then(|name| self.items.index_of(name))
                .unwrap_or(0) as u16,
            mail_id: member.mail_id.unwrap_or(NO_MAIL),
            guard: 0,
        })
    }

    pub(super) fn native_mail_owner(&self) -> MailOwner {
        let encoded = firered_data::quest_log::text::encode_name(&self.player_name);
        let mut name = [0xff; 8];
        for (target, value) in name[..7].iter_mut().zip(encoded) {
            *target = value;
        }
        MailOwner {
            name,
            trainer_id: self.trainer_id.to_le_bytes(),
        }
    }

    pub(super) fn native_mail_allocation_available(&self) -> bool {
        !(self
            .native_mail
            .as_ref()
            .is_some_and(|bank| bank.0[..6].iter().all(|mail| mail.item() != 0))
            || (self.native_mail.is_none()
                && self
                    .party
                    .iter()
                    .chain(self.pc_boxes.iter().flat_map(|stored| stored.mons.iter()))
                    .chain(self.daycare.iter().map(|slot| &slot.mon))
                    .chain(self.daycare_four_island.iter().map(|slot| &slot.mon))
                    .chain(self.daycare2.iter().map(|slot| &slot.mon))
                    .chain(self.daycare_egg.iter())
                    .any(|member| member.mail_id.is_some_and(|id| id != NO_MAIL))))
    }

    /// Bag GIVE reserves items before closing Party; the callback allocates the
    /// native record after that real fade, without consuming stationery twice.
    pub(super) fn allocate_reserved_native_mail(
        &mut self,
        mon: usize,
        item: &str,
        previous_item: Option<String>,
    ) -> bool {
        if !self.native_mail_allocation_available() {
            return false;
        }
        let Some(mut snapshot) = self.mail_mon_snapshot(mon) else {
            return false;
        };
        let Some(item_id) = self.items.index_of(item).map(|i| i as u16) else {
            return false;
        };
        if !firered_data::native_mail::item_is_mail(item_id) {
            return false;
        }
        let owner = self.native_mail_owner();
        let bank = self.native_mail.get_or_insert_with(NativeMailBank::cleared);
        let id = bank.give(&mut snapshot, &owner, item_id, &mut Vec::new());
        if id == NO_MAIL {
            return false;
        }
        let member = &mut self.party[mon];
        member.held_item = Some(item.into());
        member.mail_id = Some(id);
        member.mail = Some(firered_data::pokedex::MonMail::default());
        self.pending_mail_give = Some(MailGive {
            mon,
            item: item.into(),
            previous_item,
        });
        true
    }

    /// Allocate only for an explicit new give. Legacy inline letters are not
    /// scanned, assigned guessed slots, or given invented sender identities.
    pub(super) fn give_native_mail(&mut self, mon: usize, item: &str) -> String {
        let Some(mut snapshot) = self.mail_mon_snapshot(mon) else {
            return String::new();
        };
        let Some(item_id) = self.items.index_of(item).map(|id| id as u16) else {
            return String::new();
        };
        if !firered_data::native_mail::item_is_mail(item_id) {
            return String::new();
        }
        // Six party records suffice for every valid party. Imported impossible
        // full banks/missing referenced banks must not address mail[0xff] as C
        // callers would: retain that input and refuse this operation.
        let unavailable = !self.native_mail_allocation_available();
        if unavailable {
            return "There is no space for more MAIL.".into();
        }
        let previous_item = self.party[mon].held_item.clone();
        if !self.bag.take(item) {
            return String::new();
        }
        if let Some(previous) = &previous_item {
            if !self.bag.add(previous, 1) {
                self.bag.add(item, 1);
                return format!("The BAG is full.\nThe {previous} can't be taken.");
            }
        }
        let owner = self.native_mail_owner();
        let bank = self.native_mail.get_or_insert_with(NativeMailBank::cleared);
        let id = bank.give(&mut snapshot, &owner, item_id, &mut Vec::new());
        debug_assert_ne!(id, NO_MAIL, "availability checked before bag mutation");
        let member = &mut self.party[mon];
        member.held_item = Some(item.into());
        member.mail_id = Some(id);
        // Display compatibility only; the bank's nine IDs own new letters.
        member.mail = Some(firered_data::pokedex::MonMail::default());
        self.pending_mail_give = Some(MailGive {
            mon,
            item: item.into(),
            previous_item,
        });
        format!("The {} is now holding {item}!", member.species)
    }

    pub(super) fn write_native_mail_words(&mut self, mon: usize, id: u8, words: [u16; 9]) -> bool {
        if !self
            .party
            .get(mon)
            .is_some_and(|member| member.mail_id == Some(id))
        {
            return false;
        }
        let Some(bank) = &mut self.native_mail else {
            return false;
        };
        let Ok(raw) = bank.slot_mut(id) else {
            return false;
        };
        raw.set_words(words);
        true
    }

    /// Original TakeMailFromMon clears the item only, retaining stale words,
    /// sender and species in the freed raw record.
    pub(super) fn erase_native_held_mail(&mut self, mon: usize) -> Result<bool, ()> {
        let Some(mut snapshot) = self.mail_mon_snapshot(mon) else {
            return Ok(false);
        };
        if snapshot.mail_id == NO_MAIL
            || !firered_data::native_mail::item_is_mail(snapshot.held_item)
        {
            return Ok(false);
        }
        self.native_mail
            .as_mut()
            .ok_or(())?
            .take_erase(&mut snapshot, &mut Vec::new())
            .map_err(|_| ())?;
        let member = &mut self.party[mon];
        member.mail_id = Some(snapshot.mail_id);
        member.held_item = None;
        member.mail = None;
        Ok(true)
    }

    pub(super) fn begin_native_mail_read(
        &mut self,
        raw: NativeMail,
        back: MailBack,
        not_in_room: bool,
        message_exists: bool,
    ) -> bool {
        match MailRead::new(raw, self.player_female, not_in_room, message_exists) {
            Ok(reader) => {
                self.native_mail_view = Some(Box::new(NativeMailView { reader, back }));
                true
            }
            Err(_error) => {
                // The raw record remains intact, including unsupported native
                // undefined behaviour (unencoded Unown201). Do not forge a
                // different sender/species to make that record render.
                self.notice = Some("The MAIL can't be read.".into());
                false
            }
        }
    }

    /// Returns true whenever a native reference owns this request, including
    /// malformed references. Only genuinely legacy identities use old text.
    pub(super) fn read_native_held_mail(&mut self, mon: usize) -> bool {
        let Some(member) = self.party.get(mon) else {
            return false;
        };
        let Some(id) = member.mail_id.filter(|id| *id != NO_MAIL) else {
            return false;
        };
        let Some(item) = member.held_item.as_deref() else {
            return false;
        };
        if firered_data::mail::index_of(item).is_none() {
            return false;
        }
        let Some(bank) = &self.native_mail else {
            self.notice = Some("This MAIL has no readable record.".into());
            return true;
        };
        let raw = match bank.slot(id) {
            Ok(raw) => *raw,
            Err(_) => {
                self.notice = Some("The MAIL can't be read.".into());
                return true;
            }
        };
        self.begin_native_mail_read(
            raw,
            MailBack::Party,
            self.native_mail_manager.not_in_room(),
            true,
        );
        true
    }

    pub(super) fn native_mail_vblank(&mut self) {
        if let Some(view) = &mut self.native_mail_view {
            view.reader.vblank();
        }
    }

    pub(super) fn tick_native_mail_read(&mut self, input: &InputState) {
        let Some(mut view) = self.native_mail_view.take() else {
            return;
        };
        let returned = view.reader.callback(input);
        for effect in view.reader.take_effects() {
            match effect {
                MailEffect::HelpContext(context) => {
                    self.help.set_context(context);
                    self.help_owner_key = Some(format!("native_mail:{context}"));
                }
                MailEffect::Error(_error) => self.notice = Some("The MAIL can't be read.".into()),
                MailEffect::Returned => {}
            }
        }
        if !returned {
            self.native_mail_view = Some(view);
            return;
        }
        if view.back == MailBack::Mailbox {
            self.native_mailbox_read_finished();
            return;
        }
        // This is the saved-owner callback, after teardown and its final Mail
        // VBlank. Parent menu reload/fade fidelity is the next host boundary;
        // the native reader itself has not replaced VBlank during teardown.
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = &mut self.menu {
            menu.state = match view.back {
                MailBack::Bag => crate::battle::MenuState::Bag,
                MailBack::Party => crate::battle::MenuState::MonMenu,
                MailBack::Mailbox => unreachable!("handled by saved Mailbox callback"),
            };
            if view.back == MailBack::Party {
                // CB2_ReturnToPartyMenuFromReadingMail recreates the mon's
                // action window, whose new cursor starts at SUMMARY.
                menu.sub_cursor = 0;
            }
        }
    }

    pub(super) fn draw_native_mail_read(&self, fb: &mut FrameBuffer) -> bool {
        let Some(view) = &self.native_mail_view else {
            return false;
        };
        // ReadMail only schedules Init; the calling callback's framebuffer
        // remains visible until that next callback first resets the display.
        if !view.reader.owns_display() {
            return false;
        }
        view.reader.draw(fb);
        if let Some(icon) = view.reader.icon_view() {
            let pixels = match icon.native_species {
                201 => firered_data::IconDb::unown_icon(0),
                413..=439 => firered_data::IconDb::unown_icon((icon.native_species - 412) as u8),
                value => self
                    .pokedex
                    .native_species_name(value)
                    .and_then(|name| self.icons.icon(name)),
            };
            if let Some(pixels) = pixels {
                for (index, pixel) in pixels.chunks_exact(4).enumerate() {
                    if pixel[3] == 0 {
                        continue;
                    }
                    let (x, y) = (
                        i32::from(icon.x) - 16 + (index % 32) as i32,
                        i32::from(icon.y) - 16 + (index / 32) as i32,
                    );
                    if !(0..240).contains(&x) || !(0..160).contains(&y) {
                        continue;
                    }
                    let color = crate::fade::blend_rgb(
                        Rgba::rgb(pixel[0], pixel[1], pixel[2]),
                        crate::fade::FadeColor::Black,
                        icon.obj_coefficient,
                    );
                    fb.set_pixel(x as u32, y as u32, color);
                }
            }
        }
        true
    }
}
