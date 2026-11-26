//! Real Game callback/keyboard acceptance for original held-item GIVE/swap.
//! Native expanded messages are losslessly selected from two actual C runs.
//! The native C task oracle covers leaf-service combinations separately; these
//! tests supply printer/fade/queue/OAM completion through real Game updates.
use super::*;
use firered_data::native_mail::{NativeMail, NativeMailBank, NO_MAIL};

fn game(old: Option<&str>, new: &str, quantity: u16) -> FireRedGame {
    init_keys();
    let mut g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.player_name = "RED".into();
    g.rival_name = "BLUE".into();
    g.trainer_id = 0x1234_5678;
    g.text_speed = 2;
    g.teleport(7, 5);
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]);
    mon.nickname = "CHAR".into(); // Original C text fixture nickname leaf.
    mon.hp = 1;
    mon.moves[0].1 = 0;
    mon.mail_id = Some(NO_MAIL);
    mon.held_item = old.map(str::to_string);
    g.party.push(mon);
    g.bag = firered_data::Bag::default();
    assert!(g.bag.add(new, quantity));
    let mut bank = NativeMailBank::cleared();
    for (i, record) in bank.0.iter_mut().enumerate() {
        *record = NativeMail([0x80 + i as u8; 34]);
        record.set_item(0);
    }
    g.native_mail = Some(bank);
    g
}
fn keys(g: &mut FireRedGame, buttons: &[GbButton]) {
    let mut input = InputState::new();
    for &button in buttons {
        input.press(button);
    }
    g.update(&input);
}
fn frame(g: &mut FireRedGame) {
    keys(g, &[]);
}
fn tap(g: &mut FireRedGame, button: GbButton) {
    frame(g); // Physical release; never reset InitKeys to manufacture newKeys.
    keys(g, &[button]);
}
fn state(g: &FireRedGame) -> serde_json::Value {
    g.native_party_item_give
        .as_ref()
        .map_or(serde_json::Value::Null, |host| host.debug())
}
fn parent(g: &FireRedGame) -> serde_json::Value {
    g.debug_server_state()["native_party_bag_parent"].clone()
}
fn parent_ready(g: &FireRedGame) -> bool {
    let parent = parent(g);
    parent.is_null() || parent["ready"] == true
}
fn task(g: &FireRedGame, expected: &str) -> bool {
    state(g)["task"] == expected
}
fn until(g: &mut FireRedGame, limit: usize, condition: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..limit {
        if condition(g) {
            return;
        }
        frame(g);
    }
    assert!(
        condition(g),
        "native item callback bound; host={} parent={} menu={:?}",
        state(g),
        parent(g),
        g.menu.as_ref().map(|m| &m.state)
    );
}
fn original_message(name: &str) -> serde_json::Value {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../assets/recreation-mailbox/tests/party-item-give-original-001/selected-messages.json"))
    .unwrap();
    rows[name]["raw"].clone()
}
fn message(g: &FireRedGame, expected: &str) {
    assert_eq!(
        state(g)["message"]["raw"],
        original_message(expected),
        "actual expanded original-C message {expected}"
    );
}
fn shown_held(g: &FireRedGame) -> Option<String> {
    g.native_party_item_give.as_ref().map_or_else(
        || g.party[0].held_item.clone(),
        |host| host.displayed_party(&g.party)[0].held_item.clone(),
    )
}
fn root(g: &mut FireRedGame, label: &str) {
    tap(g, GbButton::Start);
    until(g, 128, |g| {
        g.menu.as_ref().is_some_and(|m| !m.root_locked())
    });
    let target = g
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|item| *item == label)
        .unwrap();
    for _ in 0..8 {
        if g.menu.as_ref().unwrap().cursor == target {
            break;
        }
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, target);
    tap(g, GbButton::A);
}
fn party_ready(g: &mut FireRedGame) {
    until(g, 512, |g| {
        parent_ready(g)
            && g.menu.as_ref().is_some_and(|m| {
                matches!(m.state, crate::battle::MenuState::Party)
                    && m.menu_entry.is_none()
                    && m.fade_y() == 0
            })
    });
    frame(g);
}
fn bag_ready(g: &mut FireRedGame) {
    until(g, 512, |g| {
        parent_ready(g)
            && g.menu.as_ref().is_some_and(|m| {
                matches!(m.state, crate::battle::MenuState::Bag)
                    && m.menu_entry.is_none()
                    && m.fade_y() == 0
            })
    });
}
fn party_item_menu(g: &mut FireRedGame) {
    root(g, "POKéMON");
    party_ready(g);
    tap(g, GbButton::A);
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MonMenu
    ));
    let refs = g.party.iter().collect::<Vec<_>>();
    let row = g
        .menu
        .as_ref()
        .unwrap()
        .field_party_actions(&refs)
        .iter()
        .position(|(label, _)| label == "ITEM")
        .unwrap();
    for _ in 0..row {
        tap(g, GbButton::Down);
    }
    tap(g, GbButton::A);
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::ItemMenu { row: 0 }
    ));
}
fn open_party_give(g: &mut FireRedGame) {
    party_item_menu(g);
    tap(g, GbButton::A); // ITEM -> GIVE, not immediate TAKE for a held item.
    bag_ready(g); // Actual Party close, selecting Bag loader and WIN0 task.
    assert_eq!(parent(g)["callback"], "RunBag");
    assert_eq!(g.menu.as_ref().unwrap().cursor, 0);
    assert!(g.menu.as_ref().unwrap().party_pick.is_none());
    tap(g, GbButton::A);
    // Bag close and CB2_GiveHoldItem reload this same Party slot. Observe the
    // first child callback without advancing its independent printer checks.
    until(g, 1024, |g| g.native_party_item_give.is_some());
    assert!(g.menu.as_ref().unwrap().party_pick.is_none());
    assert_eq!(state(g)["from_bag"], false);
}
fn open_bag_give(g: &mut FireRedGame) {
    root(g, "BAG");
    bag_ready(g);
    frame(g);
    frame(g);
    tap(g, GbButton::A); // USE/CHECK, GIVE, TOSS, CANCEL.
    tap(g, GbButton::Down);
    tap(g, GbButton::A);
    // MenuState::Party can precede allocation, fade and the first choose task;
    // the native ready task must have actually created this normal GIVE picker.
    until(g, 512, |g| {
        parent_ready(g)
            && g.menu.as_ref().is_some_and(|m| {
                matches!(m.state, crate::battle::MenuState::Party)
                    && m.menu_entry.is_none()
                    && m.fade_y() == 0
                    && matches!(
                        m.party_pick.as_ref(),
                        Some(crate::battle::PartyPick::BagGive(_, _))
                    )
            })
    });
    let age = g.menu.as_ref().unwrap().party_age;
    tap(g, GbButton::A);
    until(g, 512, |g| g.native_party_item_give.is_some());
    assert_eq!(
        g.menu.as_ref().unwrap().party_age,
        age.wrapping_add(2),
        "release and begin each animate once"
    );
    assert_eq!(state(g)["from_bag"], true);
}
fn fingerprint(g: &FireRedGame) -> (Option<NativeMailBank>, serde_json::Value, serde_json::Value) {
    (
        g.native_mail.clone(),
        serde_json::to_value(&g.party).unwrap(),
        serde_json::to_value(&g.bag).unwrap(),
    )
}
fn unchanged(
    g: &FireRedGame,
    before: &(Option<NativeMailBank>, serde_json::Value, serde_json::Value),
) {
    assert_eq!(
        fingerprint(g),
        *before,
        "all Mon payload, all 544 bank bytes and physical Bag slots"
    );
}
fn continue_matches(g: &FireRedGame) {
    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&saved);
    assert_eq!(fingerprint(&continued), fingerprint(g));
    assert_eq!(continued.trainer_id, g.trainer_id);
    assert_eq!(continued.player_name, g.player_name);
    assert!(continued.native_party_item_give.is_none());
}
fn question(g: &mut FireRedGame) {
    message(g, "question");
    until(g, 1024, |g| state(g)["message"]["state"] == "Clear");
    assert!(task(g, "WaitQuestion"));
    assert_eq!(state(g)["helper_live"], true);
    assert_eq!(state(g)["yesno_pending"], false);
    tap(g, GbButton::A); // FB clears CPU only; the same press cannot select YES.
    assert!(task(g, "WaitQuestion"));
    until(g, 1024, |g| state(g)["helper_live"] == false);
    assert!(
        task(g, "WaitQuestion"),
        "priority0 did not see this callback's helper EOS"
    );
    frame(g);
    assert!(task(g, "SwitchInput"));
    assert_eq!(state(g)["cursor"], 0);
    assert_eq!(state(g)["yesno_pending"], true);
    assert_eq!(state(g)["yesno_visible"], false);
    frame(g); // Actual VBlank publishes the YES/NO window.
    assert_eq!(state(g)["yesno_visible"], true);
}
fn result_wait(g: &mut FireRedGame, expected: &str) {
    message(g, expected);
    until(g, 1024, |g| state(g)["message"]["state"] == "Wait");
    assert_eq!(state(g)["helper_live"], true);
}
fn release_result(g: &mut FireRedGame, expected: &str) {
    result_wait(g, expected);
    tap(g, GbButton::A); // FC09 WAIT -> Glyph, not EOS or owner completion.
    assert_eq!(state(g)["message"]["state"], "Glyph");
    assert_eq!(state(g)["helper_live"], true);
    frame(g); // priority1 consumes EOS after priority0 saw helper active.
    assert_eq!(state(g)["helper_live"], false);
    assert_eq!(state(g)["held_sprite_pending"], false);
}
fn returned(g: &mut FireRedGame, from_bag: bool) {
    until(g, 512, |g| {
        g.native_party_item_give.is_none()
            && parent_ready(g)
            && g.menu.as_ref().is_some_and(|m| {
                (if from_bag {
                    matches!(m.state, crate::battle::MenuState::Bag)
                } else {
                    matches!(m.state, crate::battle::MenuState::Party)
                }) && m.menu_entry.is_none()
                    && m.fade_y() == 0
            })
    });
}

#[test]
fn native_party_item_game_switch_question_holds_at_fb_and_b_cannot_discard_old_item() {
    let mut g = game(Some("POTION"), "ANTIDOTE", 1);
    let before = fingerprint(&g);
    open_bag_give(&mut g);
    message(&g, "question");
    // Keep the physical chooser A held, including when FB is first encountered.
    for _ in 0..512 {
        if state(&g)["message"]["state"] == "Clear" {
            break;
        }
        keys(&mut g, &[GbButton::A]);
    }
    assert_eq!(state(&g)["message"]["state"], "Clear");
    let offset = state(&g)["message"]["offset"].clone();
    for _ in 0..16 {
        keys(&mut g, &[GbButton::A]);
        assert_eq!(state(&g)["message"]["offset"], offset);
        assert!(task(&g, "WaitQuestion"));
        unchanged(&g, &before);
    }
    // question() independently releases, advances only this paragraph, waits
    // for natural EOS, then observes the next priority0 callback.
    question(&mut g);
    unchanged(&g, &before);
    tap(&mut g, GbButton::B);
    assert!(task(&g, "UpdateHeld"));
    unchanged(&g, &before);
    returned(&mut g, true);
    unchanged(&g, &before);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_yes_commits_once_but_new_held_icon_waits_for_helper_and_vblank() {
    let mut g = game(Some("POTION"), "ANTIDOTE", 1);
    let bank = g.native_mail.clone();
    open_party_give(&mut g);
    question(&mut g);
    // Actual original Menu_ProcessInputNoWrapClearOnChoose gives A precedence
    // over B and movement; cursor was YES, so all four buttons still accept.
    keys(
        &mut g,
        &[GbButton::A, GbButton::B, GbButton::Up, GbButton::Down],
    );
    assert!(task(&g, "UpdateHeld"));
    message(&g, "switched");
    assert_eq!(g.party[0].held_item.as_deref(), Some("ANTIDOTE"));
    assert_eq!(g.bag.count("ANTIDOTE"), 0);
    assert_eq!(g.bag.count("POTION"), 1);
    assert_eq!(g.native_mail, bank);
    assert_eq!(shown_held(&g).as_deref(), Some("POTION"));
    result_wait(&mut g, "switched");
    for _ in 0..16 {
        frame(&mut g);
        assert_eq!(shown_held(&g).as_deref(), Some("POTION"));
        assert_eq!(g.bag.count("POTION"), 1);
    }
    release_result(&mut g, "switched");
    assert_eq!(shown_held(&g).as_deref(), Some("POTION"));
    frame(&mut g); // UpdateHeld now builds CPU OAM, after this frame's VBlank.
    assert_eq!(state(&g)["held_sprite_pending"], true);
    assert_eq!(state(&g)["held_sprite_deferred"], true);
    assert_eq!(shown_held(&g).as_deref(), Some("POTION"));
    frame(&mut g); // Only this real VBlank can expose the changed held OBJ.
    assert_eq!(shown_held(&g).as_deref(), Some("ANTIDOTE"));
    returned(&mut g, false);
    assert_eq!(g.party[0].hp, 1);
    assert_eq!(g.party[0].moves[0].1, 0);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_no_wrap_keys_and_no_answer_preserve_all_native_identity() {
    let mut g = game(Some("POTION"), "ANTIDOTE", 1);
    let before = fingerprint(&g);
    open_party_give(&mut g);
    question(&mut g);
    tap(&mut g, GbButton::Up); // YES endpoint does not wrap.
    assert_eq!(state(&g)["cursor"], 0);
    tap(&mut g, GbButton::Down);
    assert_eq!(state(&g)["cursor"], 1);
    tap(&mut g, GbButton::Down); // NO endpoint does not wrap.
    assert_eq!(state(&g)["cursor"], 1);
    tap(&mut g, GbButton::Left);
    tap(&mut g, GbButton::Right);
    assert_eq!(state(&g)["cursor"], 1);
    frame(&mut g);
    keys(&mut g, &[GbButton::Up, GbButton::Down]);
    assert_eq!(state(&g)["cursor"], 0, "Up precedes Down");
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A); // Explicit NO, not cancellation by B.
    assert!(task(&g, "ReturnAfterText"));
    unchanged(&g, &before);
    returned(&mut g, false);
    unchanged(&g, &before);
}

#[test]
fn native_party_item_game_full_physical_bag_rolls_back_reserved_new_item() {
    let mut g = game(Some("POTION"), "ANTIDOTE", 2);
    let mut seen = std::collections::BTreeSet::from(["ANTIDOTE".to_string()]);
    let names = g
        .items
        .iter()
        .filter(|item| {
            item.pocket.as_deref() == Some("ITEMS")
                && item.name != "NONE"
                && item.name != "POTION"
                && seen.insert(item.name.clone())
        })
        .map(|item| item.name.clone())
        .take(firered_data::items::BAG_ITEMS_COUNT - 1)
        .collect::<Vec<_>>();
    assert_eq!(names.len(), firered_data::items::BAG_ITEMS_COUNT - 1);
    for name in names {
        assert!(g.bag.add(&name, 1));
    }
    assert_eq!(g.bag.slots.len(), firered_data::items::BAG_ITEMS_COUNT);
    assert!(g.bag.slots.iter().all(|(_, count)| *count > 0));
    let mut after_reserve = g.bag.clone();
    assert!(after_reserve.take("ANTIDOTE")); // Quantity2 keeps this physical slot.
    assert!(!after_reserve.can_add("POTION", 1));
    let rejected = serde_json::to_value(&after_reserve).unwrap();
    assert!(!after_reserve.add("POTION", 1));
    assert_eq!(serde_json::to_value(&after_reserve).unwrap(), rejected);
    let before = fingerprint(&g);
    open_bag_give(&mut g);
    question(&mut g);
    tap(&mut g, GbButton::A);
    assert!(task(&g, "UpdateHeld"));
    message(&g, "bag_full");
    unchanged(&g, &before);
    release_result(&mut g, "bag_full");
    returned(&mut g, true);
    unchanged(&g, &before);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_existing_mail_refuses_swap_without_mutating_any_raw_byte() {
    let mut g = game(Some("ORANGE_MAIL"), "ANTIDOTE", 1);
    g.party[0].mail_id = Some(2);
    let record = &mut g.native_mail.as_mut().unwrap().0[2];
    record.set_item(121);
    record.set_words([
        0x040e, 0xffff, 0x245e, 0x142f, 533, 0xfffe, 0xffff, 533, 0xffff,
    ]);
    let before = fingerprint(&g);
    open_bag_give(&mut g);
    assert!(task(&g, "UpdateHeld"));
    message(&g, "remove_mail");
    unchanged(&g, &before);
    release_result(&mut g, "remove_mail");
    returned(&mut g, true);
    unchanged(&g, &before);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_empty_held_given_message_is_native_and_does_not_open_yesno() {
    let mut g = game(None, "ANTIDOTE", 1);
    let bank = g.native_mail.clone();
    open_party_give(&mut g);
    assert!(task(&g, "UpdateHeld"));
    message(&g, "given");
    assert_eq!(state(&g)["yesno_pending"], false);
    assert_eq!(state(&g)["message"]["visible"], false);
    assert!(state(&g)["message"]["offset"].as_u64().unwrap() > 0);
    assert_eq!(g.party[0].held_item.as_deref(), Some("ANTIDOTE"));
    assert!(shown_held(&g).is_none());
    assert_eq!(g.bag.count("ANTIDOTE"), 0);
    assert_eq!(g.native_mail, bank);
    release_result(&mut g, "given");
    frame(&mut g);
    assert_eq!(state(&g)["held_sprite_pending"], true);
    assert!(shown_held(&g).is_none());
    frame(&mut g);
    assert_eq!(shown_held(&g).as_deref(), Some("ANTIDOTE"));
    returned(&mut g, false);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_bag_paper_reserves_then_allocates_only_after_actual_close_fade() {
    let mut g = game(Some("POTION"), "HARBOR_MAIL", 1);
    let original = g.native_mail.clone().unwrap();
    open_bag_give(&mut g);
    question(&mut g);
    tap(&mut g, GbButton::A);
    assert!(task(&g, "ParentHandoff"));
    assert_eq!(parent(&g)["callback"], "RunParty");
    assert_eq!(parent(&g)["task"], "CloseParty");
    assert_eq!(state(&g)["reserved_mail"], true);
    assert_eq!(g.bag.count("HARBOR_MAIL"), 0);
    assert_eq!(g.bag.count("POTION"), 1);
    assert_eq!(g.party[0].held_item.as_deref(), Some("POTION"));
    assert_eq!(g.party[0].mail_id, Some(NO_MAIL));
    assert_eq!(g.native_mail, Some(original.clone()));
    assert!(g.easy_chat.is_none());
    let mut fade_callbacks = 0;
    let mut saw_writer_callback_boundary = false;
    for _ in 0..128 {
        if g.easy_chat.is_some() {
            break;
        }
        let owner = parent(&g);
        if owner["callback"] == "RunParty" {
            assert_eq!(owner["task"], "CloseParty");
            assert!(task(&g, "ParentHandoff"));
            fade_callbacks += 1;
        } else {
            assert_eq!(owner["callback"], "WriteMailToGiveMonFromBag");
            assert!(g.native_party_item_give.is_none());
            saw_writer_callback_boundary = true;
        }
        assert_eq!(
            g.native_mail,
            Some(original.clone()),
            "no GiveMailToMon before the native close callback"
        );
        assert_eq!(g.party[0].held_item.as_deref(), Some("POTION"));
        assert_eq!(g.party[0].mail_id, Some(NO_MAIL));
        frame(&mut g);
    }
    assert!(fade_callbacks > 1, "the actual owner fade must run");
    assert!(
        saw_writer_callback_boundary,
        "FreePartyPointers schedules the writer; it cannot allocate in that same callback"
    );
    let writer = g
        .easy_chat
        .as_ref()
        .expect("actual fade hands ownership to writer");
    assert!(writer.from_bag);
    assert_eq!(writer.item, "HARBOR_MAIL");
    assert!(g.native_party_item_give.is_none());
    assert_eq!(g.party[0].mail_id, Some(0));
    assert_eq!(g.party[0].held_item.as_deref(), Some("HARBOR_MAIL"));
    let allocated = g.native_mail.as_ref().unwrap();
    assert_eq!(
        &allocated.0[1..],
        &original.0[1..],
        "all fifteen unrelated records, including stale empties"
    );
    assert_eq!(allocated.0[0].words(), [0xffff; 9]);
    assert_eq!(allocated.0[0].item(), 122);
    assert_eq!(allocated.0[0].trainer_id(), &[0x78, 0x56, 0x34, 0x12]);
    continue_matches(&g);
}

#[test]
fn native_party_item_game_take_success_empty_and_full_keep_native_prompt_until_vblank() {
    // Original CursorCB_TakeItem's three TryTakeMonItem results; source/C
    // expectation is independent of the GIVE/swap task model.
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../../../../../assets/recreation-mailbox/oracle/party-item-take-original-001/messages.json"))
    .unwrap();
    for (old, full, label) in [
        (Some("POTION"), false, "take_received"),
        (None, false, "take_empty"),
        (Some("POTION"), true, "take_full"),
    ] {
        let mut g = game(old, "ANTIDOTE", 1);
        if full {
            let mut seen = std::collections::BTreeSet::from(["ANTIDOTE".to_string()]);
            let names = g
                .items
                .iter()
                .filter(|item| {
                    item.pocket.as_deref() == Some("ITEMS")
                        && item.name != "NONE"
                        && item.name != "POTION"
                        && seen.insert(item.name.clone())
                })
                .map(|item| item.name.clone())
                .take(firered_data::items::BAG_ITEMS_COUNT - 1)
                .collect::<Vec<_>>();
            assert_eq!(names.len(), firered_data::items::BAG_ITEMS_COUNT - 1);
            for name in names {
                assert!(g.bag.add(&name, 1));
            }
            assert_eq!(g.bag.slots.len(), firered_data::items::BAG_ITEMS_COUNT);
            assert!(
                !g.bag.can_add("POTION", 1),
                "real physical Items pocket is full before TAKE"
            );
        }
        let before = fingerprint(&g);
        let mut expected_bag = g.bag.clone();
        let succeeds = old.is_some() && !full;
        if succeeds {
            assert!(expected_bag.add("POTION", 1));
        }
        party_item_menu(&mut g);
        tap(&mut g, GbButton::Down);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::ItemMenu { row: 1 }
        ));
        let age = g.menu.as_ref().unwrap().party_age;
        tap(&mut g, GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().party_age, age.wrapping_add(2));
        assert!(task(&g, "UpdateHeld"));
        assert_eq!(state(&g)["taking"], true);
        assert_eq!(state(&g)["menu_removal_pending"], true);
        assert!(
            matches!(
                g.menu.as_ref().unwrap().state,
                crate::battle::MenuState::ItemMenu { row: 1 }
            ),
            "CPU window removal cannot replace the already published popup"
        );
        assert_eq!(state(&g)["message"]["raw"], expected[label]["raw"]);
        assert_eq!(expected[label]["keep_open"], 1);
        assert_eq!(state(&g)["message"]["visible"], false);
        assert!(state(&g)["message"]["offset"].as_u64().unwrap() > 0);
        assert_eq!(g.native_mail, before.0);
        assert_eq!(
            serde_json::to_value(&g.bag).unwrap(),
            serde_json::to_value(&expected_bag).unwrap()
        );
        assert_eq!(shown_held(&g).as_deref(), old);
        assert_eq!(
            g.party[0].held_item.as_deref(),
            if succeeds { None } else { old }
        );
        frame(&mut g);
        assert_eq!(state(&g)["menu_removal_pending"], false);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Party
        ));
        assert_eq!(state(&g)["message"]["visible"], true);
        until(&mut g, 1024, |g| state(g)["message"]["state"] == "Wait");
        for _ in 0..8 {
            frame(&mut g);
            assert_eq!(state(&g)["helper_live"], true);
            assert_eq!(shown_held(&g).as_deref(), old);
        }
        tap(&mut g, GbButton::A);
        assert_eq!(state(&g)["message"]["state"], "Glyph");
        assert_eq!(state(&g)["helper_live"], true);
        frame(&mut g);
        assert_eq!(state(&g)["helper_live"], false);
        assert_eq!(state(&g)["held_sprite_pending"], false);
        frame(&mut g);
        assert_eq!(state(&g)["held_sprite_pending"], true);
        assert_eq!(shown_held(&g).as_deref(), old);
        frame(&mut g);
        assert_eq!(shown_held(&g).as_deref(), if succeeds { None } else { old });
        returned(&mut g, false);
        if !succeeds {
            unchanged(&g, &before);
        }
        assert_eq!(g.native_mail, before.0);
        assert_eq!(g.party[0].hp, 1);
        assert_eq!(g.party[0].moves[0].1, 0);
        continue_matches(&g);
    }
}
