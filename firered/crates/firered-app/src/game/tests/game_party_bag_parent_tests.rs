//! Actual Game keyboard coverage for the native Party/Bag/Pouch GIVE parent.
//! Expected routes come from original party_menu.c/item_menu.c/berry_pouch.c
//! frozen in drafts/party-loader-next-001, not the new adapter implementation.
//! All mutation is fixture construction before the first Game.update. Every
//! transition, fade, printer ACK and writer action then uses physical inputs.
//! Root owns test registration and Cargo. Icon region comparisons check actual
//! native-screen consistency, not full hardware timing/pixel equivalence.
use super::*;
use crate::battle::{MenuState, StartMenu};
use firered_data::native_mail::{NativeMail, NativeMailBank, NO_MAIL};
use serde_json::Value;

fn fixture(old: Option<&str>, slots: &[(&str, u16)]) -> FireRedGame {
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
    g.button_mode = 1;
    g.dex_seen.clear();
    g.teleport(7, 5);
    let dex = firered_data::Pokedex::load();
    for (species, name) in [("CHARMANDER", "LEAD"), ("PIKACHU", "TARGET")] {
        let mut mon = firered_data::Mon::new(&dex, species, 5, &["SCRATCH", "GROWL"]);
        mon.nickname = name.into();
        mon.hp = 1;
        mon.moves[0].1 = 0;
        mon.mail_id = Some(NO_MAIL);
        g.party.push(mon);
    }
    g.party[1].held_item = old.map(str::to_owned);
    g.bag = firered_data::Bag::default();
    for &(name, count) in slots {
        assert!(g.bag.add(name, count));
    }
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
    for &b in buttons {
        input.press(b);
    }
    g.update(&input);
}
fn frame(g: &mut FireRedGame) {
    keys(g, &[]);
}
fn tap(g: &mut FireRedGame, button: GbButton) {
    frame(g);
    keys(g, &[button]);
}
fn parent(g: &FireRedGame) -> Value {
    g.debug_server_state()["native_party_bag_parent"].clone()
}
fn item(g: &FireRedGame) -> Value {
    g.native_party_item_give
        .as_ref()
        .map_or(Value::Null, |h| h.debug())
}
fn interactive(g: &FireRedGame) -> bool {
    let p = parent(g);
    p.is_null() || p["ready"] == true
}
fn wait(g: &mut FireRedGame, label: &str, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..4096 {
        if predicate(g) {
            return;
        }
        frame(g);
    }
    assert!(
        predicate(g),
        "{label}: parent={} item={} menu={:?}",
        parent(g),
        item(g),
        g.menu.as_ref().map(|m| &m.state)
    );
}
fn menu_ready(g: &FireRedGame, state: MenuState) -> bool {
    interactive(g)
        && g.menu
            .as_ref()
            .is_some_and(|m| m.state == state && m.menu_entry.is_none() && m.fade_y() == 0)
}
fn bag_ready(g: &mut FireRedGame) {
    wait(g, "real Bag ready", |g| {
        let p = parent(g);
        g.pouch.is_none()
            && menu_ready(g, MenuState::Bag)
            && (p.is_null()
                || (p["callback"] == "RunBag"
                    && p["task"] == "BagInput"
                    && p["tm"].is_null()
                    && p["resources"]["pocket_switch"].is_null()))
    });
}

fn bag_icon_pixels(g: &mut FireRedGame) -> Vec<u8> {
    let mut fb = dotzuki_engine::render::FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        dotzuki_engine::render::Rgba::BLACK,
    );
    g.draw(&mut fb);
    let mut pixels = Vec::new();
    // Native item icon is24x24 at (8,124), independent of bag OBJ wobble.
    for y in 124..148 {
        let start = (y * 240 + 8) * 4;
        pixels.extend_from_slice(&fb.data[start..start + 24 * 4]);
    }
    pixels
}

#[test]
fn native_party_bag_parent_game_pocket_switch_twelve_rows_then_first_key_icon_survives_idle() {
    let mut g = fixture(None, &[("ANTIDOTE", 2), ("BERRY_POUCH", 1), ("TM_CASE", 1)]);
    let before = fingerprint(&g);
    party_selecting_bag(&mut g, 1);
    frame(&mut g);
    keys(&mut g, &[GbButton::Right]);
    assert_eq!(parent(&g)["task"], "BagPocketSwitch");
    assert_eq!(parent(&g)["bag_pocket"], 0);
    assert_eq!(parent(&g)["resources"]["visual_pocket"], 1);
    assert_eq!(parent(&g)["resources"]["pocket_switch"]["counter"], 0);
    assert_eq!(parent(&g)["resources"]["queued_bag"]["revealed_rows"], 0);
    assert!(parent(&g)["resources"]["published_bag"]["revealed_rows"].is_null());
    let mut hidden_icon = None;
    for row in 1..=12 {
        let buttons: &[GbButton] = match row {
            3 => &[GbButton::A],
            6 => &[GbButton::B],
            9 => &[GbButton::Down],
            12 => &[GbButton::Select],
            _ => &[],
        };
        keys(&mut g, buttons);
        let p = parent(&g);
        assert_eq!(p["task"], "BagPocketSwitch", "native row callback {row}");
        assert_eq!(p["bag_pocket"], 0, "persistent pocket commits after row12");
        assert_eq!(p["ready"], false);
        assert_eq!(
            p["resources"]["pocket_switch"]["counter"],
            if row == 12 { 32767 } else { row }
        );
        assert_eq!(
            p["resources"]["pocket_switch"]["state"],
            u8::from(row == 12)
        );
        // Real Game.update starts with VBlank, then runs the new main callback.
        // This frame therefore queues rowN while drawing published rowN-1.
        assert_eq!(p["resources"]["queued_bag"]["revealed_rows"], row);
        assert_eq!(p["resources"]["published_bag"]["revealed_rows"], row - 1);
        assert_eq!(p["resources"]["published_bag"]["windows_visible"], false);
        assert_eq!(p["resources"]["win0_v"], 0);
        assert_eq!(p["resources"]["visible_win0_v"], 0);
        assert!(
            g.native_party_item_give.is_none(),
            "A/B/direction during switch cannot give or cancel"
        );
        assert_eq!(fingerprint(&g), before);
        let visible_icon = bag_icon_pixels(&mut g); // Real platform draw; no VB injection.
        if row == 1 {
            hidden_icon = Some(visible_icon);
        }
    }
    frame(&mut g); // Original state1 runs only on the callback after row12.
    assert_eq!(parent(&g)["task"], "BagInput");
    assert_eq!(parent(&g)["bag_pocket"], 1, "state1 commits the CPU pocket");
    assert_eq!(
        parent(&g)["resources"]["queued_bag"]["windows_visible"],
        true
    );
    assert_eq!(
        parent(&g)["resources"]["published_bag"]["revealed_rows"],
        12
    );
    assert_eq!(
        parent(&g)["resources"]["published_bag"]["windows_visible"],
        false
    );
    assert_eq!(
        parent(&g)["ready"],
        false,
        "new list awaits the next real VBlank"
    );
    bag_ready(&mut g);
    assert_eq!(parent(&g)["bag_pocket"], 1);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 4);
    assert_eq!(g.menu.as_ref().unwrap().cursor, 0);
    let first_key_icon = bag_icon_pixels(&mut g);
    assert_ne!(
        first_key_icon,
        hidden_icon.unwrap(),
        "native first-row icon restored without moving cursor"
    );
    for _ in 0..24 {
        frame(&mut g);
    }
    assert_eq!(
        bag_icon_pixels(&mut g),
        first_key_icon,
        "restored icon persists while idle"
    );
    assert_eq!(
        parent(&g)["resources"]["published_bag"]["scroll_arrows"],
        true
    );
    assert_eq!(
        parent(&g)["resources"]["published_bag"]["switch_arrows"],
        true
    );
    tap(&mut g, GbButton::B);
    let mut aperture = Vec::new();
    for _ in 0..4096 {
        let p = parent(&g);
        if p["resources"]["screen"] == "Bag" {
            aperture.push(p["resources"]["visible_win0_v"].as_u64().unwrap());
        }
        if menu_ready(&g, MenuState::MonMenu) {
            break;
        }
        frame(&mut g);
    }
    mon_menu(&mut g, 1);
    assert!(
        aperture.contains(&0) && aperture.contains(&160),
        "ordinary close retains original open0/closed160 WIN0 trace"
    );
    give_from_mon_menu(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 4);
    assert_eq!(
        bag_icon_pixels(&mut g),
        first_key_icon,
        "switch completion matches genuine native KEY reinitialization"
    );
    assert_eq!(fingerprint(&g), before);
}

#[test]
fn native_party_bag_parent_game_pocket_chain_commits_previous_target_and_ignores_early_actions() {
    let mut g = fixture(
        None,
        &[
            ("ANTIDOTE", 2),
            ("POTION", 1),
            ("BERRY_POUCH", 1),
            ("TM_CASE", 1),
            ("POKE_BALL", 1),
        ],
    );
    let before = fingerprint(&g);
    party_selecting_bag(&mut g, 1);
    tap(&mut g, GbButton::Down);
    assert_eq!(g.menu.as_ref().unwrap().cursor, 1);
    frame(&mut g);
    keys(&mut g, &[GbButton::Right]);
    for _ in 0..3 {
        frame(&mut g);
    }
    keys(&mut g, &[GbButton::Right]); // New edge chains ITEMS->KEY into KEY->BALLS.
    let p = parent(&g);
    assert_eq!(p["bag_pocket"], 1);
    assert_eq!(p["resources"]["visual_pocket"], 2);
    assert_eq!(p["resources"]["pocket_switch"]["counter"], 0);
    assert_eq!(p["bag_row"][0], 1);
    keys(&mut g, &[GbButton::A, GbButton::B, GbButton::Down]);
    assert_eq!(parent(&g)["resources"]["pocket_switch"]["counter"], 1);
    assert!(g.native_party_item_give.is_none());
    keys(&mut g, &[GbButton::Left]);
    assert_eq!(parent(&g)["bag_pocket"], 2);
    assert_eq!(parent(&g)["resources"]["visual_pocket"], 1);
    assert_eq!(parent(&g)["resources"]["pocket_switch"]["counter"], 0);
    frame(&mut g);
    keys(&mut g, &[GbButton::Left]);
    assert_eq!(parent(&g)["bag_pocket"], 1);
    assert_eq!(parent(&g)["resources"]["visual_pocket"], 0);
    frame(&mut g);
    keys(&mut g, &[GbButton::Left, GbButton::Right, GbButton::A]);
    assert_eq!(
        parent(&g)["bag_pocket"],
        1,
        "blocked LEFT at target0 also suppresses RIGHT"
    );
    assert_eq!(parent(&g)["resources"]["visual_pocket"], 0);
    assert_eq!(parent(&g)["resources"]["pocket_switch"]["counter"], 2);
    bag_ready(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 0);
    assert_eq!(
        g.menu.as_ref().unwrap().cursor,
        1,
        "source list position survived each chain without entering an intermediate list"
    );
    assert_eq!(fingerprint(&g), before);
}

#[test]
fn native_party_bag_parent_game_pocket_mode1_held_r_is_not_a_fresh_chain_and_l_wins_combined() {
    let mut g = fixture(
        None,
        &[("ANTIDOTE", 1), ("BERRY_POUCH", 1), ("POKE_BALL", 1)],
    );
    let before = fingerprint(&g);
    party_selecting_bag(&mut g, 1);
    frame(&mut g);
    for _ in 0..24 {
        keys(&mut g, &[GbButton::R]);
    }
    bag_ready(&mut g);
    assert_eq!(
        g.menu.as_ref().unwrap().bag_pocket,
        4,
        "held R does not chain into BALLS without a fresh edge"
    );
    frame(&mut g);
    keys(&mut g, &[GbButton::L, GbButton::R]);
    assert_eq!(
        parent(&g)["resources"]["visual_pocket"],
        0,
        "original GetLRKeysPressed gives L priority"
    );
    bag_ready(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 0);
    assert_eq!(fingerprint(&g), before);
}
fn party_ready(g: &mut FireRedGame) {
    wait(g, "real Party ready", |g| menu_ready(g, MenuState::Party));
}
fn party_picker_ready(g: &mut FireRedGame) {
    // GIVE can project Party while the original Bag/Pouch is still closing.
    // Wait for the actual parent loader and ChooseMon input task to install
    // the picker before sending a selection or cancellation key.
    wait(g, "real parent Party picker ready", |g| {
        !parent(g).is_null()
            && menu_ready(g, MenuState::Party)
            && g.pouch.is_none()
            && g.menu.as_ref().is_some_and(|m| m.party_pick.is_some())
    });
}
fn mon_menu(g: &mut FireRedGame, slot: usize) {
    wait(g, "original mon action window", |g| {
        menu_ready(g, MenuState::MonMenu)
    });
    let m = g.menu.as_ref().unwrap();
    assert_eq!(m.party_cursor, slot);
    assert_eq!(m.sub_cursor, 0);
}
fn pouch_ready(g: &mut FireRedGame) {
    wait(g, "real Pouch ready", |g| {
        // START Bag retains its outer callback while the Pouch owns input.
        // Its parked Bag task is not the active child's readiness signal.
        (interactive(g) || g.native_field_bag_yields())
            && g.pouch.as_ref().is_some_and(|p| p.stage_name() == "list")
    });
}
fn start(g: &mut FireRedGame, label: &str) {
    tap(g, GbButton::Start);
    wait(g, "START unlocked", |g| {
        g.menu
            .as_ref()
            .is_some_and(|m| matches!(m.state, MenuState::Root) && !m.root_locked())
    });
    let row = g
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|s| *s == label)
        .unwrap();
    for _ in 0..12 {
        if g.menu.as_ref().unwrap().cursor == row {
            break;
        }
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, row);
    tap(g, GbButton::A);
}
fn choose_action(g: &mut FireRedGame, label: &str) {
    let refs = g.party.iter().collect::<Vec<_>>();
    let row = g
        .menu
        .as_ref()
        .unwrap()
        .field_party_actions(&refs)
        .iter()
        .position(|(s, _)| s == label)
        .unwrap();
    for _ in 0..12 {
        if g.menu.as_ref().unwrap().sub_cursor == row {
            break;
        }
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().sub_cursor, row);
    tap(g, GbButton::A);
}
fn give_from_mon_menu(g: &mut FireRedGame) {
    choose_action(g, "ITEM");
    assert!(matches!(
        g.menu.as_ref().unwrap().state,
        MenuState::ItemMenu { row: 0 }
    ));
    tap(g, GbButton::A);
    wait(g, "Party close -> selecting Bag", |g| {
        assert!(
            !matches!(
                g.menu.as_ref().map(|m| &m.state),
                Some(MenuState::PartyItem)
            ),
            "obsolete inline PartyItem panel was entered"
        );
        !parent(g).is_null() && menu_ready(g, MenuState::Bag)
    });
}
fn party_selecting_bag(g: &mut FireRedGame, slot: usize) {
    start(g, "POKéMON");
    party_ready(g);
    for _ in 0..slot {
        tap(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, slot);
    tap(g, GbButton::A);
    mon_menu(g, slot);
    give_from_mon_menu(g);
}
fn pocket(g: &mut FireRedGame, wanted: usize) {
    bag_ready(g);
    for _ in 0..8 {
        let current = g.menu.as_ref().unwrap().bag_pocket;
        if current == wanted {
            return;
        }
        let (from, to) = if parent(g).is_null() {
            (current, wanted)
        } else {
            let native = [0, 4, 1];
            (
                native.iter().position(|p| *p == current).unwrap(),
                native.iter().position(|p| *p == wanted).unwrap(),
            )
        };
        tap(
            g,
            if from < to {
                GbButton::Right
            } else {
                GbButton::Left
            },
        );
        bag_ready(g);
    }
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, wanted);
}
fn bag_select(g: &mut FireRedGame, name: &str) {
    bag_ready(g);
    let wanted = StartMenu::pocket_of(&g.items, name);
    pocket(g, wanted);
    let row = StartMenu::pocket_items(&g.bag, &g.items, wanted)
        .iter()
        .position(|(n, _)| n == name)
        .unwrap();
    for _ in 0..40 {
        let cursor = g.menu.as_ref().unwrap().cursor;
        if cursor == row {
            break;
        }
        tap(
            g,
            if cursor < row {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, row);
    tap(g, GbButton::A);
}
fn normal_bag_picker(g: &mut FireRedGame, name: &str) {
    start(g, "BAG");
    bag_select(g, name);
    tap(g, GbButton::Down);
    tap(g, GbButton::A);
    party_picker_ready(g);
    assert!(g.menu.as_ref().unwrap().party_pick.is_some());
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 0);
}
fn normal_pouch(g: &mut FireRedGame) {
    start(g, "BAG");
    bag_select(g, "BERRY_POUCH");
    tap(g, GbButton::A);
    pouch_ready(g);
}
fn pouch_select(g: &mut FireRedGame, name: &str) {
    pouch_ready(g);
    let row = PouchMenu::rows(&g.bag, &g.items)
        .iter()
        .position(|(n, _)| n == name)
        .unwrap();
    for _ in 0..50 {
        let current = g.pouch.as_ref().unwrap().cursor;
        if current == row {
            break;
        }
        tap(
            g,
            if current < row {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    assert_eq!(g.pouch.as_ref().unwrap().cursor, row);
    tap(g, GbButton::A);
}
fn pouch_picker(g: &mut FireRedGame, name: &str) {
    pouch_select(g, name); // Normal Pouch opens its context menu.
    assert_eq!(g.pouch.as_ref().unwrap().stage_name(), "menu");
    tap(g, GbButton::Down);
    tap(g, GbButton::A);
    party_picker_ready(g);
    assert!(g.pouch.is_none());
    assert!(g.menu.as_ref().unwrap().party_pick.is_some());
}
fn fingerprint(g: &FireRedGame) -> (Option<NativeMailBank>, Value, Value) {
    (
        g.native_mail.clone(),
        serde_json::to_value(&g.party).unwrap(),
        serde_json::to_value(&g.bag).unwrap(),
    )
}
fn question(g: &mut FireRedGame) {
    wait(g, "native switch paragraph FB", |g| {
        item(g)["message"]["state"] == "Clear"
    });
    let offset = item(g)["message"]["offset"].clone();
    for _ in 0..12 {
        frame(g);
        assert_eq!(item(g)["message"]["offset"], offset);
    }
    tap(g, GbButton::A); // One fresh physical paragraph ACK.
    wait(g, "native switch YESNO ready", |g| {
        item(g)["task"] == "SwitchInput" && item(g)["yesno_visible"] == true
    });
    assert_eq!(item(g)["cursor"], 0);
}
fn receipt(g: &mut FireRedGame) {
    // ACK only the actual native printer's input-wait states. Never inject a
    // callback completion or send blind A once the child releases ownership.
    for _ in 0..4096 {
        if g.native_party_item_give.is_none() {
            return;
        }
        match item(g)["message"]["state"].as_str() {
            Some("Wait" | "Clear" | "Scroll") => tap(g, GbButton::A),
            _ => frame(g),
        }
    }
    panic!("native item receipt did not release: {}", item(g));
}
fn writer_ready(g: &mut FireRedGame) {
    wait(g, "native writer init/fade ready", |g| {
        g.easy_chat.as_ref().is_some_and(|w| {
            w.screen.ready_for_input()
                && w.screen.debug_snapshot()["graphics"]["fade"]["active"] != true
        })
    });
}
fn writer_tap(g: &mut FireRedGame, b: GbButton) {
    writer_ready(g);
    tap(g, b);
    writer_ready(g);
}

#[test]
fn native_party_bag_parent_game_cancel_uses_real_three_pockets_and_keeps_mon_and_last_pocket() {
    let mut g = fixture(
        Some("POTION"),
        &[("ANTIDOTE", 2), ("BERRY_POUCH", 1), ("POKE_BALL", 1)],
    );
    let before = fingerprint(&g);
    party_selecting_bag(&mut g, 1);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 0);
    for (button, expected) in [
        (GbButton::Right, 4),
        (GbButton::Right, 1),
        (GbButton::Right, 1),
        (GbButton::Left, 4),
        (GbButton::Left, 0),
        (GbButton::Left, 0),
        (GbButton::Right, 4),
    ] {
        tap(&mut g, button);
        bag_ready(&mut g);
        assert_eq!(
            g.menu.as_ref().unwrap().bag_pocket,
            expected,
            "native ITEMS/KEY_ITEMS/POKE_BALLS do not wrap at endpoints"
        );
    }
    tap(&mut g, GbButton::B);
    mon_menu(&mut g, 1);
    assert_eq!(fingerprint(&g), before);
    give_from_mon_menu(&mut g);
    assert_eq!(
        g.menu.as_ref().unwrap().bag_pocket,
        4,
        "OPEN_BAG_LAST preserves selected pocket"
    );
    tap(&mut g, GbButton::B);
    mon_menu(&mut g, 1);
    assert_eq!(fingerprint(&g), before);
}

#[test]
fn native_party_bag_parent_game_party_direct_ordinary_item_targets_original_mon_and_stays_party() {
    let mut g = fixture(None, &[("ANTIDOTE", 1)]);
    let lead = g.party[0].clone();
    let bank = g.native_mail.clone();
    party_selecting_bag(&mut g, 1);
    bag_select(&mut g, "ANTIDOTE");
    wait(&mut g, "original same-mon GiveHoldItem", |g| {
        !item(g).is_null()
    });
    assert_eq!(item(&g)["mon"], 1);
    assert_eq!(item(&g)["yesno_pending"], false);
    assert!(
        g.menu.as_ref().unwrap().party_pick.is_none(),
        "no extra give picker in PARTY Bag mode"
    );
    assert_eq!(g.party[1].held_item.as_deref(), Some("ANTIDOTE"));
    assert_eq!(g.bag.count("ANTIDOTE"), 0);
    assert_eq!(g.native_mail, bank);
    receipt(&mut g);
    party_ready(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
    assert_eq!(
        serde_json::to_value(&g.party[0]).unwrap(),
        serde_json::to_value(&lead).unwrap()
    );
    assert_eq!(g.party[1].hp, 1);
    assert_eq!(g.party[1].moves[0].1, 0);
}

#[test]
fn native_party_bag_parent_game_party_switch_no_then_yes_returns_party_and_preserves_raw_bank() {
    for yes in [false, true] {
        let mut g = fixture(Some("POTION"), &[("ANTIDOTE", 1)]);
        let before = fingerprint(&g);
        party_selecting_bag(&mut g, 1);
        bag_select(&mut g, "ANTIDOTE");
        question(&mut g);
        assert_eq!(fingerprint(&g), before);
        if !yes {
            tap(&mut g, GbButton::Down);
        }
        tap(&mut g, GbButton::A);
        receipt(&mut g);
        party_ready(&mut g);
        assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
        if yes {
            assert_eq!(g.party[1].held_item.as_deref(), Some("ANTIDOTE"));
            assert_eq!(g.bag.count("POTION"), 1);
            assert_eq!(g.bag.count("ANTIDOTE"), 0);
            assert_eq!(g.native_mail, before.0);
        } else {
            assert_eq!(fingerprint(&g), before);
        }
    }
}

#[test]
fn native_party_bag_parent_game_normal_bag_picker_uses_native_egg_start_combined_lr_repeat_cancel()
{
    let mut g = fixture(None, &[("ANTIDOTE", 1)]);
    g.party[0].is_egg = true; // Fixture only, before first update.
    let before = fingerprint(&g);
    normal_bag_picker(&mut g, "ANTIDOTE");
    tap(&mut g, GbButton::A); // EGG refuses selection.
    assert!(g.native_party_item_give.is_none());
    assert!(g.menu.as_ref().unwrap().party_pick.is_some());
    frame(&mut g);
    keys(&mut g, &[GbButton::Start, GbButton::Down]);
    assert_eq!(
        g.menu.as_ref().unwrap().party_cursor,
        0,
        "START is ignored even with a movement key"
    );
    assert!(g.menu.as_ref().unwrap().party_pick.is_some());
    tap(&mut g, GbButton::Right);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
    frame(&mut g);
    keys(&mut g, &[GbButton::A, GbButton::B]);
    assert!(
        g.native_party_item_give.is_none(),
        "A|B on a non-Egg cannot choose or cancel"
    );
    assert!(g.menu.as_ref().unwrap().party_pick.is_some());
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
    tap(&mut g, GbButton::Left);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 0);
    tap(&mut g, GbButton::L);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 7);
    tap(&mut g, GbButton::R);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 0);
    frame(&mut g);
    let mut held_slots = std::collections::BTreeSet::new();
    for _ in 0..55 {
        keys(&mut g, &[GbButton::Down]);
        held_slots.insert(g.menu.as_ref().unwrap().party_cursor);
    }
    assert!(
        held_slots.len() > 1,
        "held physical direction must repeat through native global ReadKeys"
    );
    for _ in 0..8 {
        if g.menu.as_ref().unwrap().party_cursor == 0 {
            break;
        }
        tap(&mut g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 0);
    tap(&mut g, GbButton::Up);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 7);
    tap(&mut g, GbButton::A);
    bag_ready(&mut g);
    assert_eq!(
        g.native_party_bag_memory.party.slot, 7,
        "original HandleChooseMonCancel persists SLOT_CANCEL through the saved Bag callback"
    );
    assert_eq!(fingerprint(&g), before);
}

#[test]
fn native_party_bag_parent_game_normal_pouch_cancel_then_switch_receipt_stays_on_party_and_returns_pouch(
) {
    let mut g = fixture(Some("POTION"), &[("BERRY_POUCH", 1), ("ORAN_BERRY", 2)]);
    let before = fingerprint(&g);
    normal_pouch(&mut g);
    pouch_picker(&mut g, "ORAN_BERRY");
    tap(&mut g, GbButton::B);
    pouch_ready(&mut g);
    assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
    assert_eq!(fingerprint(&g), before);
    pouch_picker(&mut g, "ORAN_BERRY");
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    question(&mut g);
    tap(&mut g, GbButton::Down); // NO must return to the original Pouch too.
    tap(&mut g, GbButton::A);
    receipt(&mut g);
    pouch_ready(&mut g);
    assert_eq!(fingerprint(&g), before);
    pouch_picker(&mut g, "ORAN_BERRY");
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    question(&mut g);
    tap(&mut g, GbButton::A);
    wait(&mut g, "native Pouch give result FC09", |g| {
        item(g)["message"]["state"] == "Wait"
    });
    assert!(
        g.pouch.is_none(),
        "receipt belongs to Party, never a Pouch notice"
    );
    assert_eq!(g.menu.as_ref().unwrap().state, MenuState::Party);
    assert_eq!(g.party[1].held_item.as_deref(), Some("ORAN_BERRY"));
    assert_eq!(g.bag.count("ORAN_BERRY"), 1);
    assert_eq!(g.bag.count("POTION"), 1);
    receipt(&mut g);
    pouch_ready(&mut g);
    assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
    assert_eq!(g.pouch.as_ref().unwrap().notice_text(), None);
    assert_eq!(g.native_mail, before.0);
}

#[test]
fn native_party_bag_parent_game_party_pouch_cancel_returns_selecting_bag_and_direct_choice_keeps_mon(
) {
    let mut g = fixture(
        None,
        &[("ANTIDOTE", 1), ("BERRY_POUCH", 1), ("ORAN_BERRY", 1)],
    );
    let before = fingerprint(&g);
    party_selecting_bag(&mut g, 1);
    bag_select(&mut g, "BERRY_POUCH");
    pouch_ready(&mut g);
    tap(&mut g, GbButton::B);
    bag_ready(&mut g);
    assert_eq!(fingerprint(&g), before);
    assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 4);
    bag_select(&mut g, "BERRY_POUCH");
    pouch_ready(&mut g);
    pouch_select(&mut g, "ORAN_BERRY");
    wait(
        &mut g,
        "FROMPARTYGIVE directly invokes same-mon child",
        |g| !item(g).is_null(),
    );
    assert_eq!(item(&g)["mon"], 1);
    assert!(g.pouch.is_none());
    assert!(g.menu.as_ref().unwrap().party_pick.is_none());
    assert_eq!(g.party[1].held_item.as_deref(), Some("ORAN_BERRY"));
    assert_eq!(g.party[0].held_item, None);
    assert_eq!(g.bag.count("ORAN_BERRY"), 0);
    receipt(&mut g);
    party_ready(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
    assert_eq!(g.native_mail, before.0);
}

#[test]
fn native_party_bag_parent_game_existing_mail_refusal_keeps_raw_record_and_returns_origin_bag() {
    let mut g = fixture(Some("ORANGE_MAIL"), &[("ANTIDOTE", 1)]);
    g.party[1].mail_id = Some(2);
    let record = &mut g.native_mail.as_mut().unwrap().0[2];
    record.set_item(121);
    record.set_words([
        0x040e, 0xffff, 0x245e, 0x142f, 533, 0xfffe, 0xffff, 533, 0xffff,
    ]);
    let before = fingerprint(&g);
    normal_bag_picker(&mut g, "ANTIDOTE");
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    wait(&mut g, "native remove-mail refusal", |g| !item(g).is_null());
    assert_eq!(item(&g)["mon"], 1);
    assert_eq!(item(&g)["yesno_pending"], false);
    wait(&mut g, "remove-mail receipt FC09", |g| {
        item(g)["message"]["state"] == "Wait"
    });
    assert_eq!(fingerprint(&g), before);
    receipt(&mut g);
    bag_ready(&mut g);
    assert_eq!(fingerprint(&g), before);
}

#[test]
fn native_party_bag_parent_game_empty_held_mail_enters_writer_directly_and_cancel_returns_paper() {
    let mut g = fixture(None, &[("ORANGE_MAIL", 1)]);
    let old = g.native_mail.clone().unwrap();
    let lead = serde_json::to_value(&g.party[0]).unwrap();
    party_selecting_bag(&mut g, 1);
    bag_select(&mut g, "ORANGE_MAIL");
    for _ in 0..4096 {
        if g.easy_chat.is_some() {
            break;
        }
        assert!(
            g.native_party_item_give.is_none(),
            "empty-held Mail must not insert child WriteAfterText/Party reload"
        );
        assert!(
            !matches!(g.menu.as_ref().map(|m| &m.state), Some(MenuState::Party)),
            "CB2_GiveHoldItem directly calls writer from Bag black"
        );
        frame(&mut g);
    }
    writer_ready(&mut g);
    assert_eq!(g.easy_chat.as_ref().unwrap().mon, 1);
    assert!(!g.easy_chat.as_ref().unwrap().from_bag);
    assert_eq!(g.party[1].mail_id, Some(0));
    assert_eq!(g.party[1].held_item.as_deref(), Some("ORANGE_MAIL"));
    assert_eq!(g.bag.count("ORANGE_MAIL"), 0);
    let allocated = g.native_mail.clone().unwrap();
    assert_eq!(&allocated.0[1..], &old.0[1..]);
    assert_eq!(allocated.0[0].words(), [0xffff; 9]);
    assert_eq!(allocated.0[0].trainer_id(), &[0x78, 0x56, 0x34, 0x12]);
    assert_eq!(allocated.0[0].item(), 121);
    // Enter an actual word before Cancel; the allFFFF empty-template Cancel
    // has its own original behavior and is not bypassed with a wrote flag.
    writer_tap(&mut g, GbButton::A);
    writer_tap(&mut g, GbButton::A);
    writer_tap(&mut g, GbButton::A);
    assert_eq!(
        g.easy_chat.as_ref().unwrap().screen.edited_native_words()[0],
        0x0215
    );
    writer_tap(&mut g, GbButton::B);
    assert_eq!(
        g.easy_chat.as_ref().unwrap().screen.debug_snapshot()["yes_no"]["yes"],
        false
    );
    writer_tap(&mut g, GbButton::Up);
    tap(&mut g, GbButton::A);
    wait(&mut g, "writer saved return callback", |g| {
        g.easy_chat.is_none()
    });
    receipt(&mut g);
    mon_menu(&mut g, 1); // Original cancelled Party writer rebuilds the mon action window.
    assert_eq!(g.party[1].held_item, None);
    assert_eq!(g.party[1].mail_id, Some(NO_MAIL));
    assert_eq!(g.bag.count("ORANGE_MAIL"), 1);
    let mut cancelled = allocated;
    cancelled.0[0].set_item(0);
    assert_eq!(
        g.native_mail,
        Some(cancelled),
        "native TakeMail clears item only; allocated32B remain, unrelated15records exact"
    );
    assert_eq!(serde_json::to_value(&g.party[0]).unwrap(), lead);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1);
}

fn native_pouch_split(g: &FireRedGame) -> (u64, u64) {
    let d = g.debug_server_state();
    (
        d["pouch"]["scroll"]
            .as_u64()
            .expect("actual native Pouch scroll observation"),
        d["pouch"]["row"]
            .as_u64()
            .expect("actual native Pouch row observation"),
    )
}
fn original_pouch_return(count: u64, before: (u64, u64)) -> (u64, u64) {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../../../../../assets/recreation-mailbox/drafts/party-loader-game-tests-001/pouch-position-vectors.json"))
    .unwrap();
    let r = rows
        .iter()
        .find(|r| r["count"] == count && r["scroll_in"] == before.0 && r["row_in"] == before.1)
        .expect("observed valid native initial split must have an independent original-C vector");
    (r["scroll"].as_u64().unwrap(), r["row"].as_u64().unwrap())
}

#[test]
fn native_party_bag_parent_game_pouch_last_berry_reopens_with_original_split_scroll_sanitizer() {
    let mut g = fixture(
        None,
        &[
            ("BERRY_POUCH", 1),
            ("CHERI_BERRY", 1),
            ("CHESTO_BERRY", 1),
            ("PECHA_BERRY", 1),
            ("RAWST_BERRY", 1),
            ("ASPEAR_BERRY", 1),
            ("LEPPA_BERRY", 1),
            ("ORAN_BERRY", 1),
            ("PERSIM_BERRY", 1),
            ("LUM_BERRY", 1),
            ("SITRUS_BERRY", 1),
        ],
    );
    let before = fingerprint(&g);
    normal_pouch(&mut g);
    pouch_select(&mut g, "SITRUS_BERRY");
    let initial = native_pouch_split(&g);
    assert_eq!(
        initial.0 + initial.1,
        9,
        "physical native list selected last of ten berries"
    );
    assert!(
        initial.0 <= 4 && initial.1 < 7,
        "native total11/max7 valid window, not an invented absolute cursor adapter"
    );
    assert_eq!(original_pouch_return(10, initial), initial);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    party_picker_ready(&mut g);
    tap(&mut g, GbButton::B);
    pouch_ready(&mut g);
    assert_eq!(native_pouch_split(&g), initial);
    assert_eq!(g.pouch.as_ref().unwrap().cursor, 9);
    assert_eq!(fingerprint(&g), before);
    pouch_picker(&mut g, "SITRUS_BERRY");
    tap(&mut g, GbButton::A);
    wait(&mut g, "last-berry native given receipt", |g| {
        item(g)["message"]["state"] == "Wait"
    });
    assert!(g.pouch.is_none());
    assert_eq!(g.party[0].held_item.as_deref(), Some("SITRUS_BERRY"));
    assert_eq!(g.bag.count("SITRUS_BERRY"), 0);
    receipt(&mut g);
    pouch_ready(&mut g);
    let expected = original_pouch_return(9, initial);
    assert_eq!(native_pouch_split(&g), expected);
    assert_eq!(
        g.pouch.as_ref().unwrap().cursor as u64,
        expected.0 + expected.1
    );
    assert_eq!(PouchMenu::rows(&g.bag, &g.items).len(), 9);
    assert_eq!(g.native_mail, before.0);
    for name in [
        "CHERI_BERRY",
        "CHESTO_BERRY",
        "PECHA_BERRY",
        "RAWST_BERRY",
        "ASPEAR_BERRY",
        "LEPPA_BERRY",
        "ORAN_BERRY",
        "PERSIM_BERRY",
        "LUM_BERRY",
    ] {
        assert_eq!(g.bag.count(name), 1);
    }
}
