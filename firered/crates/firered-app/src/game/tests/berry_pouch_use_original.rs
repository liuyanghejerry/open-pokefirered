// Native UI entry with controlled item/party fixtures; no callback shortcuts.
fn berry_use_ready(g: &mut FireRedGame) {
    tm_field_wait(g, "Berry Pouch owns input again", |g| {
        let h = field_bag_state(g);
        g.pouch.is_some() && h["medicine"].is_null() && h["pouch_use"].is_null()
            && (h.is_null() || g.native_field_bag_yields())
    });
}
fn berry_use_open(g: &mut FireRedGame) {
    field_bag_root(g); field_bag_select(g, "BERRY_POUCH"); field_bag_choice(g, "OPEN");
    berry_use_ready(g);
}
fn berry_use_choose(g: &mut FireRedGame, name: &str) {
    let index = PouchMenu::rows(&g.bag, &g.items).iter().position(|(n,_)|n==name).unwrap();
    for _ in 0..50 {
        let p = g.pouch.as_ref().unwrap();
        if p.cursor == index { break; }
        press(g, if p.cursor < index {GbButton::Down} else {GbButton::Up});
    }
    assert_eq!(g.pouch.as_ref().unwrap().cursor, index);
    press(g, GbButton::A); press(g, GbButton::A);
}
fn berry_use_ack(g: &mut FireRedGame) {
    medicine_result(g); press(g, GbButton::A); berry_use_ready(g);
}

#[test]
fn berry_pouch_use_cancel_egg_and_no_effect_keep_berry_and_return_position() {
    for mode in 0..3 {
        let mut g = field_bag_fixture(); g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
        if mode == 1 { g.party[0].is_egg = true; }
        let party = g.party.clone(); let bag = g.bag.slots.clone();
        berry_use_open(&mut g); berry_use_choose(&mut g, "ORAN_BERRY"); medicine_picker(&mut g);
        if mode == 0 { press(&mut g, GbButton::B); }
        else {
            press(&mut g, GbButton::A);
            if mode == 1 {
                assert_eq!(medicine_state(&g)["task"], "Choose"); press(&mut g, GbButton::B);
            } else {
                assert_eq!(medicine_state(&g)["message"], "It won't have any effect.");
                assert!(medicine_state(&g)["movie"].is_null()); berry_use_ack(&mut g);
            }
        }
        berry_use_ready(&mut g);
        assert_eq!(g.party, party); assert_eq!(g.bag.slots, bag);
        assert!(field_bag_used_item_events(&g).is_empty());
        assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
        press(&mut g, GbButton::B); field_bag_ready(&mut g);
        assert_eq!(field_bag_state(&g)["bag_pocket"], 1);
    }
}

#[test]
fn berry_pouch_use_oran_normal_animation_defers_effect_and_consumes_once() {
    let mut g = field_bag_fixture(); g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    let mut mon = Mon::new(&g.pokedex, "RATTATA", 15, &["TACKLE"]);
    mon.hp = 1; mon.nickname = "BERRY".into(); g.party.push(mon);
    let before = g.party.clone();
    berry_use_open(&mut g); berry_use_choose(&mut g, "ORAN_BERRY"); medicine_picker(&mut g);
    press(&mut g, GbButton::Down); press(&mut g, GbButton::A);
    tm_field_wait(&mut g, "berry PSA awaits new key", |g| medicine_state(g)["movie"]["normal"]["state"]==12);
    assert_eq!(g.party, before); assert_eq!(g.bag.count("ORAN_BERRY"), 2);
    for _ in 0..20 {g.update(&InputState::new());}
    assert_eq!(g.party, before); press(&mut g, GbButton::A);
    tm_field_wait(&mut g, "berry HP callbacks", |g|medicine_state(g)["task"]=="Hp");
    assert_eq!(g.bag.count("ORAN_BERRY"), 1);
    for hp in 2..=11 {g.update(&InputState::new());assert_eq!(g.party[1].hp,hp);}
    berry_use_ack(&mut g);
    assert_eq!(g.party[0],before[0]); assert_eq!(g.party[1].hp,11);
    assert_eq!(g.party[1].friendship,before[1].friendship);
    assert_eq!(g.bag.count("ORAN_BERRY"),1);
    assert_eq!(field_bag_used_item_events(&g),vec![firered_data::quest_log::UsedItem {
        item:g.items.index_of("ORAN_BERRY").unwrap() as u16,
        species:g.pokedex.native_species_id("RATTATA").unwrap(),param:0xffff,
    }]);
}

#[test]
fn berry_pouch_use_sitrus_last_scrolled_row_preserves_original_return_selection() {
    let mut g = field_bag_fixture(); g.party[0].hp = 1;
    for name in ["CHERI_BERRY","CHESTO_BERRY","PECHA_BERRY","RAWST_BERRY","ASPEAR_BERRY",
        "LEPPA_BERRY","PERSIM_BERRY","LUM_BERRY","SITRUS_BERRY"] { assert!(g.bag.add(name,1)); }
    berry_use_open(&mut g); berry_use_choose(&mut g,"SITRUS_BERRY"); medicine_picker(&mut g);
    let original=field_bag_state(&g);assert!(original["pouch_scroll"].as_u64().unwrap()>0);
    press(&mut g,GbButton::A);medicine_skip(&mut g);berry_use_ack(&mut g);
    assert_eq!(g.party[0].hp,31.min(g.party[0].max_hp));assert_eq!(g.bag.count("SITRUS_BERRY"),0);
    let data:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/berry_pouch_use_native/cases.json")).unwrap();
    let expected=data["return_positions"].as_array().unwrap().iter().find(|case|
        case["count"]==10&&case["removed"]==1&&case["row"]==original["pouch_row"]&&case["scroll"]==original["pouch_scroll"]).unwrap();
    let p=g.pouch.as_ref().unwrap();
    assert_eq!(u64::from(p.row),expected["after_row"].as_u64().unwrap());
    assert_eq!(u64::from(p.scroll),expected["after_scroll"].as_u64().unwrap());
    assert_eq!(usize::from(p.row+p.scroll),p.cursor);assert!(p.row<7);
    assert_eq!(g.bag_menu_memory.berry.row,p.row);assert_eq!(g.bag_menu_memory.berry.scroll,p.scroll);
    press(&mut g,GbButton::B);field_bag_ready(&mut g);
}

#[test]
fn berry_pouch_use_leppa_selects_one_move_and_cures_preserve_other_fields() {
    let mut g=field_bag_fixture();g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party[0]=Mon::new(&g.pokedex,"SQUIRTLE",15,&["TACKLE","GROWL"]);
    g.party[0].moves[1].1=1;let before=g.party[0].clone();assert!(g.bag.add("LEPPA_BERRY",2));
    berry_use_open(&mut g);berry_use_choose(&mut g,"LEPPA_BERRY");medicine_picker(&mut g);press(&mut g,GbButton::A);
    tm_field_wait(&mut g,"Leppa moves",|g|medicine_state(g)["task"]=="MoveInput");
    press(&mut g,GbButton::B);medicine_picker(&mut g);assert_eq!(g.party[0],before);
    press(&mut g,GbButton::A);tm_field_wait(&mut g,"Leppa moves again",|g|medicine_state(g)["task"]=="MoveInput");
    press(&mut g,GbButton::Down);press(&mut g,GbButton::A);medicine_skip(&mut g);berry_use_ack(&mut g);
    let mut expected=before.clone();expected.moves[1].1=11;
    assert_eq!(g.party[0],expected);assert_eq!(g.bag.count("LEPPA_BERRY"),1);
    press(&mut g,GbButton::B);field_bag_ready(&mut g);press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"START after berry",|g|g.native_party_bag_parent.is_none());
    for (name,status) in [("CHERI_BERRY",firered_data::StatusCondition::Paralysis),
        ("CHESTO_BERRY",firered_data::StatusCondition::Sleep(2)),
        ("PECHA_BERRY",firered_data::StatusCondition::Poison),
        ("RAWST_BERRY",firered_data::StatusCondition::Burn),
        ("ASPEAR_BERRY",firered_data::StatusCondition::Freeze),
        ("LUM_BERRY",firered_data::StatusCondition::Poison)] {
        g.party[0].status=Some(status);assert!(g.bag.add(name,1));let before=g.party.clone();
        berry_use_open(&mut g);berry_use_choose(&mut g,name);medicine_picker(&mut g);
        press(&mut g,GbButton::A);medicine_skip(&mut g);berry_use_ack(&mut g);
        let mut expected=before;expected[0].status=None;
        assert_eq!(g.party,expected,"{name}");assert_eq!(g.bag.count(name),0);
        press(&mut g,GbButton::B);field_bag_ready(&mut g);press(&mut g,GbButton::B);
        tm_field_wait(&mut g,"START after cure",|g|g.native_party_bag_parent.is_none());
    }
}

#[test]
fn berry_pouch_use_oak_message_stays_in_pouch_uses_male_font_and_raw_pause() {
    let mut g=field_bag_fixture();assert!(g.bag.add("PERSIM_BERRY",1));g.player_name="GREEN".into();
    let before=g.party.clone();let bag=g.bag.slots.clone();berry_use_open(&mut g);berry_use_choose(&mut g,"PERSIM_BERRY");
    tm_field_wait(&mut g,"Oak waits in pouch",|g|field_bag_state(g)["resources"]["printer"]["state"]=="Wait");
    assert_eq!(field_bag_state(&g)["pouch_use"]["stage"],"Message");
    assert_eq!(field_bag_state(&g)["resources"]["printer"]["glyph_font"],4);
    let raw:Vec<u8>=serde_json::from_value(field_bag_state(&g)["resources"]["printer"]["raw"].clone()).unwrap();
    let mut expected=firered_data::quest_log::text::encode_name("OAK: GREEN!\nThis isn't the time to use that!");
    expected.pop();expected.extend([0xfc,9,0xff]);assert_eq!(raw,expected);
    for _ in 0..20 {g.update(&InputState::new());}
    assert_eq!(field_bag_state(&g)["pouch_use"]["stage"],"Message");
    press(&mut g,GbButton::B);berry_use_ready(&mut g);
    assert_eq!(g.party,before);assert_eq!(g.bag.slots,bag);assert_eq!(g.pouch.as_ref().unwrap().cursor,1);
}

#[test]
fn berry_pouch_use_no_party_original_a_only_gate_all_input_cases() {
    let data:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/berry_pouch_use_native/cases.json")).unwrap();
    for row in data["no_pokemon_input"].as_array().unwrap() {
        let mut g=field_bag_fixture();g.party.clear();berry_use_open(&mut g);berry_use_choose(&mut g,"ORAN_BERRY");
        tm_field_wait(&mut g,"no party printer finished",|g|field_bag_state(g)["resources"]["printer"]["active"]==false);
        let mut input=InputState::new();let keys=row["keys"].as_u64().unwrap();
        for (mask,key) in [(1,GbButton::A),(2,GbButton::B),(4,GbButton::Select),(8,GbButton::Start)] {
            if keys&mask!=0 {input.press(key);}
        }
        g.update(&input);g.update(&InputState::new());
        if row["refresh"]==1 {berry_use_ready(&mut g);}
        else {assert_eq!(field_bag_state(&g)["pouch_use"]["stage"],"Message","{row}");press(&mut g,GbButton::A);berry_use_ready(&mut g);}
        assert_eq!(g.bag.count("ORAN_BERRY"),2);assert!(g.party.is_empty());
    }
}

#[test]
fn berry_pouch_use_registered_entry_returns_to_field_without_opening_bag() {
    let mut g=field_bag_fixture();g.registered_item=Some("BERRY_POUCH".into());
    press(&mut g,GbButton::Select);berry_use_ready(&mut g);assert!(g.menu.is_none());
    berry_use_choose(&mut g,"ORAN_BERRY");medicine_picker(&mut g);press(&mut g,GbButton::B);
    berry_use_ready(&mut g);assert!(g.menu.is_none());assert!(g.native_party_bag_parent.is_none());
    press(&mut g,GbButton::B);assert!(g.pouch.is_none());assert!(g.menu.is_none());
}
