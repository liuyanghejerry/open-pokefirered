fn flute_bag_phase(g: &FireRedGame) -> serde_json::Value {
    field_bag_state(g)["field_bag"]["flute_task"].clone()
}
fn flute_bag_printer(g: &FireRedGame) -> serde_json::Value {
    field_bag_state(g)["resources"]["printer"].clone()
}
fn flute_fixture() -> FireRedGame {
    let mut g = field_bag_fixture();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    assert!(g.bag.add("POKE_FLUTE", 1));
    g
}
fn flute_bag_use(g: &mut FireRedGame) {
    field_bag_root(g); field_bag_select(g, "POKE_FLUTE"); field_bag_choice(g, "USE");
}
fn flute_bag_finish(g: &mut FireRedGame) {
    for _ in 0..4096 {
        if flute_bag_phase(g).is_null() && field_bag_state(g)["task"] == "BagInput" { return; }
        if flute_bag_printer(g)["waiting_new_ab"] == true { press(g, GbButton::B); }
        else { g.update(&InputState::new()); }
    }
    panic!("flute Bag did not return: {}", field_bag_state(g));
}

#[test]
fn poke_flute_bag_wakes_before_text_waits_whole_fanfare_and_b_returns_to_list() {
    let mut g = flute_fixture();
    g.party = (0..6).map(|_| Mon::new(&g.pokedex, "VOLTORB", 15, &["TACKLE"])).collect();
    use firered_data::StatusCondition::{Sleep, Poison, Burn};
    for (mon, status) in g.party.iter_mut().zip([Sleep(2), Poison, Sleep(4), Sleep(7), Sleep(0), Burn]) {
        mon.status = Some(status); mon.friendship = 71; mon.moves[0].1 = 3;
    }
    g.party[2].hp = 0; g.party[3].is_egg = true;
    let mut expected = g.party.clone();
    for i in [0,2,3] { expected[i].status = None; }
    let bag = g.bag.slots.clone();
    flute_bag_use(&mut g);
    assert_eq!(g.party, expected, "field Awakening does not check HP, egg or Soundproof");
    assert_eq!(flute_bag_phase(&g), "Played");
    assert_eq!(flute_bag_printer(&g)["raw"], serde_json::json!(poke_flute::Message::Played.raw()));
    let event = firered_data::quest_log::UsedItem { item:g.items.index_of("POKE_FLUTE").unwrap() as u16,species:0xffff,param:0xffff };
    assert_eq!(field_bag_used_item_events(&g), vec![event]);
    tm_field_wait(&mut g, "Poke Flute music begins", |g| flute_bag_phase(g) == "Fanfare");
    for i in 0..450 {
        let mut input = InputState::new();
        if i % 17 == 0 { input.press(GbButton::B); input.press(GbButton::Down); input.press(GbButton::Start); }
        g.update(&input); assert_eq!(flute_bag_phase(&g), "Fanfare", "poll {i}");
    }
    g.update(&InputState::new()); assert_eq!(flute_bag_phase(&g), "Final");
    assert_eq!(flute_bag_printer(&g)["raw"], serde_json::json!(poke_flute::Message::Awakened.raw()));
    tm_field_wait(&mut g, "Poke Flute final pause", |g| flute_bag_printer(g)["state"] == "Wait");
    press(&mut g, GbButton::B); field_bag_ready(&mut g);
    assert!(flute_bag_phase(&g).is_null()); assert_eq!(g.party, expected); assert_eq!(g.bag.slots, bag);
    assert_eq!(field_bag_state(&g)["bag_pocket"], 1); assert_eq!(field_bag_used_item_events(&g), vec![event]);
    assert!(g.poke_flute.is_none());
}

#[test]
fn poke_flute_no_sleep_and_empty_party_keep_bag_and_use_catchy_pages_without_music() {
    for empty in [false, true] {
        let mut g = flute_fixture(); if empty { g.party.clear(); }
        let before = g.party.clone(); let bag = g.bag.slots.clone();
        flute_bag_use(&mut g);
        assert_eq!(flute_bag_phase(&g), "Final");
        assert_eq!(flute_bag_printer(&g)["raw"], serde_json::json!(poke_flute::Message::Catchy.raw()));
        assert!(field_bag_used_item_events(&g).is_empty());
        flute_bag_finish(&mut g); field_bag_ready(&mut g);
        assert_eq!(g.party, before); assert_eq!(g.bag.slots, bag); assert!(field_bag_used_item_events(&g).is_empty());
    }
}

#[test]
fn poke_flute_registered_select_uses_field_window_and_unlocks_without_start_menu() {
    let mut g = flute_fixture(); g.registered_item = Some("POKE_FLUTE".into());
    g.party[0].status = Some(firered_data::StatusCondition::Sleep(3));
    let mut expected = g.party.clone(); expected[0].status = None;
    let bag = g.bag.slots.clone(); let pos = g.actor.tile();
    field082_tap(&mut g, GbButton::Select);
    assert_eq!(g.party, expected); assert!(g.poke_flute.is_some()); assert!(g.field_controls_locked());
    for key in [GbButton::B,GbButton::Down,GbButton::Start] { field082_tap(&mut g, key); }
    assert_eq!(g.actor.tile(), pos); assert!(g.menu.is_none());
    let text = field082_finish(&mut g, "registered Poke Flute").join(" ");
    assert!(text.contains("awakened sleeping"), "{text}");
    assert!(g.poke_flute.is_none()); assert!(!g.field_controls_locked()); assert!(g.menu.is_none());
    assert_eq!(g.party, expected); assert_eq!(g.bag.slots, bag);
    field082_tap(&mut g, GbButton::Select);
    let text = field082_finish(&mut g, "registered no sleepers").join(" ");
    assert!(text.contains("catchy tune"), "{text}");
    assert_eq!(field_bag_used_item_events(&g).len(), 1); assert_eq!(g.bag.slots, bag);
}
