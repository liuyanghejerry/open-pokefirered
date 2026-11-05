//! The original Easy Chat Confirm handler copies external template words before
//! returning action23 and starting the exit fade. Game must publish that copy
//! to the real native bank immediately, not wait for writer dismantling.
//! Cancel returns action23 without copying. All interaction after setup below
//! goes through physical Game keyboard channels and actual owner callbacks.
use super::*;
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
    g.dex_seen.clear();
    g.teleport(7, 5);
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]);
    mon.nickname = "CHAR".into();
    mon.mail_id = Some(NO_MAIL);
    mon.hp = 1;
    mon.moves[0].1 = 0;
    g.party.push(mon);
    g.bag = firered_data::Bag::default();
    assert!(g.bag.add("ORANGE_MAIL", 1));
    let mut bank = NativeMailBank::cleared();
    for (slot, record) in bank.0.iter_mut().enumerate() {
        *record = NativeMail([0x80 + slot as u8; 34]);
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
    frame(g); // Release through InitKeys' actual Game channels, not a reset.
    keys(g, &[button]);
}
fn observed(g: &FireRedGame) -> serde_json::Value {
    g.easy_chat
        .as_ref()
        .map_or(serde_json::Value::Null, |w| w.screen.debug_snapshot())
}
fn until(g: &mut FireRedGame, limit: usize, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..limit {
        if predicate(g) {
            return;
        }
        frame(g);
    }
    let parent = g.native_party_bag_parent.as_ref()
        .map_or(serde_json::Value::Null, |host| host.debug());
    assert!(predicate(g),
        "Game writer callback bound: writer={}, parent={}/{}/{}, menu={:?}",
        observed(g), parent["callback"], parent["task"], parent["ready"],
        g.menu.as_ref().map(|menu| &menu.state));
}
fn ready(g: &mut FireRedGame) {
    until(g, 4096, |g| {
        g.easy_chat
            .as_ref()
            .is_some_and(|w| w.screen.ready_for_input())
    });
    assert_eq!(observed(g)["error"], serde_json::Value::Null);
}
fn chat_tap(g: &mut FireRedGame, button: GbButton) {
    ready(g);
    tap(g, button);
    ready(g);
}
fn bag_ready(g: &FireRedGame) -> bool {
    g.native_party_bag_parent.as_ref().is_some_and(|host| {
        let parent = host.debug();
        parent["ready"] == true && parent["callback"] == "RunBag"
            && parent["task"] == "BagInput"
    }) && g.menu.as_ref().is_some_and(|menu| {
        matches!(menu.state, crate::battle::MenuState::Bag)
            && menu.menu_entry.is_none() && menu.fade_y() == 0
    })
}
fn open_writer(g: &mut FireRedGame) -> NativeMailBank {
    // Real START -> BAG -> paper context GIVE -> lead -> native close fade ->
    // CB2_WriteMailToGiveMonFromBag. No open/write helper is called by tests.
    tap(g, GbButton::Start);
    until(g, 128, |g| {
        g.menu.as_ref().is_some_and(|m| !m.root_locked())
    });
    let bag = g
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|label| *label == "BAG")
        .unwrap();
    for _ in 0..8 {
        if g.menu.as_ref().unwrap().cursor == bag {
            break;
        }
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, bag);
    tap(g, GbButton::A);
    until(g, 512, bag_ready);
    frame(g);
    frame(g);
    tap(g, GbButton::A);
    tap(g, GbButton::Down);
    tap(g, GbButton::A);
    until(g, 512, |g| {
        g.native_party_bag_parent
            .as_ref()
            .is_some_and(|host| host.debug()["ready"] == true)
            && g.menu.as_ref().is_some_and(|m| {
                matches!(m.state, crate::battle::MenuState::Party)
                    && m.menu_entry.is_none()
                    && m.fade_y() == 0
            })
    });
    frame(g);
    tap(g, GbButton::A);
    ready(g);
    assert_eq!(g.party[0].mail_id, Some(0));
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert_eq!(g.bag.count("ORANGE_MAIL"), 0);
    let allocated = g.native_mail.clone().unwrap();
    assert_eq!(allocated.0[0].words(), [0xffff; 9]);
    assert_eq!(allocated.0[0].item(), 121);
    assert_eq!(allocated.0[0].trainer_id(), &[0x78, 0x56, 0x34, 0x12]);
    allocated
}
fn select_first_native_word(g: &mut FireRedGame) -> [u16; 9] {
    chat_tap(g, GbButton::A); // First field -> first enabled group.
    assert!(matches!(
        g.easy_chat.as_ref().unwrap().screen.stage,
        crate::easy_chat::Stage::Group
    ));
    assert_eq!(
        g.easy_chat.as_ref().unwrap().screen.group_id(),
        Some("TRAINER")
    );
    chat_tap(g, GbButton::A); // TRAINER's original alphabeticalOrder list.
    assert!(matches!(
        g.easy_chat.as_ref().unwrap().screen.stage,
        crate::easy_chat::Stage::Word
    ));
    // Original C display-group/ROM word-info oracle: native TRAINER group's
    // first displayed entry is ID0x0215 BAG, not word-info slot0 I CHOOSE YOU.
    assert_eq!(
        g.easy_chat.as_ref().unwrap().screen.selected_native_word(),
        Some(0x0215)
    );
    chat_tap(g, GbButton::A);
    assert!(matches!(
        g.easy_chat.as_ref().unwrap().screen.stage,
        crate::easy_chat::Stage::Field
    ));
    let expected = [
        0x0215, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff,
    ];
    assert_eq!(
        g.easy_chat.as_ref().unwrap().screen.edited_native_words(),
        expected
    );
    expected
}
fn in_exit_fade(g: &FireRedGame) {
    let writer = g
        .easy_chat
        .as_ref()
        .expect("confirmation callback keeps the writer alive during fade");
    assert!(!writer.screen.returned());
    assert!(!writer.screen.ready_for_input());
    let view = observed(g);
    assert_eq!(
        view["owner"]["state"], 3,
        "original action23 starts owner exit state3"
    );
    assert_eq!(view["graphics"]["fade"]["active"], true);
}

#[test]
fn mail_write_commit_game_yes_updates_real_bank_in_confirm_callback_before_exit_fade_returns() {
    let mut g = game();
    let allocated = open_writer(&mut g);
    let expected = select_first_native_word(&mut g);
    assert_eq!(
        g.native_mail,
        Some(allocated.clone()),
        "editing private EC fields does not commit"
    );
    chat_tap(&mut g, GbButton::Start);
    assert_eq!(observed(&g)["yes_no"]["dialog"], "Confirm");
    assert_eq!(observed(&g)["yes_no"]["yes"], true);
    assert_eq!(g.native_mail, Some(allocated.clone()));
    tap(&mut g, GbButton::A); // Do not settle or wait for the parent return.
    in_exit_fade(&g);
    let mut committed = allocated.clone();
    committed.0[0].set_words(expected);
    assert_eq!(
        g.native_mail,
        Some(committed.clone()),
        "external words memcpy occurs in the YES callback, before owner teardown"
    );
    assert_eq!(g.party[0].mail_id, Some(0));
    assert_eq!(g.bag.count("ORANGE_MAIL"), 0);
    // Saving while the writer still owns callbacks must see the new payload.
    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    assert_eq!(saved.native_mail, Some(committed.clone()));
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&saved);
    assert_eq!(continued.native_mail, Some(committed));
    assert_eq!(continued.party[0].mail_id, Some(0));
    assert_eq!(continued.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert!(continued.easy_chat.is_none());
}

#[test]
fn mail_write_commit_game_cancel_never_copies_edits_and_only_clears_item_after_real_teardown() {
    let mut g = game();
    let allocated = open_writer(&mut g);
    let edited = select_first_native_word(&mut g);
    assert_ne!(allocated.0[0].words(), edited);
    chat_tap(&mut g, GbButton::B);
    assert_eq!(observed(&g)["yes_no"]["dialog"], "Cancel");
    assert_eq!(
        observed(&g)["yes_no"]["yes"],
        false,
        "original Cancel opens on NO"
    );
    chat_tap(&mut g, GbButton::Up);
    assert_eq!(observed(&g)["yes_no"]["yes"], true);
    tap(&mut g, GbButton::A);
    in_exit_fade(&g);
    assert_eq!(
        g.native_mail,
        Some(allocated.clone()),
        "Cancel action23 cannot copy edited words"
    );
    assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert_eq!(g.party[0].mail_id, Some(0));
    assert_eq!(g.bag.count("ORANGE_MAIL"), 0);
    let mut fade_callbacks = 0;
    for _ in 0..512 {
        if g.easy_chat.is_none() {
            break;
        }
        assert_eq!(
            g.native_mail,
            Some(allocated.clone()),
            "bank is unchanged for every callback before actual writer return"
        );
        frame(&mut g);
        fade_callbacks += 1;
    }
    assert!(fade_callbacks > 1);
    assert!(
        g.easy_chat.is_none(),
        "actual fade/dismantle callback returns to parent"
    );
    let mut cancelled = allocated;
    cancelled.0[0].set_item(0); // TakeMailFromMon preserves all remaining32 raw bytes.
    assert_eq!(g.native_mail, Some(cancelled.clone()));
    assert_eq!(g.party[0].mail_id, Some(NO_MAIL));
    assert!(g.party[0].held_item.is_none());
    assert_eq!(g.bag.count("ORANGE_MAIL"), 1);
    // The native Bag parent remains the owner after writer cancellation.
    until(&mut g, 512, bag_ready);
    assert_eq!(g.native_mail, Some(cancelled));
    assert_eq!(g.party[0].hp, 1);
    assert_eq!(g.party[0].moves[0].1, 0);
}
