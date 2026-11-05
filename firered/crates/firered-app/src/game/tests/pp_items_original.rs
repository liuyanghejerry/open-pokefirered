// Controlled fixtures through real field Bag, Party and PSA callbacks.
fn pp_items_fixture(item: &str, moves: &[&str]) -> FireRedGame {
    let mut g = field_bag_fixture();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party[0] = Mon::new(&g.pokedex, "SQUIRTLE", 20, moves);
    assert!(g.bag.add(item, 2));
    g
}
fn pp_items_window(g: &mut FireRedGame) {
    tm_field_wait(g, "native PP move window", |g| {
        let m = medicine_state(g);
        m["task"] == "MoveInput" && m["pp"]["visible"] == true && m["pp"]["pending"] == false
    });
}

#[test]
fn pp_items_native_full_pp_still_opens_moves_and_b_keeps_the_selected_mon() {
    let mut g = pp_items_fixture("ETHER", &["TACKLE", "GROWL"]);
    g.party.push(Mon::new(&g.pokedex, "RATTATA", 15, &["TACKLE", "TAIL_WHIP", "QUICK_ATTACK"]));
    let before = g.party.clone();
    medicine_open(&mut g, "ETHER");
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    pp_items_window(&mut g);
    assert_eq!(medicine_state(&g)["pp"]["count"], 3);
    assert_eq!(medicine_state(&g)["pp"]["prompt"], "Restore which move?");
    press(&mut g, GbButton::Up);
    assert_eq!(medicine_state(&g)["pp"]["slot"], 2);
    press(&mut g, GbButton::Down);
    assert_eq!(medicine_state(&g)["pp"]["slot"], 0);
    press(&mut g, GbButton::B);
    assert_eq!(medicine_state(&g)["task"], "Choose");
    assert_eq!(medicine_state(&g)["slot"], 1);
    assert_eq!(g.party, before);
    press(&mut g, GbButton::A);
    pp_items_window(&mut g);
    press(&mut g, GbButton::A);
    medicine_ack(&mut g);
    assert_eq!(g.party, before);
    assert_eq!(g.bag.count("ETHER"), 2);
    assert!(field_bag_used_item_events(&g).is_empty());
}

#[test]
fn pp_items_native_restore_fainted_defers_pp_consumption_and_quest_log_until_after_movie() {
    for (item,all,expected) in [
        ("ETHER",false,[17,2]),("MAX_ETHER",false,[42,2]),
        ("ELIXIR",true,[17,12]),("MAX_ELIXIR",true,[42,56]),
    ] {
        let mut g = pp_items_fixture(item, &["TACKLE", "GROWL"]);
        g.party[0].hp = 0;
        g.party[0].moves[0].1 = 7;
        g.party[0].moves[1].1 = 2;
        g.party[0].pp_ups = [1,2,0,0];
        let before = g.party.clone();
        medicine_open(&mut g,item);
        press(&mut g,GbButton::A);
        if !all { pp_items_window(&mut g);press(&mut g,GbButton::A); }
        tm_field_wait(&mut g,"PP movie before effect",|g|medicine_state(g)["stage"]=="Movie");
        assert_eq!(g.party,before);
        assert_eq!(g.bag.count(item),2);
        assert!(field_bag_used_item_events(&g).is_empty());
        medicine_skip(&mut g);
        medicine_result(&mut g);
        assert_eq!(g.party[0].moves.iter().map(|m|m.1).collect::<Vec<_>>(),expected);
        assert_eq!(g.party[0].hp,0);
        assert_eq!(g.party[0].friendship,before[0].friendship);
        assert_eq!(g.party[0].pp_ups,before[0].pp_ups);
        assert_eq!(g.bag.count(item),1);
        assert_eq!(medicine_state(&g)["message"],"PP was restored.");
        let payload = firered_data::quest_log::UsedItem {
            item:g.items.index_of(item).unwrap() as u16,
            species:g.pokedex.native_species_id("SQUIRTLE").unwrap(),param:0xffff,
        };
        assert_eq!(field_bag_used_item_events(&g),vec![payload]);
        medicine_ack(&mut g);
        assert_eq!(g.bag.count(item),1);
    }
}

#[test]
fn pp_items_native_boost_preserves_spent_pp_and_applies_friendship_once() {
    // TAIL WHIP has 30 base PP: each bonus adds 6, preserving 27 spent.
    for (item,ups,pp) in [("PP_UP",1,9),("PP_MAX",3,21)] {
        let mut g=pp_items_fixture(item,&["TACKLE","TAIL_WHIP"]);
        g.party[0].moves[1].1=3;
        g.party[0].friendship=99;
        g.party[0].held_item=Some("SOOTHE_BELL".into());
        g.party[0].pokeball=11;
        g.party[0].met_location=Some(firered_data::quest_log::native_map_section(g.map.name()).unwrap() as u8);
        let before=g.party.clone();
        medicine_open(&mut g,item);press(&mut g,GbButton::A);pp_items_window(&mut g);
        assert_eq!(medicine_state(&g)["pp"]["prompt"],"Boost PP of which?");
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        tm_field_wait(&mut g,"PP boost full movie",|g|medicine_state(g)["movie"]["normal"]["state"]==12);
        assert_eq!(g.party,before);assert_eq!(g.bag.count(item),2);
        assert!(field_bag_used_item_events(&g).is_empty());
        press(&mut g,GbButton::A);medicine_result(&mut g);
        assert_eq!(g.party[0].moves[0],before[0].moves[0]);
        assert_eq!(g.party[0].moves[1].1,pp);
        assert_eq!(g.party[0].pp_ups,[0,ups,0,0]);
        assert_eq!(g.party[0].friendship,108,"99 + floor(5*1.5) + luxury + met region");
        assert_eq!(medicine_state(&g)["message"],"TAIL WHIP's PP increased.");
        assert_eq!(field_bag_used_item_events(&g).len(),1);
        medicine_ack(&mut g);assert_eq!(g.bag.count(item),1);
        assert_eq!(g.party[0].friendship,108);
    }
}

#[test]
fn pp_items_native_boost_refuses_sketch_and_maximum_ups_without_mutation() {
    for (item,mv,ups) in [("PP_UP","SKETCH",0),("PP_MAX","SKETCH",0),("PP_UP","TACKLE",3),("PP_MAX","TACKLE",3)] {
        let mut g=pp_items_fixture(item,&[mv]);g.party[0].pp_ups[0]=ups;
        let before=g.party.clone();medicine_open(&mut g,item);press(&mut g,GbButton::A);pp_items_window(&mut g);
        press(&mut g,GbButton::A);medicine_result(&mut g);
        assert_eq!(medicine_state(&g)["message"],"It won't have any effect.");
        assert!(medicine_state(&g)["movie"].is_null());medicine_ack(&mut g);
        assert_eq!(g.party,before);assert_eq!(g.bag.count(item),2);
        assert!(field_bag_used_item_events(&g).is_empty());
    }
}

#[test]
fn pp_items_native_egg_and_cancel_do_not_open_move_choice() {
    for egg in [false,true] {
        let mut g=pp_items_fixture("ETHER",&["TACKLE"]);g.party[0].is_egg=egg;
        let before=g.party.clone();medicine_open(&mut g,"ETHER");
        if egg {press(&mut g,GbButton::A);assert_eq!(medicine_state(&g)["task"],"Choose");}
        press(&mut g,GbButton::B);field_bag_ready(&mut g);
        assert_eq!(g.party,before);assert_eq!(g.bag.count("ETHER"),2);
        assert!(field_bag_used_item_events(&g).is_empty());
    }
}
