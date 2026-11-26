//! Real Game keyboard/callback acceptance for the native party TAKE owner.
//! Registered by game.rs as a child module. Expectations come from original
//! party_menu.c:1519-1547, 3646-3726 and mail_data.c, not a second task model.
//! Fixtures are constructed before opening START; subsequent service completion
//! is supplied only by real Game callbacks, the native printer and VBlank.
use super::*;
use crate::party_mail_take::{Message, Task};
use firered_data::native_mail::{NativeMail, NativeMailBank, NO_MAIL};

fn game() -> FireRedGame {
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
    mon.hp = 1;
    mon.moves[0].1 = 0;
    mon.mail_id = Some(2); // Reference identity is independent of party slot 0.
    mon.held_item = Some("ORANGE_MAIL".into());
    g.party.push(mon);
    g.bag = firered_data::Bag::default();
    // Empty records retain deliberately distinct stale bytes. Neither a failed
    // transaction nor a successful one may normalize unrelated empty records.
    let mut bank = NativeMailBank::cleared();
    for (i, record) in bank.0.iter_mut().enumerate() {
        *record = NativeMail([0x80 + i as u8; 34]);
        record.set_item(0);
    }
    let mut letter = NativeMail([0xa5; 34]);
    letter.set_words([
        0x040e, 0xffff, 0x245e, 0x142f, 533, 0xffff, 0xfffe, 533, 0xffff,
    ]);
    letter.0[18..26].copy_from_slice(&[0xbb, 0xbc, 0xbd, 0xbe, 0xff, 7, 8, 9]);
    letter.0[26..30].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
    letter.set_species(25);
    letter.set_item(121);
    bank.0[2] = letter;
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
    frame(g); // A physical release, not an InitKeys reset.
    keys(g, &[button]);
}
fn state(g: &FireRedGame) -> serde_json::Value {
    g.native_party_mail_take
        .as_ref()
        .map_or(serde_json::Value::Null, |host| host.debug())
}
fn is_task(g: &FireRedGame, task: Task) -> bool {
    state(g)["task"] == task.native_name()
}
fn until(g: &mut FireRedGame, limit: usize, condition: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..limit {
        if condition(g) {
            return;
        }
        frame(g);
    }
    assert!(condition(g), "native TAKE callback bound: {}", state(g));
}
fn raw_message(g: &FireRedGame, expected: Message) {
    assert_eq!(
        state(g)["message"]["raw"],
        serde_json::json!(expected.native_bytes())
    );
}
fn shown_held(g: &FireRedGame) -> Option<String> {
    g.native_party_mail_take.as_ref().map_or_else(
        || g.party[0].held_item.clone(),
        |host| host.displayed_party(&g.party)[0].held_item.clone(),
    )
}
fn chooser(g: &mut FireRedGame) {
    until(g, 64, |g| {
        g.native_party_mail_take.is_none()
            && g.menu.as_ref().is_some_and(|menu| {
                matches!(menu.state, crate::battle::MenuState::Party)
                    && menu.menu_entry.is_none()
                    && menu.fade_y() == 0
            })
    });
}
fn choose_take(g: &mut FireRedGame) {
    // START -> POKeMON -> lead -> MAIL -> TAKE. No direct pending action,
    // task injection, host begin, synthetic printer ACK or manual VBlank.
    tap(g, GbButton::Start);
    until(g, 128, |g| {
        g.menu.as_ref().is_some_and(|menu| !menu.root_locked())
    });
    let target = g
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|item| *item == "POKéMON")
        .unwrap();
    for _ in 0..7 {
        if g.menu.as_ref().unwrap().cursor == target {
            break;
        }
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, target);
    tap(g, GbButton::A);
    until(g, 256, |g| {
        g.menu.as_ref().is_some_and(|menu| {
            matches!(menu.state, crate::battle::MenuState::Party)
                && menu.menu_entry.is_none()
                && menu.fade_y() == 0
        })
    });
    frame(g);
    tap(g, GbButton::A);
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MonMenu
    ));
    let refs = g.party.iter().collect::<Vec<_>>();
    let actions = g.menu.as_ref().unwrap().field_party_actions(&refs);
    let mail_row = actions
        .iter()
        .position(|(label, _)| label == "MAIL")
        .unwrap();
    for _ in 0..mail_row {
        tap(g, GbButton::Down);
    }
    tap(g, GbButton::A);
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MailMenu { row: 0 }
    ));
    tap(g, GbButton::Down);
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MailMenu { row: 1 }
    ));
    let age = g.menu.as_ref().unwrap().party_age;
    tap(g, GbButton::A);
    assert_eq!(
        g.menu.as_ref().unwrap().party_age,
        age.wrapping_add(2),
        "release and TAKE callbacks each animate once, including newly created helper"
    );
}
fn open_take(g: &mut FireRedGame) {
    choose_take(g);
    assert!(is_task(g, Task::WaitSendQuestion), "{}", state(g));
    raw_message(g, Message::SendToPc);
    assert_eq!(state(g)["helper_live"], true);
}
fn question(g: &mut FireRedGame, task: Task) {
    until(g, 512, |g| is_task(g, task));
    assert_eq!(state(g)["helper_live"], false);
    assert_eq!(state(g)["yesno_cpu"], true);
    assert_eq!(state(g)["cursor"], 0, "native yes/no opens at YES");
}
fn discard_question(g: &mut FireRedGame, first_no: GbButton) {
    question(g, Task::SendQuestionInput);
    if first_no == GbButton::A {
        tap(g, GbButton::Down);
    }
    tap(g, first_no);
    assert!(is_task(g, Task::WaitDiscardQuestion));
    raw_message(g, Message::DiscardWarning);
    question(g, Task::DiscardQuestionInput);
}
fn result_wait(g: &mut FireRedGame, expected: Message) {
    raw_message(g, expected);
    assert!(expected
        .native_bytes()
        .windows(2)
        .any(|bytes| bytes == [0xfc, 9]));
    until(g, 1024, |g| state(g)["message"]["state"] == "Wait");
    assert_eq!(state(g)["helper_live"], true);
}
fn finish_result(g: &mut FireRedGame, expected: Message) {
    result_wait(g, expected);
    keys(g, &[GbButton::A]); // fresh press only releases FC09.
    assert_eq!(state(g)["message"]["state"], "Glyph");
    assert_eq!(state(g)["helper_live"], true);
    frame(g); // priority0 still sees helper; priority1 consumes EOS.
    assert_eq!(state(g)["helper_live"], false);
    let updates_held = is_task(g, Task::UpdateHeldSprite);
    frame(g); // owner builds the new OAM pose and schedules ChooseMon.
    if updates_held {
        assert_eq!(state(g)["held_sprite_pending"], true);
        assert_eq!(state(g)["held_sprite_deferred"], true);
        assert_eq!(
            shown_held(g).as_deref(),
            Some("ORANGE_MAIL"),
            "BuildOamBuffer changes CPU OAM, not the already loaded hardware OAM"
        );
    }
    frame(g); // The real Game VBlank publishes OAM before retiring the host.
    chooser(g);
    if updates_held {
        assert!(shown_held(g).is_none());
    }
}
fn unchanged(
    g: &FireRedGame,
    bank: &Option<NativeMailBank>,
    party: &serde_json::Value,
    bag: &serde_json::Value,
) {
    assert_eq!(
        &g.native_mail, bank,
        "all 544 native bytes, including empty stale records"
    );
    assert_eq!(
        &serde_json::to_value(&g.party).unwrap(),
        party,
        "complete Mon identity/HP/PP/payload"
    );
    assert_eq!(&serde_json::to_value(&g.bag).unwrap(), bag);
}
fn save_continue(g: &FireRedGame) {
    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&saved);
    assert_eq!(continued.native_mail, g.native_mail);
    assert_eq!(
        serde_json::to_value(&continued.party).unwrap(),
        serde_json::to_value(&g.party).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&continued.bag).unwrap(),
        serde_json::to_value(&g.bag).unwrap()
    );
    assert_eq!(continued.player_name, g.player_name);
    assert_eq!(continued.trainer_id, g.trainer_id);
    assert!(
        continued.native_party_mail_take.is_none(),
        "Continue restores data, not an active task"
    );
}

#[test]
fn native_party_take_game_removes_mail_popup_only_at_next_real_vblank() {
    let mut g = game();
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = serde_json::to_value(&g.bag).unwrap();
    open_take(&mut g);
    // CursorCB_TakeMail already ran both PartyMenuRemoveWindow calls and
    // appended the new priority1 text helper. Their CPU changes cannot alter
    // the BG2 tilemap which was published before this Game callback.
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MailMenu { row: 1 }
    ));
    assert_eq!(state(&g)["menu_removal_pending"], true);
    assert!(is_task(&g, Task::WaitSendQuestion));
    assert_eq!(state(&g)["helper_live"], true);
    assert!(state(&g)["message"]["offset"].as_u64().unwrap() > 0);
    unchanged(&g, &bank, &party, &bag);
    let age = g.menu.as_ref().unwrap().party_age;
    frame(&mut g); // advance_vblank_rng publishes BG2 before the next CB2.
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::Party
    ));
    assert_eq!(state(&g)["menu_removal_pending"], false);
    assert!(is_task(&g, Task::WaitSendQuestion));
    assert_eq!(state(&g)["helper_live"], true);
    assert_eq!(g.menu.as_ref().unwrap().party_age, age.wrapping_add(1));
    unchanged(&g, &bank, &party, &bag);
}

#[test]
fn native_party_take_game_question_helper_precedes_menu_and_held_a_cannot_answer() {
    let mut g = game();
    let bank = g.native_mail.clone();
    open_take(&mut g);
    assert_eq!(
        state(&g)["callbacks"],
        1,
        "new priority1 helper runs in the TAKE callback"
    );
    assert!(state(&g)["message"]["offset"].as_u64().unwrap() > 0);
    let age = g.menu.as_ref().unwrap().party_age;
    let mut callbacks = 0u32;
    // Keep the TAKE A physically held through all glyphs/EOS/menu creation.
    while state(&g)["helper_live"] == true {
        assert!(!is_task(&g, Task::SendQuestionInput));
        assert_eq!(state(&g)["yesno_cpu"], false);
        keys(&mut g, &[GbButton::A]);
        callbacks += 1;
        assert!(callbacks < 512);
    }
    assert!(is_task(&g, Task::WaitSendQuestion));
    assert_eq!(
        state(&g)["yesno_cpu"],
        false,
        "priority0 did not see this callback's EOS"
    );
    assert_eq!(
        g.menu.as_ref().unwrap().party_age,
        age.wrapping_add(callbacks)
    );
    keys(&mut g, &[GbButton::A]);
    assert!(is_task(&g, Task::SendQuestionInput));
    for _ in 0..12 {
        keys(&mut g, &[GbButton::A]);
        assert!(
            is_task(&g, Task::SendQuestionInput),
            "held A is not fresh yes/no input"
        );
    }
    assert_eq!(g.native_mail, bank);
    assert_eq!(g.party[0].mail_id, Some(2));
}

#[test]
fn native_party_take_game_send_pc_commits_raw_then_waits_for_helper_before_held_sprite() {
    let mut g = game();
    let original = g.native_mail.clone().unwrap();
    let bag = serde_json::to_value(&g.bag).unwrap();
    let mut expected = original.clone();
    expected.0[6] = original.0[2];
    expected.0[2].set_item(0); // ClearMailStruct clears only itemId.
    open_take(&mut g);
    question(&mut g, Task::SendQuestionInput);
    tap(&mut g, GbButton::A);
    assert!(is_task(&g, Task::UpdateHeldSprite));
    assert_eq!(g.native_mail, Some(expected));
    assert_eq!(g.party[0].mail_id, Some(NO_MAIL));
    assert!(g.party[0].held_item.is_none());
    assert_eq!(shown_held(&g).as_deref(), Some("ORANGE_MAIL"));
    assert_eq!(state(&g)["held_sprite_deferred"], true);
    assert_eq!(state(&g)["held_sprite_pending"], false);
    result_wait(&mut g, Message::SentToPc);
    let age = g.menu.as_ref().unwrap().party_age;
    for _ in 0..16 {
        frame(&mut g);
        assert!(is_task(&g, Task::UpdateHeldSprite));
        assert_eq!(shown_held(&g).as_deref(), Some("ORANGE_MAIL"));
    }
    assert_eq!(g.menu.as_ref().unwrap().party_age, age.wrapping_add(16));
    keys(&mut g, &[GbButton::B]);
    assert_eq!(state(&g)["message"]["state"], "Glyph");
    assert_eq!(state(&g)["helper_live"], true);
    frame(&mut g);
    assert!(is_task(&g, Task::UpdateHeldSprite));
    assert_eq!(state(&g)["helper_live"], false);
    assert_eq!(state(&g)["held_sprite_pending"], false);
    assert_eq!(
        shown_held(&g).as_deref(),
        Some("ORANGE_MAIL"),
        "helper exit is not a held OBJ update"
    );
    frame(&mut g);
    assert_eq!(state(&g)["held_sprite_pending"], true);
    assert_eq!(state(&g)["held_sprite_deferred"], true);
    assert_eq!(
        shown_held(&g).as_deref(),
        Some("ORANGE_MAIL"),
        "priority0 issued HeldSprite but this callback's OAM is not loaded yet"
    );
    frame(&mut g);
    assert!(
        shown_held(&g).is_none(),
        "the next real VBlank loads new OAM and retires the completed host"
    );
    chooser(&mut g);
    assert_eq!(
        serde_json::to_value(&g.bag).unwrap(),
        bag,
        "sending to PC never adds stationery to BAG"
    );
    assert_eq!(g.party[0].hp, 1);
    assert_eq!(g.party[0].moves[0].1, 0);
    save_continue(&g);
}

#[test]
fn native_party_take_game_b_and_no_reach_discard_then_b_and_no_preserve_identity() {
    for first_no in [GbButton::A, GbButton::B] {
        for second_no in [GbButton::A, GbButton::B] {
            let mut g = game();
            let bank = g.native_mail.clone();
            let party = serde_json::to_value(&g.party).unwrap();
            let bag = serde_json::to_value(&g.bag).unwrap();
            open_take(&mut g);
            discard_question(&mut g, first_no);
            unchanged(&g, &bank, &party, &bag);
            if second_no == GbButton::A {
                tap(&mut g, GbButton::Down);
                assert_eq!(state(&g)["cursor"], 1);
            }
            tap(&mut g, second_no);
            assert!(
                is_task(&g, Task::ReturnAfterText),
                "NO/B schedules the next callback, not inline ChooseMon"
            );
            unchanged(&g, &bank, &party, &bag);
            chooser(&mut g);
            unchanged(&g, &bank, &party, &bag);
            save_continue(&g);
        }
    }
}

#[test]
fn native_party_take_game_discard_yes_adds_one_stationery_and_keeps_stale_record_bytes() {
    let mut g = game();
    let mut expected = g.native_mail.clone().unwrap();
    expected.0[2].set_item(0);
    open_take(&mut g);
    discard_question(&mut g, GbButton::B);
    tap(&mut g, GbButton::A);
    assert!(is_task(&g, Task::UpdateHeldSprite));
    assert_eq!(g.native_mail, Some(expected));
    assert_eq!(g.party[0].mail_id, Some(NO_MAIL));
    assert!(g.party[0].held_item.is_none());
    assert_eq!(g.bag.count("ORANGE_MAIL"), 1);
    assert_eq!(shown_held(&g).as_deref(), Some("ORANGE_MAIL"));
    finish_result(&mut g, Message::Taken);
    assert!(shown_held(&g).is_none());
    assert_eq!(
        g.bag.count("ORANGE_MAIL"),
        1,
        "native AddBagItem runs once, not again on observer effects"
    );
    save_continue(&g);
}

#[test]
fn native_party_take_game_pc_full_result_cannot_drop_record_or_clear_mon() {
    let mut g = game();
    for slot in 6..16 {
        g.native_mail.as_mut().unwrap().0[slot].set_item(121 + (slot - 6) as u16);
    }
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = serde_json::to_value(&g.bag).unwrap();
    open_take(&mut g);
    question(&mut g, Task::SendQuestionInput);
    tap(&mut g, GbButton::A);
    assert!(is_task(&g, Task::ReturnAfterText));
    unchanged(&g, &bank, &party, &bag);
    result_wait(&mut g, Message::PcFull);
    for _ in 0..8 {
        frame(&mut g);
    }
    assert!(is_task(&g, Task::ReturnAfterText));
    assert_eq!(state(&g)["helper_live"], true);
    finish_result(&mut g, Message::PcFull);
    unchanged(&g, &bank, &party, &bag);
    save_continue(&g);
}

#[test]
fn native_party_take_game_bag_full_result_does_not_erase_mail_or_squeeze_other_items() {
    let mut g = game();
    let items = firered_data::ItemDb::shared();
    // The original table has several unused rows named NONE. Counting table
    // rows fills fewer physical Bag slots because add() merges equal names.
    // Select distinct real constants, preserving source-table order.
    let mut seen = std::collections::BTreeSet::new();
    let names = items
        .iter()
        .filter(|item| {
            item.pocket.as_deref() == Some("ITEMS")
                && item.name != "NONE"
                && item.name != "ORANGE_MAIL"
                && seen.insert(item.name.clone())
        })
        .map(|item| item.name.clone())
        .take(firered_data::items::BAG_ITEMS_COUNT)
        .collect::<Vec<_>>();
    assert_eq!(names.len(), firered_data::items::BAG_ITEMS_COUNT);
    for name in names {
        assert!(g.bag.add(&name, 1));
    }
    assert_eq!(g.bag.slots.len(), firered_data::items::BAG_ITEMS_COUNT);
    assert!(g.bag.slots.iter().all(|(name, quantity)| {
        *quantity > 0 && items.get(name).unwrap().pocket.as_deref() == Some("ITEMS")
    }));
    assert!(g.bag.physical_holes.is_empty());
    assert_eq!(g.bag.count("ORANGE_MAIL"), 0);
    assert!(!g.bag.can_add("ORANGE_MAIL", 1));
    let mut rejected = g.bag.clone();
    assert!(!rejected.add("ORANGE_MAIL", 1));
    assert_eq!(
        rejected, g.bag,
        "failed addition must preserve the full bag"
    );
    let bank = g.native_mail.clone();
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = serde_json::to_value(&g.bag).unwrap();
    open_take(&mut g);
    discard_question(&mut g, GbButton::B);
    tap(&mut g, GbButton::A);
    assert!(is_task(&g, Task::ReturnAfterText));
    unchanged(&g, &bank, &party, &bag);
    finish_result(&mut g, Message::ExpandedBagFull);
    unchanged(&g, &bank, &party, &bag);
    save_continue(&g);
}

#[test]
fn native_party_take_game_yesno_uses_a_b_up_down_priority_and_no_wrap() {
    let mut g = game();
    open_take(&mut g);
    question(&mut g, Task::SendQuestionInput);
    tap(&mut g, GbButton::Up);
    assert_eq!(state(&g)["cursor"], 0, "UP at YES never wraps to NO");
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::Down);
    assert_eq!(state(&g)["cursor"], 1, "DOWN at NO never wraps to YES");
    frame(&mut g);
    keys(&mut g, &[GbButton::Up, GbButton::Down]);
    assert_eq!(state(&g)["cursor"], 0, "UP wins over DOWN");
    frame(&mut g);
    keys(&mut g, &[GbButton::Left, GbButton::Right]);
    assert_eq!(state(&g)["cursor"], 0);
    assert!(is_task(&g, Task::SendQuestionInput));
    frame(&mut g);
    keys(
        &mut g,
        &[GbButton::A, GbButton::B, GbButton::Up, GbButton::Down],
    );
    assert!(
        is_task(&g, Task::UpdateHeldSprite),
        "A wins over B and direction, confirming current YES"
    );
    assert!(g.party[0].held_item.is_none());
    finish_result(&mut g, Message::SentToPc);

    let mut g = game();
    let bank = g.native_mail.clone();
    open_take(&mut g);
    question(&mut g, Task::SendQuestionInput);
    frame(&mut g);
    keys(&mut g, &[GbButton::B, GbButton::Up, GbButton::Down]);
    assert!(
        is_task(&g, Task::WaitDiscardQuestion),
        "B wins over direction; no send-to-PC action"
    );
    assert_eq!(g.native_mail, bank);
    question(&mut g, Task::DiscardQuestionInput);
    frame(&mut g);
    keys(&mut g, &[GbButton::B, GbButton::Up, GbButton::Down]);
    assert!(is_task(&g, Task::ReturnAfterText));
    chooser(&mut g);
    assert_eq!(g.native_mail, bank);
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
}

#[test]
fn native_party_take_game_unknown_legacy_and_damaged_reference_refuse_without_inventing_or_erasing()
{
    // Refusal is a compatibility boundary, not a claim that the legacy
    // migration/discard experience is complete. Never invent sender/TID or
    // resolve the two PSYCHIC identities from the legacy spelling.
    for (mail_id, has_bank) in [
        (Some(2), false),
        (None, false),
        (None, true),
        (Some(NO_MAIL), true),
        (Some(16), true),
    ] {
        let mut g = game();
        g.party[0].mail_id = mail_id;
        let mut words = vec![
            "PSYCHIC".into(),
            "".into(),
            "unresolved legacy spelling".into(),
        ];
        words.extend((3..11).map(|i| format!("legacy {i}")));
        g.party[0].mail = Some(firered_data::pokedex::MonMail::new(words));
        if !has_bank {
            g.native_mail = None;
        }
        let bank = g.native_mail.clone();
        let party = serde_json::to_value(&g.party).unwrap();
        let bag = serde_json::to_value(&g.bag).unwrap();
        choose_take(&mut g);
        assert!(
            g.native_party_mail_take.is_none(),
            "invalid/unknown identity is not a native allocation"
        );
        unchanged(&g, &bank, &party, &bag);
        for _ in 0..8 {
            frame(&mut g);
        }
        unchanged(&g, &bank, &party, &bag);
        assert!(g.native_party_mail_take.is_none());
        save_continue(&g);
    }
}
