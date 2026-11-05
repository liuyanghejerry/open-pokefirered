// Controlled input fixtures for the field medicine transaction and callback order.
fn medicine_state(g: &FireRedGame) -> serde_json::Value {
    field_bag_state(g)["medicine"].clone()
}
fn medicine_picker(g: &mut FireRedGame) {
    tm_field_wait(g, "medicine Party loader", |g| {
        let h = field_bag_state(g);
        h["callback"] == "RunParty" && h["ready"] == true && h["medicine"]["task"] == "Choose"
    });
}
fn medicine_open(g: &mut FireRedGame, item: &str) {
    field_bag_root(g);
    field_bag_select(g, item);
    field_bag_choice(g, "USE");
    medicine_picker(g);
}
fn medicine_skip(g: &mut FireRedGame) {
    tm_field_wait(g, "medicine movie", |g| {
        medicine_state(g)["stage"] == "Movie"
    });
    press(g, GbButton::B);
    tm_field_wait(g, "medicine result", |g| {
        medicine_state(g)["task"] == "AfterText"
    });
}
fn medicine_result(g: &mut FireRedGame) {
    tm_field_wait(g, "medicine result waits for fresh A/B", |g| {
        medicine_state(g)["printer"]["state"] == "Wait"
    });
}
fn medicine_ack(g: &mut FireRedGame) {
    medicine_result(g);
    press(g, GbButton::A);
    field_bag_ready(g);
}
#[test]
fn medicine_callback_defers_backup_effect_then_animates_every_hp_point() {
    let mut g = field_bag_fixture();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    let mut backup = Mon::new(&g.pokedex, "RATTATA", 15, &["TACKLE"]);
    backup.max_hp = 39;
    backup.hp = 1;
    backup.moves[0].1 = 3;
    g.party.push(backup);
    let before = g.party.clone();
    medicine_open(&mut g, "POTION");
    assert!(g.menu.as_ref().unwrap().message.contains("Use on which"));
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    tm_field_wait(&mut g, "movie begins before mutation", |g| {
        medicine_state(g)["stage"] == "Movie"
    });
    assert_eq!(g.party, before);
    assert_eq!(g.bag.count("POTION"), 3);
    let item = g.items.index_of("POTION").unwrap() as u16;
    let species = g.pokedex.native_species_id("RATTATA").unwrap();
    assert_eq!(
        field_bag_used_item_events(&g),
        vec![firered_data::quest_log::UsedItem {
            item,
            species,
            param: 0xffff
        }]
    );
    press(&mut g, GbButton::B);
    tm_field_wait(&mut g, "medicine HP callback", |g| {
        medicine_state(g)["task"] == "Hp"
    });
    assert_eq!(g.bag.count("POTION"), 2);
    assert_eq!(g.party[1].hp, 21, "table effect precedes HP callbacks");
    assert_eq!(
        medicine_state(&g)["display_hp"],
        1,
        "Party retains pre-effect HP until redraw"
    );
    for hp in 2..=21 {
        g.update(&InputState::new());
        assert_eq!(g.party[1].hp, hp);
        assert_eq!(medicine_state(&g)["display_hp"], hp);
    }
    g.update(&InputState::new());
    medicine_result(&mut g);
    assert_eq!(
        medicine_state(&g)["message"],
        "RATTATA's HP was restored\nby 20 point(s)."
    );
    assert_eq!(g.party[0], before[0]);
    assert_eq!(g.party[1].moves, before[1].moves);
    medicine_ack(&mut g);
    assert_eq!(field_bag_state(&g)["bag_pocket"], 0);
    assert_eq!(g.bag.count("POTION"), 2);
}
#[test]
fn medicine_normal_scene_reaches_message_and_requires_new_press_after_use() {
    for friendship in [0, 100, 101, 150, 151, 200, 201, 255] {
        let mut g = field_bag_fixture();
        g.party[0].hp = 1;
        g.party[0].friendship = friendship;
        medicine_open(&mut g, "POTION");
        press(&mut g, GbButton::A);
        tm_field_wait(&mut g, "normal PSA waits for acknowledgement", |g| {
            medicine_state(g)["movie"]["normal"]["state"] == 12
        });
        assert_eq!(g.party[0].hp, 1);
        assert_eq!(g.bag.count("POTION"), 3);
        let m = medicine_state(&g);
        assert_eq!(m["movie"]["closeness"], 0);
        assert_eq!(m["movie"]["normal"]["dots"], 0);
        assert_eq!(
            m["movie"]["normal"]["target"],
            if friendship <= 100 {
                0
            } else if friendship <= 150 {
                1
            } else if friendship <= 200 {
                2
            } else {
                3
            }
        );
        let raw: Vec<u8> = serde_json::from_value(m["movie"]["printer"]["raw"].clone()).unwrap();
        assert_eq!(
            raw,
            firered_data::quest_log::text::encode_name("POTION was used on\nSQUIRTLE.")
        );
        for _ in 0..5 {
            g.update(&InputState::new());
        }
        assert_eq!(g.party[0].hp, 1);
        press(&mut g, GbButton::A);
        medicine_ack(&mut g);
        assert_eq!(g.party[0].hp, 21);
        assert_eq!(g.bag.count("POTION"), 2);
    }
}
#[test]
fn medicine_refusal_fainted_full_hp_egg_and_cancel_preserve_inventory() {
    for mode in 0..4 {
        let mut g = field_bag_fixture();
        g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
        if mode == 0 {
            g.party[0].hp = 0;
        }
        if mode == 2 {
            g.party[0].is_egg = true;
        }
        let before = g.party.clone();
        medicine_open(&mut g, "POTION");
        press(&mut g, if mode == 3 { GbButton::B } else { GbButton::A });
        if mode <= 1 {
            assert_eq!(medicine_state(&g)["task"], "AfterText");
            assert!(medicine_state(&g)["movie"].is_null());
            medicine_ack(&mut g);
        } else if mode == 2 {
            assert_eq!(medicine_state(&g)["task"], "Choose");
            press(&mut g, GbButton::B);
            field_bag_ready(&mut g);
        } else {
            field_bag_ready(&mut g);
        }
        assert_eq!(g.party, before);
        assert_eq!(g.bag.count("POTION"), 3);
        assert!(field_bag_used_item_events(&g).is_empty());
    }
}
#[test]
fn medicine_cure_revive_flute_and_shedinja_use_native_return() {
    for (item, status, hp, consume) in [
        (
            "ANTIDOTE",
            Some(firered_data::StatusCondition::Poison),
            1,
            true,
        ),
        (
            "BLUE_FLUTE",
            Some(firered_data::StatusCondition::Sleep(2)),
            1,
            false,
        ),
        ("REVIVE", None, 0, true),
        (
            "FULL_RESTORE",
            Some(firered_data::StatusCondition::Burn),
            1,
            true,
        ),
    ] {
        let mut g = field_bag_fixture();
        g.party[0].status = status;
        g.party[0].hp = hp;
        g.bag = firered_data::Bag::default();
        g.bag.add(item, 1);
        medicine_open(&mut g, item);
        press(&mut g, GbButton::A);
        medicine_skip(&mut g);
        assert_eq!(g.party[0].status, None);
        assert_eq!(g.bag.count(item), u16::from(!consume));
        if item == "REVIVE" {
            assert_eq!(g.party[0].hp, g.party[0].max_hp / 2);
            assert!(medicine_state(&g)["message"]
                .as_str()
                .unwrap()
                .contains("HP was restored"));
        }
        medicine_ack(&mut g);
        assert_eq!(field_bag_state(&g)["bag_pocket"], 0);
    }
    let mut g = field_bag_fixture();
    g.party[0] = Mon::new(&g.pokedex, "SHEDINJA", 20, &["SCRATCH"]);
    g.bag.add("HP_UP", 1);
    let before = g.party[0].clone();
    medicine_open(&mut g, "HP_UP");
    press(&mut g, GbButton::A);
    medicine_ack(&mut g);
    assert_eq!(g.party[0], before);
    assert_eq!(g.bag.count("HP_UP"), 1);
}
