fn vs_field_fixture() -> FireRedGame {
    let mut g = game_on("PalletTown", 3, 3);
    g.text_speed = 2;
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    assert!(g.bag.add("VS_SEEKER", 1));
    g
}
fn vs_finish(g: &mut FireRedGame) -> String {
    let mut texts = Vec::new();
    for _ in 0..4000 {
        if let Some(text) = field082_text_now(g) {
            if !texts.contains(&text) { texts.push(text); }
        }
        if g.vs_seeker_task.is_none() && !g.field_controls_locked() {
            return texts.join(" ");
        }
        field082_text_step(g);
    }
    panic!("VS Seeker callback did not retire: task={:?} state={}", g.vs_seeker_task, g.debug_server_state());
}
#[test]
fn vs_seeker_bag_returns_to_field_before_battery_or_range_check() {
    for (charge, label, value) in [(37, "Battery", "63"), (100, "NoRange", "")] {
        let mut g = vs_field_fixture();
        g.vs_seeker_steps = charge;
        let party = g.party.clone();
        let bag = g.bag.slots.clone();
        let pos = g.actor.tile();
        field_bag_root(&mut g);
        field_bag_select(&mut g, "VS_SEEKER");
        field_bag_choice(&mut g, "USE");
        assert!(
            g.vs_seeker_task.is_none(),
            "Bag owns the fade and field reconstruction first"
        );
        tm_field_wait(&mut g, "VS Seeker field refusal", |g| {
            g.vs_seeker_task.is_some()
        });
        assert!(field_bag_state(&g).is_null());
        assert!(g.menu.is_none());
        assert_eq!(g.vs_seeker_steps, charge);
        assert_eq!(
            g.native_field_message.debug()["printer"]["raw"],
            serde_json::json!(vs_seeker::text(label, value))
        );
        assert!(field_bag_used_item_events(&g).is_empty());
        let text = vs_finish(&mut g);
        assert!(
            text.contains(if charge == 37 { "63" } else { "within range" }),
            "{text}"
        );
        assert_eq!(g.actor.tile(), pos);
        assert_eq!(g.party, party);
        assert_eq!(g.bag.slots, bag);
        assert_eq!(g.vs_seeker_steps, charge);
        assert!(g.menu.is_none());
        assert!(!g.field_controls_locked());
    }
}
#[test]
fn vs_seeker_forbidden_maps_keep_bag_and_use_original_oak_font_and_return() {
    for map in [
        "PalletTown_PlayersHouse_1F",
        "ViridianForest",
        "MtEmber_Exterior",
        "ThreeIsland_BerryForest",
        "SixIsland_PatternBush",
    ] {
        let mut g = game_on(map, 3, 3);
        g.bag.add("VS_SEEKER", 1);
        g.vs_seeker_steps = 100;
        field_bag_root(&mut g);
        field_bag_select(&mut g, "VS_SEEKER");
        field_bag_choice(&mut g, "USE");
        assert!(g.vs_seeker_task.is_none());
        assert_eq!(
            field_bag_state(&g)["resources"]["printer"]["raw"],
            serde_json::json!(vs_seeker::text("Oak", &g.player_name))
        );
        assert_eq!(field_bag_state(&g)["resources"]["printer"]["glyph_font"], 4);
        for _ in 0..2000 {
            let state = field_bag_state(&g);
            if state["task"] == "BagInput" {
                break;
            }
            if state["resources"]["printer"]["waiting_new_ab"] == true {
                press(&mut g, GbButton::B);
            } else {
                g.update(&InputState::new());
            }
        }
        field_bag_ready(&mut g);
        assert_eq!(g.map.name(), map);
        assert_eq!(g.vs_seeker_steps, 100);
        assert!(field_bag_used_item_events(&g).is_empty());
    }
}
#[test]
fn vs_seeker_registered_empty_party_uses_field_printer_and_releases_controls() {
    for map in ["PalletTown", "PalletTown_PlayersHouse_1F"] {
        let mut g = game_on(map, 3, 3);
        g.party.clear();
        g.bag.add("VS_SEEKER", 1);
        g.registered_item = Some("VS_SEEKER".into());
        g.vs_seeker_steps = 0;
        field082_tap(&mut g, GbButton::Select);
        assert!(g.vs_seeker_task.is_some());
        assert!(g.field_controls_locked());
        let text = vs_finish(&mut g);
        assert!(
            text.contains(if map == "PalletTown" { "100" } else { "OAK" }),
            "{text}"
        );
        assert!(g.menu.is_none());
        assert!(g.party.is_empty());
        assert_eq!(g.bag.count("VS_SEEKER"), 1);
        assert!(!g.field_controls_locked());
    }
}
#[test]
fn vs_seeker_success_records_item_and_original_avatar_duration_once() {
    let (mut g, _, _) = vs_seeker_calvin_fixture();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.bag.add("VS_SEEKER", 1);
    let id = g.items.index_of("VS_SEEKER").unwrap() as u16;
    g.begin_vs_seeker(id);
    assert_eq!(
        field_bag_used_item_events(&g),
        vec![firered_data::quest_log::UsedItem {
            item: id,
            species: 0xffff,
            param: 0xffff
        }]
    );
    let actions = g
        .quest_log_recording
        .as_mut()
        .unwrap()
        .actions_mut()
        .unwrap();
    assert_eq!(
        actions
            .actions()
            .iter()
            .filter(|a| a.kind == crate::quest_log::PlaybackActionKind::Graphics
                && a.data == [0, 0, 0, 8])
            .count(),
        1
    );
    assert_eq!(actions.delay(), 89);
    let pos = g.actor.tile();
    for key in [GbButton::B, GbButton::Start, GbButton::Down] {
        field082_tap(&mut g, key);
    }
    complete_vs_seeker_for_test(&mut g);
    assert_eq!(g.actor.tile(), pos);
    assert_eq!(g.bag.count("VS_SEEKER"), 1);
    assert!(!g.field_controls_locked());
    assert_eq!(field_bag_used_item_events(&g).len(), 1);
}
