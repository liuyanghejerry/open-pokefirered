fn finder_fixture(map:&str,x:i32,y:i32)->FireRedGame {
    let mut g=field_bag_fixture();g.set_flag("FLAG_FOUGHT_HO_OH");g.enter_map(map,x,y);
    g.bag.add("ITEMFINDER",1);g.registered_item=Some("ITEMFINDER".into());
    field082_finish(&mut g,"fixture entry");g
}
#[test]
fn itemfinder_underfoot_requires_exact_tile_and_original_dig_script() {
    let mut g=finder_fixture("NavelRock_Summit",9,11);
    let before=g.bag.count("SACRED_ASH");let flag="FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH";
    for dir in [Direction::Up,Direction::Down,Direction::Left,Direction::Right] {
        g.actor.set_facing(dir);field082_tap(&mut g,GbButton::A);
        assert_eq!(g.bag.count("SACRED_ASH"),before);assert!(!g.has_flag(flag));
    }
    let count=g.game_stats.get("GAME_STAT_USED_ITEMFINDER");
    field082_tap(&mut g,GbButton::Select);
    assert_eq!(g.game_stats.get("GAME_STAT_USED_ITEMFINDER"),count+1);
    assert_eq!(g.itemfinder_debug()["underfoot"],true);
    for key in [GbButton::A,GbButton::B,GbButton::Down,GbButton::Start] {field082_tap(&mut g,key);}
    assert_eq!(g.actor.tile(),(9,11));assert!(g.menu.is_none());assert!(!g.has_flag(flag));
    let text=field082_finish(&mut g,"underfoot Sacred Ash").join(" ");
    assert!(text.contains("shaking wildly") && text.contains("dug up"),"{text}");
    assert_eq!(g.bag.count("SACRED_ASH"),before+1);assert_eq!(g.bag.count("ITEMFINDER"),1);assert!(g.has_flag(flag));
    field082_tap(&mut g,GbButton::Select);
    assert!(g.itemfinder_debug()["relative"].is_null());
    assert!(field082_finish(&mut g,"already taken").join(" ").contains("There's no response."));
    assert_eq!(g.bag.count("SACRED_ASH"),before+1);
}
#[test]
fn itemfinder_bag_use_returns_to_field_before_signals_and_does_not_reopen_start() {
    let mut g=finder_fixture("Route10",10,18);let before=g.bag.slots.clone();
    let uses=g.game_stats.get("GAME_STAT_USED_ITEMFINDER");
    field_bag_root(&mut g);field_bag_select(&mut g,"ITEMFINDER");field_bag_choice(&mut g,"USE");
    assert_eq!(g.game_stats.get("GAME_STAT_USED_ITEMFINDER"),uses+1,"counted before the bag fade");
    tm_field_wait(&mut g,"finder field callback",|g|g.itemfinder.is_some());
    assert!(g.menu.is_none() && g.native_party_bag_parent.is_none());
    assert_eq!(g.itemfinder_debug()["relative"],serde_json::json!([0,1]));
    let text=field082_finish(&mut g,"bag Itemfinder response").join(" ");
    assert!(text.contains("There's an item buried around here!"),"{text}");
    assert_eq!(g.game_stats.get("GAME_STAT_USED_ITEMFINDER"),uses+1);
    assert_eq!(g.bag.slots,before);assert!(g.menu.is_none());assert!(!g.field_controls_locked());
}
#[test]
fn itemfinder_full_bag_refusal_keeps_flag_and_can_retry_after_space() {
    let mut g=finder_fixture("NavelRock_Summit",9,11);
    let n=firered_data::items::MAX_ITEM_QUANTITY;assert!(g.bag.add("SACRED_ASH",n));
    field082_tap(&mut g,GbButton::Select);
    let text=field082_finish(&mut g,"full Ash stack").join(" ");
    assert!(text.contains("BAG is full"),"{text}");
    assert_eq!(g.bag.count("SACRED_ASH"),n);assert!(!g.has_flag("FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH"));
    g.bag.take("SACRED_ASH");field082_tap(&mut g,GbButton::Select);
    field082_finish(&mut g,"retry Ash");assert_eq!(g.bag.count("SACRED_ASH"),n);
    assert!(g.has_flag("FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH"));
}
#[test]
fn itemfinder_ordinary_pickup_runs_original_quantity_and_hidden_flag_script() {
    let mut g=finder_fixture("Route10",10,18);g.actor.set_facing(Direction::Down);
    let before=g.bag.count("SUPER_POTION");field082_tap(&mut g,GbButton::A);
    let text=field082_finish(&mut g,"normal hidden item").join(" ");
    assert!(text.contains("SUPER POTION"),"{text}");assert_eq!(g.bag.count("SUPER_POTION"),before+1);
    assert!(g.has_flag("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"));
    g.vars.set("VAR_RESULT",9990);g.vars.set("VAR_0x8006",10);
    assert_eq!(g.value_special("CheckAddCoins"),Some(0));
    g.vars.set("VAR_0x8006",9);assert_eq!(g.value_special("CheckAddCoins"),Some(1));
}

#[test]
fn itemfinder_hidden_coin_script_requires_case_and_room_for_whole_quantity() {
    for (has_case,coins,expected) in [(false,0,0),(true,9989,9999),(true,9990,9990)] {
        let mut g=finder_fixture("CeladonCity_GameCorner",3,9);
        if has_case {g.set_flag("FLAG_GOT_COIN_CASE");} else {g.clear_flag("FLAG_GOT_COIN_CASE");}
        g.coins=coins;let flag="FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS";
        g.vars.set("VAR_0x8004",g.flags.num(flag).unwrap());
        g.vars.set("VAR_0x8005",0);g.vars.set("VAR_0x8006",10);
        assert!(g.start_script("EventScript_HiddenItemScript",None));
        let texts=field082_finish(&mut g,"original hidden coin branches").join(" ");
        assert_eq!(g.coins,expected,"{texts}");assert_eq!(g.has_flag(flag),expected!=coins,"{texts}");
        assert_eq!(g.bag.count("NONE"),0);
    }
}
