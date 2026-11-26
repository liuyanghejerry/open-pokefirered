//! Real FireRedGame callbacks and keyboard channels. Register this as a child
//! module of game.rs; no oracle acknowledgements or manual bank commits occur.
use super::*;
use crate::mailbox::controller::{Task as MailTask, Text as MailText};
use firered_data::native_mail::{NativeMail, NativeMailBank};

fn mailbox_game() -> FireRedGame {
    init_keys();
    let mut g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.player_name = "RED".into();
    g.rival_name = "BLUE".into();
    g.set_flag("FLAG_SYS_POKEMON_GET");
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]);
    mon.hp = 1;
    mon.moves[0].1 = 0;
    g.party.push(mon);
    g.text_speed = 2;
    g.teleport(7, 5);
    g.native_mail = Some(NativeMailBank::cleared());
    g
}
fn frame(g: &mut FireRedGame) {
    g.update(&InputState::new());
}
fn tap(g: &mut FireRedGame, button: GbButton) {
    init_keys();
    let mut input = InputState::new();
    input.press(button);
    g.update(&input);
}
fn snapshot(g: &FireRedGame) -> serde_json::Value {
    g.native_mailbox_debug()
}
fn task(g: &FireRedGame, expected: MailTask) -> bool {
    snapshot(g)["controller"]["task"] == expected.name()
}
fn until(g: &mut FireRedGame, limit: usize, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..limit {
        if predicate(g) {
            return;
        }
        frame(g);
    }
    assert!(predicate(g), "Mailbox callback bound; host={}", snapshot(g));
}
fn top(g: &mut FireRedGame) {
    until(g, 512, |g| task(g, MailTask::TopInput));
}
fn enter_pc(g: &mut FireRedGame) {
    // Exercise the real legacy terminal → native top-owner transition.
    g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
    frame(g);
    assert!(g.native_mailbox.is_some());
    assert!(task(g, MailTask::MessagePending));
    assert_eq!(
        snapshot(g)["message"]["raw"],
        serde_json::json!(crate::mailbox_render::text_bytes(MailText::WhatToDo))
    );
    top(g);
}
fn mailbox(g: &mut FireRedGame) {
    top(g);
    tap(g, GbButton::Down);
    assert_eq!(snapshot(g)["controller"]["menu_cursor"], 1);
    tap(g, GbButton::A);
}
fn list(g: &mut FireRedGame) {
    until(g, 512, |g| {
        snapshot(g)["phase"] == "Field" && task(g, MailTask::ListInput)
    });
}
fn selected(g: &mut FireRedGame) {
    list(g);
    tap(g, GbButton::A);
    until(g, 512, |g| task(g, MailTask::SubmenuInput));
}
fn foreign() -> NativeMail {
    let mut mail = NativeMail([0xa5; 34]);
    mail.set_words([533, 0xffff, 0x142f, 533, 0xffff, 533, 0xffff, 0x142f, 533]);
    mail.0[18..26].copy_from_slice(&[0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xff, 0x07]);
    mail.0[26..30].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
    mail.set_species(25);
    mail.set_item(121);
    mail
}
fn prepare_letter(g: &mut FireRedGame) -> NativeMail {
    let mail = foreign();
    g.native_mail.as_mut().unwrap().0[6] = mail;
    mail
}
fn give_picker(g: &mut FireRedGame) {
    selected(g);
    tap(g, GbButton::Down);
    tap(g, GbButton::Down);
    assert_eq!(snapshot(g)["controller"]["menu_cursor"], 2);
    tap(g, GbButton::A);
    until(g, 512, |g| {
        snapshot(g)["phase"] == "Party"
            && g.menu
                .as_ref()
                .is_some_and(|m| m.menu_entry.is_none() && m.fade_y() == 0)
    });
    // The final visible fade pose may precede the owner's input-ready callback.
    frame(g);
    frame(g);
    assert!(matches!(
        g.menu.as_ref().and_then(|m| m.party_pick.as_ref()),
        Some(crate::battle::PartyPick::MailboxGive(6))
    ));
}

fn give_result_queued_but_not_visible(g: &FireRedGame) {
    assert_eq!(snapshot(g)["phase"], "PartyMessage");
    assert_eq!(
        g.menu.as_ref().unwrap().message,
        "Give to which POKéMON?",
        "the native chooser's old prompt remains while the new window is only queued"
    );
    let observed = snapshot(g);
    let message = &observed["message"];
    assert_eq!(message["active"], true);
    assert!(message["offset"].as_u64().unwrap() > 0);
    assert!(message["copies"].as_u64().unwrap() > 0);
    assert_eq!(
        message["visible"], false,
        "the new priority1 helper paints this callback, after its VBlank"
    );
    let mut overlay = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(13, 17, 23),
    );
    let before = overlay.data.clone();
    g.draw_native_mailbox_party_message(&mut overlay);
    assert_eq!(
        overlay.data, before,
        "queued text must not cover the old prompt before VBlank"
    );
}

#[test]
fn native_mailbox_game_startup_turnoff_keeps_hp_pp_and_native_bank() {
    let mut g = mailbox_game();
    let party = serde_json::to_value(&g.party).unwrap();
    let bank = g.native_mail.clone();
    enter_pc(&mut g);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    until(&mut g, 8, |g| g.native_mailbox.is_none());
    assert!(g.pc_menu.is_none());
    assert_eq!(
        serde_json::to_value(&g.party).unwrap(),
        party,
        "PC shutdown must not heal HP or PP"
    );
    assert_eq!(g.native_mail, bank);
}

#[test]
fn native_mailbox_game_empty_message_requires_fresh_press_then_eos_before_top() {
    let mut g = mailbox_game();
    enter_pc(&mut g);
    mailbox(&mut g);
    until(&mut g, 32, |g| {
        snapshot(g)["controller"]["message"] == MailText::NoMail.name()
    });
    let raw = crate::mailbox_render::text_bytes(MailText::NoMail);
    assert!(raw.windows(2).any(|b| b == [0xfc, 9]));
    assert_eq!(snapshot(&g)["message"]["raw"], serde_json::json!(raw));
    until(&mut g, 256, |g| snapshot(g)["message"]["state"] == "Wait");
    for _ in 0..16 {
        frame(&mut g);
    }
    assert!(task(&g, MailTask::MessagePending));
    assert_eq!(snapshot(&g)["message"]["active"], true);
    tap(&mut g, GbButton::A);
    assert!(
        task(&g, MailTask::MessagePending),
        "fresh A only releases original WAIT state"
    );
    frame(&mut g);
    assert_eq!(
        snapshot(&g)["controller"]["message"],
        MailText::WhatToDo.name()
    );
    assert!(task(&g, MailTask::MessagePending));
    top(&mut g);
    assert_eq!(g.native_mail.as_ref().unwrap().count_pc(), 0);
    assert_eq!(g.party[0].hp, 1);
    assert_eq!(g.party[0].moves[0].1, 0);
}

#[test]
fn native_mailbox_game_legacy_missing_bank_stays_unknown_through_empty_pc_and_exit() {
    let mut g = mailbox_game();
    g.native_mail = None;
    let party = serde_json::to_value(&g.party).unwrap();
    enter_pc(&mut g);
    assert!(
        g.native_mail.is_none(),
        "opening a legacy PC must not create native identity"
    );
    mailbox(&mut g);
    until(&mut g, 512, |g| snapshot(g)["message"]["state"] == "Wait");
    assert_eq!(
        snapshot(&g)["controller"]["message"],
        MailText::NoMail.name()
    );
    assert!(g.native_mail.is_none());
    tap(&mut g, GbButton::A);
    frame(&mut g);
    top(&mut g);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    until(&mut g, 8, |g| g.native_mailbox.is_none());
    assert!(g.pc_menu.is_none());
    assert!(
        g.native_mail.is_none(),
        "an empty adapter view is not a migration"
    );
    assert!(g.to_save().native_mail.is_none());
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
}

#[test]
fn native_mailbox_game_read_saved_return_preserves_full_foreign_record() {
    let mut g = mailbox_game();
    let mail = prepare_letter(&mut g);
    enter_pc(&mut g);
    mailbox(&mut g);
    selected(&mut g);
    let bank = g.native_mail.clone();
    tap(&mut g, GbButton::A);
    until(&mut g, 256, |g| g.native_mail_view.is_some());
    assert_eq!(snapshot(&g)["phase"], "Read");
    until(&mut g, 256, |g| {
        g.native_mail_view
            .as_ref()
            .is_some_and(|v| v.reader.debug_snapshot()["show_callback"] == "ShowMailCB_WaitButton")
    });
    let read = g.native_mail_view.as_ref().unwrap().reader.debug_snapshot();
    assert_eq!(read["init_steps"], 19);
    let author = read["author_bytes"].as_array().unwrap();
    assert_eq!(
        author
            .iter()
            .take(6)
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<_>>(),
        mail.sender()[..6]
    );
    assert_eq!(g.native_mail, bank);
    tap(&mut g, GbButton::B);
    until(&mut g, 512, |g| {
        g.native_mail_view.is_none()
            && snapshot(g)["phase"] == "Field"
            && task(g, MailTask::ListInput)
    });
    assert_eq!(
        g.native_mail, bank,
        "read/teardown/saved callback must preserve all16 raw records"
    );
    assert_eq!(snapshot(&g)["controller"]["count"], 1);
    assert_eq!(snapshot(&g)["controller"]["row"], 0);
    assert_eq!(snapshot(&g)["controller"]["scroll"], 0);
}

#[test]
fn native_mailbox_game_give_cancel_returns_via_party_fade_without_mutation() {
    let mut g = mailbox_game();
    prepare_letter(&mut g);
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    enter_pc(&mut g);
    mailbox(&mut g);
    give_picker(&mut g);
    tap(&mut g, GbButton::B);
    assert_eq!(snapshot(&g)["phase"], "PartyOut");
    list(&mut g);
    assert!(g.menu.is_none());
    assert_eq!(g.native_mail, bank);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    assert_eq!(snapshot(&g)["controller"]["count"], 1);
}

#[test]
fn native_mailbox_game_give_success_keeps_all34_foreign_bytes_and_native_identity() {
    let mut g = mailbox_game();
    let mail = prepare_letter(&mut g);
    enter_pc(&mut g);
    mailbox(&mut g);
    give_picker(&mut g);
    tap(&mut g, GbButton::A);
    give_result_queued_but_not_visible(&g);
    assert_eq!(snapshot(&g)["phase"], "PartyMessage");
    assert_eq!(g.party[0].mail_id, Some(0));
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert!(
        g.native_mailbox_party_for_drawing(&g.party)[0]
            .held_item
            .is_none(),
        "the original held OBJ remains visible until its owner update reaches VBlank"
    );
    assert_eq!(
        g.native_mail.as_ref().unwrap().0[0],
        mail,
        "full foreign sender/ID/words/padding must survive GiveMailToMon2"
    );
    assert_eq!(g.native_mail.as_ref().unwrap().0[6].item(), 0);
    assert_eq!(
        snapshot(&g)["message"]["raw"],
        serde_json::json!(crate::party_mail_give_text::transferred_message())
    );
    frame(&mut g); // First real VBlank publishes the new result window.
    assert_eq!(snapshot(&g)["message"]["visible"], true);
    assert_eq!(g.menu.as_ref().unwrap().message, "Give to which POKéMON?");
    // The real transfer text contains FC09. A fresh press releases WAIT,
    // subsequent EOS destroys its helper, then owner0 exits next callback.
    until(&mut g, 512, |g| snapshot(g)["message"]["state"] == "Wait");
    let age = g.menu.as_ref().unwrap().party_age;
    for _ in 0..16 {
        frame(&mut g);
    }
    assert_eq!(
        g.menu.as_ref().unwrap().party_age,
        age.wrapping_add(16),
        "AnimateSprites still runs once per callback while the message owns input"
    );
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert!(g.native_mailbox_party_for_drawing(&g.party)[0]
        .held_item
        .is_none());
    assert_eq!(snapshot(&g)["phase"], "PartyMessage");
    assert_eq!(snapshot(&g)["message"]["active"], true);
    assert!(g.native_mailbox_party_for_drawing(&g.party)[0]
        .held_item
        .is_none());
    tap(&mut g, GbButton::A);
    assert_eq!(snapshot(&g)["phase"], "PartyMessage");
    assert_eq!(snapshot(&g)["message"]["state"], "Glyph");
    assert_eq!(snapshot(&g)["message"]["active"], true);
    frame(&mut g);
    assert_eq!(snapshot(&g)["phase"], "PartyMessage");
    assert_eq!(snapshot(&g)["message"]["active"], false);
    assert!(
        g.native_mailbox_party_for_drawing(&g.party)[0]
            .held_item
            .is_none(),
        "EOS helper exit precedes priority-zero held sprite update"
    );
    frame(&mut g);
    assert_eq!(snapshot(&g)["phase"], "PartyOut");
    assert_eq!(snapshot(&g)["held_icon_pending"], true);
    assert!(
        g.native_mailbox_party_for_drawing(&g.party)[0]
            .held_item
            .is_none(),
        "owner CPU update has not reached the next VBlank LoadOam yet"
    );
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert_eq!(g.native_mail.as_ref().unwrap().0[0], mail);
    frame(&mut g);
    assert_eq!(snapshot(&g)["held_icon_pending"], false);
    assert_eq!(
        g.native_mailbox_party_for_drawing(&g.party)[0]
            .held_item
            .as_deref(),
        Some("ORANGE_MAIL")
    );
    until(&mut g, 1024, |g| snapshot(g)["phase"] == "Field");
    assert!(g.menu.is_none());
    assert_eq!(g.native_mail.as_ref().unwrap().0[0], mail);
    assert_eq!(g.native_mail.as_ref().unwrap().count_pc(), 0);
    assert_eq!(snapshot(&g)["controller"]["count"], 0);
    let saved = g.to_save();
    assert_eq!(saved.native_mail.as_ref().unwrap().0[0], mail);
    assert_eq!(saved.party[0].mail_id, Some(0));
}

#[test]
fn native_mailbox_game_give_message_uses_selected_user_frame_without_mutating_data() {
    let mut g = mailbox_game();
    prepare_letter(&mut g);
    g.frame_type = 9;
    enter_pc(&mut g);
    mailbox(&mut g);
    give_picker(&mut g);
    tap(&mut g, GbButton::A);
    give_result_queued_but_not_visible(&g);
    frame(&mut g); // VBlank publishes the new message's first glyph buffer.
    assert_eq!(snapshot(&g)["message"]["visible"], true);
    assert_eq!(snapshot(&g)["phase"], "PartyMessage");
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    let mut actual = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(13, 17, 23),
    );
    let mut selected = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(13, 17, 23),
    );
    let mut default = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(13, 17, 23),
    );
    crate::battle::set_user_frame_type(9);
    crate::battle::draw_user_window(&mut selected, 8, 120, 224, 32);
    crate::battle::set_user_frame_type(0);
    crate::battle::draw_user_window(&mut default, 8, 120, 224, 32);
    g.draw_native_mailbox_party_message(&mut actual);
    let mut different_from_default = 0;
    for y in 112..160 {
        for x in 0..240 {
            if x < 8 || x >= 232 || y < 120 || y >= 152 {
                assert_eq!(
                    actual.get_pixel(x, y),
                    selected.get_pixel(x, y),
                    "user frame border ({x},{y})"
                );
                different_from_default +=
                    usize::from(actual.get_pixel(x, y) != default.get_pixel(x, y));
            }
        }
    }
    assert!(
        different_from_default > 0,
        "non-default chosen frame must differ from default artwork"
    );
    assert_eq!(g.frame_type, 9);
    assert_eq!(g.native_mail, bank);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
}

#[test]
fn native_mailbox_game_give_egg_keyboard_refuses_and_keeps_chooser_and_raw_bank() {
    let mut g = mailbox_game();
    prepare_letter(&mut g);
    g.party[0].is_egg = true;
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    enter_pc(&mut g);
    mailbox(&mut g);
    give_picker(&mut g);
    tap(&mut g, GbButton::A);
    assert_eq!(snapshot(&g)["phase"], "Party");
    assert!(matches!(
        g.menu.as_ref().and_then(|m| m.party_pick.as_ref()),
        Some(crate::battle::PartyPick::MailboxGive(6))
    ));
    assert_eq!(g.native_mail, bank);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
}

#[test]
fn native_mailbox_game_item_storage_return_reopens_top_with_persistent_manager() {
    let mut g = mailbox_game();
    g.native_mail_manager.0[6] = 0x91;
    g.native_mail_manager.0[7] = 0xb2;
    enter_pc(&mut g);
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    tap(&mut g, GbButton::A);
    until(&mut g, 8, |g| snapshot(g)["phase"] == "Items");
    assert_eq!(g.pc_menu.as_ref().unwrap().page, 2);
    tap(&mut g, GbButton::B);
    assert_eq!(snapshot(&g)["phase"], "Field");
    assert!(
        task(&g, MailTask::ReturnTop),
        "storage return schedules, does not inline-run ReturnTop"
    );
    frame(&mut g);
    assert_eq!(
        snapshot(&g)["controller"]["message"],
        MailText::WhatToDo.name()
    );
    top(&mut g);
    assert_eq!(&g.native_mail_manager.0[6..8], &[0x91, 0xb2]);
    assert_eq!(g.native_mail, bank);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
}
