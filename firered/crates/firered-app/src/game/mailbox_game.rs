//! Player PC tasks on the real field, with native Mail/Party callback returns.
use super::*;
use crate::fade::{FadeColor, PaletteFade as NativeFade, WeatherFadeIn};
use crate::mail_message::{MailMessage, Sound};
use crate::mailbox::{Effect, Facts, Mailbox};
use firered_data::native_mail::{NativeMailBank, NO_MAIL};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Field,
    Items,
    Read,
    Party,
    PartyMessage,
    PartyOut,
    Reload(i8),
}

pub(super) struct MailboxHost {
    owner: Mailbox,
    pub(super) phase: Phase,
    message: Option<MailMessage>,
    fade: Option<NativeFade>,
    weather: Option<WeatherFadeIn>,
    visible: (u8, u8),
    give_slot: Option<u8>,
    give_display: Option<(usize, Option<String>)>,
    give_display_pending: bool,
}

impl FireRedGame {
    pub(super) fn begin_native_player_pc(&mut self, not_in_room: bool) {
        if self.native_mailbox.is_some() {
            return;
        }
        self.native_mail_manager.0[9] = u8::from(not_in_room);
        let mut host = Box::new(MailboxHost {
            owner: Mailbox::new_pc_with_manager(
                self.native_mail
                    .clone()
                    .unwrap_or_else(NativeMailBank::cleared),
                self.native_mail_manager,
                self.frame_type,
            ),
            phase: Phase::Field,
            message: None,
            fade: None,
            weather: None,
            visible: (0, 0),
            give_slot: None,
            give_display: None,
            give_display_pending: false,
        });
        self.native_mailbox_effects(&mut host);
        self.native_mailbox = Some(host);
    }

    pub(super) fn native_mailbox_field_owned(&self) -> bool {
        self.native_mailbox
            .as_ref()
            .is_some_and(|host| matches!(host.phase, Phase::Field | Phase::Reload(_)))
    }
    pub(super) fn native_mailbox_loading(&self) -> bool {
        self.native_mailbox
            .as_ref()
            .is_some_and(|host| matches!(host.phase, Phase::Reload(_)))
    }
    pub(super) fn native_mailbox_intercepts(&self) -> bool {
        self.native_mailbox.as_ref().is_some_and(|host| {
            matches!(
                host.phase,
                Phase::Field | Phase::PartyMessage | Phase::Reload(_)
            )
        })
    }
    pub(super) fn native_mailbox_items_active(&self) -> bool {
        self.native_mailbox
            .as_ref()
            .is_some_and(|host| host.phase == Phase::Items)
    }

    fn mail_message_sounds(&mut self, message: &mut MailMessage) {
        for sound in message.take_sounds() {
            match sound {
                Sound::Se(id) => {
                    self.sfx.play(id);
                }
                Sound::Bgm(id) => {
                    self.sfx.bgm(id);
                }
                Sound::PauseMusic => {
                    self.sfx.pause_bgm();
                }
                Sound::ResumeMusic => {
                    self.sfx.resume_bgm();
                }
            }
        }
    }

    pub(super) fn tick_native_mailbox(&mut self, input: &InputState) {
        let Some(mut host) = self.native_mailbox.take() else {
            return;
        };
        let mut text_failed = false;
        let result = match host.phase {
            Phase::Field => {
                if let Some(message) = host.message.as_mut().filter(|m| m.active()) {
                    let completed = message.run(input, self.sfx.se_playing_after(0));
                    self.mail_message_sounds(message);
                    match completed {
                        Ok(true) => host.owner.acknowledge_message(),
                        Ok(false) => Ok(()),
                        Err(_) => {
                            self.notice = Some("The MAIL text can't be displayed.".into());
                            text_failed = true;
                            Ok(())
                        }
                    }
                } else {
                    let facts = Facts {
                        party_count: self.party.len() as u8,
                        fade_active: host.fade.as_ref().is_some_and(|fade| fade.active()),
                        weather_ready: host
                            .weather
                            .as_ref()
                            .is_none_or(|weather| !weather.active()),
                    };
                    host.owner.callback(input, repeated_keys(), facts, |item| {
                        item.checked_sub(121)
                            .and_then(|index| firered_data::mail::MAIL_ITEMS.get(index as usize))
                            .is_some_and(|name| self.bag.add(name, 1))
                    })
                }
            }
            Phase::PartyMessage => {
                if let Some(menu) = &mut self.menu {
                    menu.animate_mailbox_party();
                }
                // The priority0 party task observes the helper before priority1
                // runs it. EOS therefore releases this owner next callback.
                if host
                    .message
                    .as_ref()
                    .is_some_and(|message| !message.active())
                {
                    host.give_display_pending = true;
                    if let Some(menu) = &mut self.menu {
                        menu.begin_mailbox_exit();
                    }
                    host.phase = Phase::PartyOut;
                } else if let Some(message) = &mut host.message {
                    match message.run(input, self.sfx.se_playing_after(0)) {
                        Ok(true) => {
                            let _ = message.finish_party_helper(true);
                        }
                        Ok(false) => {}
                        Err(_) => {
                            self.notice = Some("The MAIL text can't be displayed.".into());
                        }
                    }
                    self.mail_message_sounds(message);
                }
                Ok(())
            }
            Phase::Reload(state) => {
                // Use the existing field-return operations: recreate actual
                // objects/scripts/camera before the saved field callback.
                match state {
                    0 => {
                        let map = self.map.name().to_string();
                        self.reset_field_sprites();
                        self.run_map_script_now(&map, "on_resume");
                        self.recreate_field_object_sprites();
                        self.run_map_script_now(&map, "on_return_to_field");
                        self.init_field_camera_helper();
                        self.seed_return_ground_effects();
                        self.camera_locked = false;
                        self.center_camera();
                        self.camera.update(0.0);
                    }
                    2 => {
                        self.tileset_anim_counters.clear();
                    }
                    _ => {}
                }
                if state == 3 {
                    host.phase = Phase::Field;
                    host.owner.field_loaded()
                } else {
                    host.phase = Phase::Reload(state + 1);
                    Ok(())
                }
            }
            _ => Ok(()),
        };
        if result.is_err() {
            self.notice = Some("The MAILBOX can't be opened.".into());
        }
        let mut keep = self.native_mailbox_effects(&mut host);
        if text_failed {
            // A malformed imported control stream is retained in the bank.
            // Abort this owner instead of acknowledging text that never ran.
            keep = false;
            if let Some(pc) = &mut self.pc_menu {
                pc.page = 0;
                pc.cursor = 0;
            }
        }
        if matches!(host.phase, Phase::Field) {
            host.owner.animate();
            if let Some(fade) = &mut host.fade {
                fade.tick();
            }
            if let Some(weather) = &mut host.weather {
                weather.tick();
            }
        }
        self.native_mail_manager = host.owner.manager();
        if keep {
            self.native_mailbox = Some(host);
        }
    }

    fn native_mailbox_effects(&mut self, host: &mut MailboxHost) -> bool {
        let mut keep = true;
        for effect in host.owner.take_effects() {
            match effect {
                Effect::Sound(song) => {
                    self.sfx.play(song);
                }
                Effect::HelpBackup => self.help.backup_context(),
                Effect::HelpRestore => self.help.restore_context(),
                Effect::HelpContext(context) => {
                    self.help.set_context(context);
                    self.help_owner_key = Some(format!("native_mailbox:{context}"));
                }
                Effect::Message { font, bytes } => {
                    if self.text_speed > 2 {
                        self.text_speed = 1;
                    }
                    self.native_enable_text_speedup(); // DisplayMessageAndContinueTask
                    match MailMessage::new(bytes, font, self.text_speed) {
                        Ok(mut message) => {
                            if let Some(previous) = &host.message {
                                if message.reuse_window(previous).is_err() {
                                    self.notice = Some("The MAIL text can't be displayed.".into());
                                    continue;
                                }
                            }
                            host.message = Some(message);
                        }
                        Err(_) => self.notice = Some("The MAIL text can't be displayed.".into()),
                    }
                }
                Effect::ClearDialog => host.message = None,
                Effect::FadeOut => {
                    host.fade = Some(NativeFade::begin(0, 0, 16, FadeColor::Black, false));
                    host.weather = None;
                }
                Effect::FadeIn => {
                    host.fade = Some(NativeFade::begin(0, 16, 0, FadeColor::Black, false));
                    host.visible = (16, 16);
                    host.weather = WeatherFadeIn::for_weather(crate::field_weather::weather_name(
                        self.field_weather,
                    ));
                }
                Effect::BankChanged => self.native_mail = Some(host.owner.bank().clone()),
                Effect::Read { slot } => {
                    let raw = host.owner.bank().0[slot as usize];
                    host.message = None;
                    host.phase = Phase::Read;
                    if !self.begin_native_mail_read(
                        raw,
                        MailBack::Mailbox,
                        host.owner.manager().not_in_room(),
                        true,
                    ) {
                        let _ = host.owner.complete_read();
                        host.phase = Phase::Reload(-1);
                        host.visible = (16, 16);
                    }
                }
                Effect::Give { slot } => {
                    host.phase = Phase::Party;
                    host.give_slot = Some(slot);
                    host.message = None;
                    self.open_party_pick(
                        crate::battle::PartyPick::MailboxGive(slot),
                        "Give to which POKéMON?",
                    );
                }
                Effect::ReturnToField => {
                    host.phase = Phase::Reload(-1);
                    host.message = None;
                    host.fade = None;
                    host.weather = None;
                    host.visible = (16, 16);
                    self.menu = None;
                }
                Effect::ItemStorage => {
                    host.phase = Phase::Items;
                    host.message = None;
                    if let Some(pc) = &mut self.pc_menu {
                        pc.page = 2;
                        pc.cursor = 0;
                    }
                }
                Effect::TurnOff { not_in_room } => {
                    host.message = None;
                    if self.field_pc.owns(super::pc_field::Service::Player) {
                        self.pc_menu = None;
                        self.finish_script_pc_service(super::pc_field::Service::Player);
                    } else if not_in_room {
                        if let Some(pc) = &mut self.pc_menu {
                            pc.back_to_selector();
                        }
                    } else {
                        self.pc_menu = None;
                    }
                    keep = false;
                }
            }
        }
        keep
    }

    pub(super) fn native_mailbox_read_finished(&mut self) {
        let Some(mut host) = self.native_mailbox.take() else {
            return;
        };
        if host.owner.complete_read().is_err() {
            self.notice = Some("The MAILBOX can't be reopened.".into());
        }
        self.native_mailbox_effects(&mut host);
        self.native_mailbox = Some(host);
    }
    pub(super) fn native_mailbox_items_finished(&mut self) {
        let Some(mut host) = self.native_mailbox.take() else {
            return;
        };
        if host.owner.return_from_item_storage().is_ok() {
            host.phase = Phase::Field;
        }
        self.native_mailbox = Some(host);
    }

    pub(super) fn native_mailbox_give_chosen(&mut self, slot: u8, mon: usize, input: &InputState) {
        if mon == usize::MAX {
            if let Some(menu) = &mut self.menu {
                menu.begin_mailbox_exit();
            }
            if let Some(host) = &mut self.native_mailbox {
                host.phase = Phase::PartyOut;
            }
            return;
        }
        let Some(member) = self.party.get(mon) else {
            return;
        };
        // A damaged imported bank must leave this chooser usable when native
        // allocation cannot proceed. Successful selection replaces this owner
        // with its message helper below.
        if let Some(menu) = &mut self.menu {
            menu.party_pick = Some(crate::battle::PartyPick::MailboxGive(slot));
        }
        let held = member.held_item.is_some();
        let previous_item = member.held_item.clone();
        if !held {
            let Some(mut snapshot) = self.mail_mon_snapshot(mon) else {
                return;
            };
            let owner = self.native_mail_owner();
            let Some(bank) = &mut self.native_mail else {
                return;
            };
            let Some(raw) = bank.0.get(slot as usize).copied() else {
                return;
            };
            if !(6..16).contains(&slot) || !(121..=132).contains(&raw.item()) {
                self.notice = Some("The MAIL can't be transferred.".into());
                return;
            }
            if bank.0[..6].iter().all(|record| record.item() != 0) {
                self.notice = Some("There is no space for more MAIL.".into());
                return;
            }
            let id = bank.give_foreign(&mut snapshot, &owner, raw, &mut Vec::new());
            if id == NO_MAIL {
                return;
            }
            bank.0[slot as usize].clear();
            let member = &mut self.party[mon];
            member.mail_id = Some(id);
            member.held_item = raw
                .item()
                .checked_sub(121)
                .and_then(|index| firered_data::mail::MAIL_ITEMS.get(index as usize))
                .map(|name| (*name).into());
            member.mail = None;
        }
        let bytes = if held {
            crate::party_mail_give_text::holding_item_message()
        } else {
            crate::party_mail_give_text::transferred_message()
        };
        self.native_enable_text_speedup(); // PartyMenuPrintText
        let mut message = match MailMessage::party(bytes.to_vec(), self.text_speed) {
            Ok(message) => message,
            Err(_) => return,
        };
        // Its newly inserted priority1 helper runs later in this RunTasks.
        let _ = message.run(input, self.sfx.se_playing_after(0));
        self.mail_message_sounds(&mut message);
        if let Some(menu) = &mut self.menu {
            menu.state = crate::battle::MenuState::Party;
            menu.party_pick = None;
            // The old Give prompt remains on screen until window 6's queued
            // message reaches VBlank. Its first printer callback only changes
            // CPU graphics; clearing here exposes the ordinary Choose prompt.
        }
        if let Some(host) = &mut self.native_mailbox {
            host.message = Some(message);
            host.phase = Phase::PartyMessage;
            host.give_display = Some((mon, previous_item));
            host.give_display_pending = false;
        }
    }

    pub(super) fn native_mailbox_party_return(&mut self) {
        let Some(mut host) = self.native_mailbox.take() else {
            return;
        };
        if let Some(bank) = &self.native_mail {
            if host.owner.return_from_party(bank.clone()).is_err() {
                self.notice = Some("The MAILBOX can't be reopened.".into());
            }
        }
        self.native_mailbox_effects(&mut host);
        self.native_mailbox = Some(host);
    }

    pub(super) fn native_mailbox_vblank(&mut self) {
        if let Some(host) = &mut self.native_mailbox {
            if host.give_display_pending {
                host.give_display = None;
                host.give_display_pending = false;
            }
            if matches!(host.phase, Phase::Field | Phase::Reload(_)) {
                host.owner.vblank();
            }
            if host.phase != Phase::Read {
                if let Some(message) = &mut host.message {
                    message.vblank();
                }
            }
            if let Some(fade) = &host.fade {
                host.visible = (fade.bg_coeff(), fade.obj_coeff());
            }
        }
    }
    pub(super) fn native_mailbox_field_coeffs(&self) -> Option<(u8, u8)> {
        self.native_mailbox
            .as_ref()
            .filter(|host| matches!(host.phase, Phase::Field | Phase::Reload(_)))
            .map(|host| host.visible)
    }

    pub(super) fn native_mailbox_party_for_drawing<'a>(
        &self,
        party: &'a [firered_data::Mon],
    ) -> std::borrow::Cow<'a, [firered_data::Mon]> {
        let Some((slot, item)) = self
            .native_mailbox
            .as_ref()
            .and_then(|host| host.give_display.as_ref())
        else {
            return std::borrow::Cow::Borrowed(party);
        };
        let mut displayed = party.to_vec();
        if let Some(mon) = displayed.get_mut(*slot) {
            mon.held_item = item.clone();
        }
        std::borrow::Cow::Owned(displayed)
    }

    fn draw_native_mail_message(&self, fb: &mut FrameBuffer, message: &MailMessage, party: bool) {
        let Some(pixels) = message.visible() else {
            return;
        };
        let left = if party { 8 } else { 16 };
        if party {
            crate::battle::set_user_frame_type(self.frame_type);
            crate::battle::draw_user_window(fb, left, 120, pixels.width() as i32, 32);
        } else {
            draw_field_message_frame(fb, false);
        }
        let palette = firered_data::text_codes::WINDOW_PALETTE;
        for y in 0..pixels.height() {
            for x in 0..pixels.width() {
                let color = palette[usize::from(pixels.at(x, y))];
                fb.set_pixel(
                    (left as usize + x) as u32,
                    (120 + y) as u32,
                    Rgba::rgb(color[0], color[1], color[2]),
                );
            }
        }
    }
    pub(super) fn draw_native_mailbox(&self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = &self.native_mailbox else {
            return false;
        };
        if !matches!(host.phase, Phase::Field | Phase::Reload(_)) {
            return false;
        }
        let mut overlay = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 0),
        );
        host.owner.draw(&mut overlay);
        if let Some(message) = &host.message {
            self.draw_native_mail_message(&mut overlay, message, false);
        }
        for y in 0..160 {
            for x in 0..240 {
                let color = overlay.get_pixel(x, y).unwrap();
                if color.a != 0 {
                    fb.set_pixel(
                        x,
                        y,
                        crate::fade::blend_rgb(color, FadeColor::Black, host.visible.0),
                    );
                }
            }
        }
        true
    }
    pub(super) fn draw_native_mailbox_party_message(&self, fb: &mut FrameBuffer) {
        let Some(host) = &self.native_mailbox else {
            return;
        };
        if !matches!(host.phase, Phase::PartyMessage | Phase::PartyOut) {
            return;
        }
        if let Some(message) = &host.message {
            let mut overlay = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::new(0, 0, 0, 0),
            );
            self.draw_native_mail_message(&mut overlay, message, true);
            let fade = self
                .menu
                .as_ref()
                .map_or(0, |menu| menu.fade_y().clamp(0, 16) as u8);
            for y in 0..160 {
                for x in 0..240 {
                    let color = overlay.get_pixel(x, y).unwrap();
                    if color.a != 0 {
                        fb.set_pixel(x, y, crate::fade::blend_rgb(color, FadeColor::Black, fade));
                    }
                }
            }
        }
    }
    pub(super) fn native_mailbox_debug(&self) -> serde_json::Value {
        self.native_mailbox.as_ref().map(|host| serde_json::json!({"phase":format!("{:?}",host.phase),
            "controller":host.owner.debug_snapshot(),"message":host.message.as_ref().map(|m| m.debug_snapshot()),
            "fade":host.fade.as_ref().map(|f| serde_json::json!({"active":f.active(),"bg":f.bg_coeff(),"obj":f.obj_coeff()})),
            "visible":[host.visible.0,host.visible.1],"give_slot":host.give_slot,"held_icon_deferred":host.give_display.is_some(),"held_icon_pending":host.give_display_pending})).unwrap_or(serde_json::Value::Null)
    }
}
