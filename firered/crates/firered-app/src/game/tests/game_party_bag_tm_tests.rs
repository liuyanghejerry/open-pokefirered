//! Physical Game.update tests for Party -> selecting Bag -> native TM CASE.
//! Expected callback targets/HM rejection come from original tm_case.c
//! Task_SelectedTMHM_GiveParty and item_menu.c GoToTMCase_Give. This exercises
//! the real Game route; it does not certify ARM timing or original pixels.
use super::*;
use crate::battle::MenuState;
use firered_data::native_mail::{NativeMail, NativeMailBank, NO_MAIL};
use serde_json::Value;

fn fixture() -> FireRedGame {
    init_keys();
    let mut game = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
    game.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.text_speed = 2;
    game.button_mode = 1;
    game.teleport(7, 5);
    let dex = firered_data::Pokedex::load();
    for (species, name) in [("CHARMANDER", "LEAD"), ("PIKACHU", "TARGET")] {
        let mut mon = firered_data::Mon::new(&dex, species, 5, &["SCRATCH", "GROWL"]);
        mon.nickname = name.into();
        mon.hp = 1;
        mon.moves[0].1 = 0;
        mon.mail_id = Some(NO_MAIL);
        game.party.push(mon);
    }
    game.party[1].held_item = Some("POTION".into());
    game.bag = firered_data::Bag::default();
    // Deliberately not HM-first before the real native loader sorts this.
    for (name, count) in [("TM03", 1), ("TM01", 2), ("HM03", 1)] {
        assert!(game.bag.add(name, count));
    }
    let mut bank = NativeMailBank::cleared();
    for (index, record) in bank.0.iter_mut().enumerate() {
        *record = NativeMail([0x80 + index as u8; 34]);
        record.set_item(0);
    }
    game.native_mail = Some(bank);
    game
}
fn frame(game: &mut FireRedGame) {
    game.update(&InputState::new());
}
fn tap(game: &mut FireRedGame, button: GbButton) {
    frame(game);
    let mut input = InputState::new();
    input.press(button);
    game.update(&input);
}
fn parent(game: &FireRedGame) -> Value {
    game.debug_server_state()["native_party_bag_parent"].clone()
}
fn tm(game: &FireRedGame) -> Value {
    parent(game)["tm"]["leaf"].clone()
}
fn child(game: &FireRedGame) -> Value {
    game.native_party_item_give
        .as_ref()
        .map_or(Value::Null, |owner| owner.debug())
}
fn wait(game: &mut FireRedGame, label: &str, condition: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..4096 {
        if condition(game) {
            return;
        }
        frame(game);
    }
    panic!(
        "{label}: parent={} child={} menu={:?}",
        parent(game),
        child(game),
        game.menu.as_ref().map(|m| &m.state)
    );
}
fn menu_ready(game: &FireRedGame, state: MenuState) -> bool {
    let p = parent(game);
    (p.is_null() || p["ready"] == true)
        && game.menu.as_ref().is_some_and(|menu| {
            menu.state == state && menu.menu_entry.is_none() && menu.fade_y() == 0
        })
}
fn bag_ready(game: &mut FireRedGame) {
    wait(game, "native selecting Bag ready", |g| {
        parent(g)["tm"].is_null() && menu_ready(g, MenuState::Bag)
    });
}
fn tm_ready(game: &mut FireRedGame) {
    wait(game, "native TM CASE ready", |g| {
        parent(g)["ready"] == true && tm(g)["callback"] == "Run" && tm(g)["task"] == "ListInput"
    });
    assert_eq!(tm(game)["mode"], "GiveParty");
    assert_eq!(parent(game)["party_slot"], 1);
    assert!(game.menu.as_ref().unwrap().party_pick.is_none());
}
fn enter_party_bag(game: &mut FireRedGame) {
    tap(game, GbButton::Start);
    wait(game, "START input", |g| {
        g.menu
            .as_ref()
            .is_some_and(|m| m.state == MenuState::Root && !m.root_locked())
    });
    let pokemon = game
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|label| *label == "POKéMON")
        .unwrap();
    for _ in 0..12 {
        if game.menu.as_ref().unwrap().cursor == pokemon {
            break;
        }
        tap(game, GbButton::Down);
    }
    assert_eq!(game.menu.as_ref().unwrap().cursor, pokemon);
    tap(game, GbButton::A);
    wait(game, "Party first entry", |g| {
        menu_ready(g, MenuState::Party)
    });
    tap(game, GbButton::Down);
    assert_eq!(game.menu.as_ref().unwrap().party_cursor, 1);
    tap(game, GbButton::A);
    wait(game, "mon action popup", |g| {
        menu_ready(g, MenuState::MonMenu)
    });
    let refs = game.party.iter().collect::<Vec<_>>();
    let item = game
        .menu
        .as_ref()
        .unwrap()
        .field_party_actions(&refs)
        .iter()
        .position(|(label, _)| label == "ITEM")
        .unwrap();
    for _ in 0..12 {
        if game.menu.as_ref().unwrap().sub_cursor == item {
            break;
        }
        tap(game, GbButton::Down);
    }
    assert_eq!(game.menu.as_ref().unwrap().sub_cursor, item);
    tap(game, GbButton::A);
    assert!(matches!(
        game.menu.as_ref().unwrap().state,
        MenuState::ItemMenu { row: 0 }
    ));
    tap(game, GbButton::A);
    bag_ready(game);
    assert_eq!(parent(game)["party_slot"], 1);
    assert!(!matches!(
        game.menu.as_ref().unwrap().state,
        MenuState::PartyItem
    ));
}
fn open_tm(game: &mut FireRedGame) {
    bag_ready(game);
    // This fixture has only TM CASE in KEY ITEMS. Native Bag order is
    // ITEMS -> KEY ITEMS -> POKE BALLS (legacy UI indices0/4/1).
    for _ in 0..3 {
        if game.menu.as_ref().unwrap().bag_pocket == 4 {
            break;
        }
        tap(game, GbButton::Right);
        bag_ready(game);
    }
    assert_eq!(game.menu.as_ref().unwrap().bag_pocket, 4);
    assert_eq!(game.menu.as_ref().unwrap().cursor, 0);
    tap(game, GbButton::A);
    tm_ready(game);
}
fn tm_order(game: &FireRedGame) -> Vec<u16> {
    game.bag
        .slots
        .iter()
        .filter(|(name, _)| {
            game.items.get(name).and_then(|i| i.pocket.as_deref()) == Some("TM_CASE")
        })
        .map(|(name, _)| game.items.index_of(name).unwrap() as u16)
        .collect()
}
fn finish_receipt(game: &mut FireRedGame) {
    for _ in 0..4096 {
        if game.native_party_item_give.is_none() {
            return;
        }
        assert!(
            game.menu.as_ref().unwrap().party_pick.is_none(),
            "Party-origin TM never opens a new mon picker"
        );
        match child(game)["message"]["state"].as_str() {
            Some("Wait" | "Clear" | "Scroll") => tap(game, GbButton::A),
            _ => frame(game),
        }
    }
    panic!("native TM receipt did not release: {}", child(game));
}

#[test]
fn native_party_bag_tm_game_hm_refusal_is_a_only_and_cancel_returns_selecting_bag() {
    let mut game = fixture();
    let party = serde_json::to_value(&game.party).unwrap();
    let bank = game.native_mail.clone();
    assert_eq!(tm_order(&game), [291, 289, 341]);
    enter_party_bag(&mut game);
    open_tm(&mut game);
    assert_eq!(tm_order(&game), [341, 289, 291]);
    assert_eq!(tm(&game)["displayed_item"], 341);
    tap(&mut game, GbButton::A);
    wait(&mut game, "native HM refusal printed", |g| {
        tm(g)["task"] == "ErrorPrinter" && tm(g)["printer"]["active"] == false
    });
    tap(&mut game, GbButton::B);
    for _ in 0..12 {
        frame(&mut game);
    }
    assert_eq!(
        tm(&game)["task"],
        "ErrorPrinter",
        "B does not acknowledge original TM error"
    );
    assert_eq!(serde_json::to_value(&game.party).unwrap(), party);
    assert_eq!(game.native_mail, bank);
    tap(&mut game, GbButton::A);
    tm_ready(&mut game);
    assert_eq!(tm(&game)["displayed_item"], 341);
    tap(&mut game, GbButton::B);
    bag_ready(&mut game);
    assert_eq!(parent(&game)["party_slot"], 1);
    assert_eq!(game.menu.as_ref().unwrap().bag_pocket, 4);
    assert!(game.native_party_item_give.is_none());
    assert_eq!(serde_json::to_value(&game.party).unwrap(), party);
    assert_eq!(game.native_mail, bank);
    for (name, count) in [("TM03", 1), ("TM01", 2), ("HM03", 1)] {
        assert_eq!(game.bag.count(name), count);
    }
    // Closing the selecting Bag, not the TM CASE, returns the original mon popup.
    tap(&mut game, GbButton::B);
    wait(&mut game, "same-mon popup after Bag cancel", |g| {
        menu_ready(g, MenuState::MonMenu)
    });
    assert_eq!(game.menu.as_ref().unwrap().party_cursor, 1);
}

#[test]
fn native_party_bag_tm_game_tm_switch_no_yes_targets_same_mon_and_preserves_mail_bank() {
    for accept in [false, true] {
        let mut game = fixture();
        let lead = serde_json::to_value(&game.party[0]).unwrap();
        let party_before = serde_json::to_value(&game.party).unwrap();
        let bank = game.native_mail.clone();
        enter_party_bag(&mut game);
        open_tm(&mut game);
        tap(&mut game, GbButton::Down);
        tm_ready(&mut game);
        assert_eq!(tm(&game)["displayed_item"], 289);
        tap(&mut game, GbButton::A);
        wait(&mut game, "same-mon TM switch paragraph", |g| {
            assert!(
                g.menu.as_ref().unwrap().party_pick.is_none(),
                "selected TM must return directly to original Party mon"
            );
            child(g)["message"]["state"] == "Clear"
        });
        assert_eq!(child(&game)["mon"], 1);
        assert_eq!(serde_json::to_value(&game.party).unwrap(), party_before);
        assert_eq!(game.bag.count("TM01"), 2);
        assert_eq!(game.bag.count("POTION"), 0);
        tap(&mut game, GbButton::A);
        wait(&mut game, "TM native switch YESNO", |g| {
            child(g)["task"] == "SwitchInput" && child(g)["yesno_visible"] == true
        });
        if !accept {
            tap(&mut game, GbButton::Down);
        }
        tap(&mut game, GbButton::A);
        finish_receipt(&mut game);
        wait(&mut game, "Party after TM switch", |g| {
            menu_ready(g, MenuState::Party)
        });
        assert_eq!(game.menu.as_ref().unwrap().party_cursor, 1);
        assert_eq!(
            game.party[1].held_item.as_deref(),
            Some(if accept { "TM01" } else { "POTION" })
        );
        assert_eq!(game.bag.count("TM01"), if accept { 1 } else { 2 });
        assert_eq!(game.bag.count("POTION"), u16::from(accept));
        assert_eq!(game.bag.count("TM03"), 1);
        assert_eq!(game.bag.count("HM03"), 1);
        assert_eq!(game.native_mail, bank);
        assert_eq!(serde_json::to_value(&game.party[0]).unwrap(), lead);
        assert_eq!(game.party[1].hp, 1);
        assert_eq!(game.party[1].moves[0].1, 0);
    }
}
