const SEVII_NUGGET_FLAG: &str = "FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL";

#[test]
fn sevii_postgame_original_oak_requires_sixty_kanto_and_one_island_after_game_clear() {
    // Original ProfOak / TryStartNationalDexScene: Game Clear, at least 60
    // caught Kanto species (VAR_0x8009), and the One Island map flag.
    // Counts here are declared fixtures, not normal-play checkpoint evidence.
    let dex = firered_data::Pokedex::load();
    let kanto: Vec<_> = dex.species_names().into_iter()
        .filter(|name| dex.national_no(name).is_some_and(|no| (1..=151).contains(&no)))
        .collect();
    for (count, visited, cleared) in [(59, true, true), (60, false, true),
                                    (60, true, false), (60, true, true)] {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 6, 4);
        g.text_speed = 2;
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6);
        if visited { g.set_flag("FLAG_WORLD_MAP_ONE_ISLAND"); }
        if cleared { g.set_flag("FLAG_SYS_GAME_CLEAR"); }
        g.dex_caught = kanto[..count].to_vec();
        // A 60th species from outside Kanto must not satisfy Oak's count.
        if count == 59 { g.dex_caught.push("CHIKORITA".into()); }
        g.dex_seen = g.dex_caught.clone();
        g.actor.set_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        assert!(g.script_run.is_some());
        let text = field082_finish(&mut g, "Oak National Dex gate and complete scene").join(" ");
        let upgraded = count == 60 && visited && cleared;
        assert_eq!(g.national_dex_enabled(), upgraded,
                   "caught={count}, One Island={visited}, cleared={cleared}: {text}");
        assert_eq!(g.has_flag("FLAG_SYS_NATIONAL_DEX"), upgraded);
        assert_eq!(g.vars.get("VAR_NATIONAL_DEX"), if upgraded { 0x6258 } else { 0 });
        assert_eq!(g.national_dex_magic, if upgraded { 0xB9 } else { 0 });
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"),
                   if upgraded { 8 } else { 6 });
        assert!(!g.story_flags.iter().any(|flag| flag == "national_dex_ready"));
        if upgraded {
            assert!(text.contains("upgraded"), "{text}");
            let mut loaded = FireRedGame::new("PalletTown").unwrap();
            loaded.load_save(&g.to_save());
            assert!(loaded.national_dex_enabled());
            loaded.enter_map("PalletTown", 16, 14);
            loaded.enter_map("PalletTown_ProfessorOaksLab", 6, 4);
            assert_eq!(loaded.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"), 9);
            loaded.actor.set_facing(Direction::Up);
            field082_tap(&mut loaded, GbButton::A);
            let again = field082_finish(&mut loaded, "Oak rating after cold load and re-entry").join(" ");
            assert!(!again.contains("upgraded"), "upgrade must not replay: {again}");
            assert!(loaded.national_dex_enabled());
        }
    }
}

fn sevii_prospector_fixture(dex:bool,count:u16)->FireRedGame {
    let mut g=game_on("ThreeIsland_DunsparceTunnel",5,3);g.text_speed=2;
    if dex {g.vars.set("VAR_NATIONAL_DEX",0x6258);g.set_flag("FLAG_SYS_NATIONAL_DEX");g.national_dex_magic=0xB9;}
    if count>0 {assert!(g.bag.add("NUGGET",count));}
    let (x,y,dir)=if dex{(23,1,Direction::Down)}else{(5,3,Direction::Right)};
    g.enter_map("ThreeIsland_DunsparceTunnel",x,y);g.actor.set_facing(dir);g
}
#[test]
fn sevii_postgame_original_prospector_game_clear_is_not_national_dex_and_restores_facing() {
    let mut g=sevii_prospector_fixture(false,0);g.set_flag("FLAG_SYS_GAME_CLEAR");g.story_flags.push("national_dex_ready".into());
    field082_tap(&mut g,GbButton::A);assert!(g.script_run.is_some());assert!(g.dialogue.is_none());
    field082_read_text(&mut g,"original prospecting line");assert_eq!(g.native_field_message.debug()["source"],"ThreeIsland_DunsparceTunnel_Text_ProspectingForGold");
    field082_finish(&mut g,"original pre-Dex facing restoration");assert_eq!(g.bag.count("NUGGET"),0);assert!(!g.has_flag(SEVII_NUGGET_FLAG));
    assert_eq!(g.npcs.iter().find(|n|n.script.ends_with("_EventScript_Prospector")).unwrap().facing,Direction::Right);
}
#[test]
fn sevii_postgame_original_prospector_waits_then_awards_once_without_port_marker() {
    let mut g=sevii_prospector_fixture(true,0);field082_tap(&mut g,GbButton::A);assert!(g.script_run.is_some());
    field082_read_text(&mut g,"original nugget offer");assert_eq!(g.native_field_message.debug()["source"],"ThreeIsland_DunsparceTunnel_Text_StruckGoldThisIsForYou");
    idle_frames(&mut g,600);assert_eq!(g.bag.count("NUGGET"),0);assert!(!g.has_flag(SEVII_NUGGET_FLAG));
    field082_finish(&mut g,"original nugget handover");assert_eq!(g.bag.count("NUGGET"),1);assert!(g.has_flag(SEVII_NUGGET_FLAG));
    assert!(!g.story_flags.iter().any(|f|f=="got_nugget_dunsparce"));
    let save=g.to_save();let mut loaded=FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();loaded.load_save(&save);
    field082_tap(&mut loaded,GbButton::A);field082_read_text(&mut loaded,"already received original line");assert_eq!(loaded.native_field_message.debug()["source"],"ThreeIsland_DunsparceTunnel_Text_ThatsANugget");
    field082_finish(&mut loaded,"repeat after SAVE");assert_eq!(loaded.bag.count("NUGGET"),1);
}
#[test]
fn sevii_postgame_original_prospector_full_stack_refuses_without_receipt_and_retries() {
    let max=firered_data::items::MAX_ITEM_QUANTITY;let mut g=sevii_prospector_fixture(true,max);
    field082_tap(&mut g,GbButton::A);let text=field082_finish(&mut g,"original full bag refusal").join(" ");
    assert!(text.contains("crammed full"),"{text}");assert_eq!(g.bag.count("NUGGET"),max);assert!(!g.has_flag(SEVII_NUGGET_FLAG));
    assert!(g.bag.take("NUGGET"));field082_tap(&mut g,GbButton::A);field082_finish(&mut g,"retry with stack room");assert_eq!(g.bag.count("NUGGET"),max);assert!(g.has_flag(SEVII_NUGGET_FLAG));
}
#[test]
fn sevii_postgame_original_prospector_legacy_receipt_is_migrated_without_inventory_guessing() {
    for count in [0,1] {
        let g=sevii_prospector_fixture(true,count);let mut save=g.to_save();save.story_flags.push("got_nugget_dunsparce".into());let before=save.to_json();
        let mut loaded=FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();loaded.load_save(&save);assert!(loaded.has_flag(SEVII_NUGGET_FLAG));assert_eq!(before,save.to_json());
        assert!(!loaded.story_flags.iter().any(|f|f=="got_nugget_dunsparce"));field082_tap(&mut loaded,GbButton::A);field082_finish(&mut loaded,"spent legacy nugget remains once only");assert_eq!(loaded.bag.count("NUGGET"),count);
    }
}
fn sevii_shop_fixture(mask:u8)->FireRedGame {
    let mut g=game_on("TwoIsland",28,5);g.text_speed=2;
    for (bit,flag) in ["FLAG_TWO_ISLAND_SHOP_INTRODUCED","FLAG_TWO_ISLAND_SHOP_EXPANDED_1","FLAG_TWO_ISLAND_SHOP_EXPANDED_2","FLAG_RESCUED_LOSTELLE","FLAG_SYS_GAME_CLEAR","FLAG_SYS_CAN_LINK_WITH_RS"].into_iter().enumerate() {
        if mask&(1<<bit)!=0 {g.set_flag(flag);}else{g.clear_flag(flag);}
    }
    g.story_flags.push("national_dex_ready".into());g.enter_map("TwoIsland",28,5);g.actor.set_facing(Direction::Up);g
}
#[test]
fn sevii_postgame_original_shop_all_64_native_progression_states_ignore_port_marker() {
    for mask in 0..64 {
        let g=sevii_shop_fixture(mask);let intro=mask&1!=0;let exp1=mask&2!=0;let exp2=mask&4!=0;let rescued=mask&8!=0;let champion=mask&16!=0;let link=mask&32!=0;
        let expected=if link {if !intro{1}else if !exp1{2}else if !exp2{3}else{4}}else if champion {if !intro||!rescued{1}else if !exp1{2}else{3}}else if rescued&&intro{2}else{1};
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"),expected,"original SetShopState mask={mask}");
    }
}

#[test]
fn sevii_postgame_original_shop_customers_wait_for_each_expansion_and_survive_save() {
    fn customers(g: &FireRedGame, visible: [bool; 3]) {
        for (name, visible) in ["WOMAN", "BEAUTY", "POKE_MANIAC"].into_iter().zip(visible) {
            let flag = format!("FLAG_HIDE_TWO_ISLAND_{name}");
            assert_eq!(g.has_flag(&flag), !visible, "{flag}");
            let npc = g.npcs.iter().find(|npc| npc.object_flag.as_deref() == Some(flag.as_str()))
                .expect("the original customer remains in the map templates");
            assert_eq!(!npc.hidden, visible, "{flag} field visibility");
        }
    }
    // Declared story progression, with actual original Clerk input and map
    // callbacks. Check both direct construction and arrival from another map.
    for start in ["PalletTown", "TwoIsland"] {
        let mut g = game_on(start, 5, 5);
        if start == "TwoIsland" { customers(&g, [false; 3]); }
        g.enter_map("TwoIsland", 28, 5);
        g.actor.set_facing(Direction::Up);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"), 1);
        customers(&g, [false; 3]);
        sevii_shop_open(&mut g, 1, false);
        customers(&g, [false; 3]);
        for (index, progression) in ["FLAG_RESCUED_LOSTELLE", "FLAG_SYS_GAME_CLEAR",
                                      "FLAG_SYS_CAN_LINK_WITH_RS"].into_iter().enumerate() {
            g.set_flag(progression);
            g.enter_map("TwoIsland", 28, 5);
            g.actor.set_facing(Direction::Up);
            let tier = index as u16 + 2;
            assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"), tier);
            let visible = [true, index >= 1, index >= 2];
            customers(&g, visible);
            sevii_shop_open(&mut g, tier, false);
            let save = g.to_save();
            let mut loaded = FireRedGame::new("PalletTown").unwrap();
            loaded.load_save(&save);
            customers(&loaded, visible);
            loaded.enter_map("TwoIsland_Harbor", 8, 2);
            loaded.enter_map("TwoIsland", 28, 5);
            loaded.actor.set_facing(Direction::Up);
            customers(&loaded, visible);
            sevii_shop_open(&mut loaded, tier, true);
            g = loaded;
        }
    }
}

fn sevii_shop_open(g:&mut FireRedGame,tier:u16,repeat:bool) {
    field082_tap(g,GbButton::A);assert!(g.script_run.is_some(),"original Clerk script owns greeting and receipt");assert!(g.shop.is_none());
    field082_read_text(g,"original shop introduction");let source=if repeat {"Text_MayIHelpYou"}else{match tier{1=>"TwoIsland_Text_WelcomeToShopMerchandiseLimited",2=>"TwoIsland_Text_AddedMerchandiseForLostelle",3=>"TwoIsland_Text_HopeYouGiveItYourBest",4=>"TwoIsland_Text_BringingItemsFromDistantLands",_=>panic!("tier")}};
    assert_eq!(g.native_field_message.debug()["source"],source);
    field029_drive_until(g,"original pokemart stock",|g|g.shop.is_some());
    // Independent stock rows from data/maps/TwoIsland/scripts.inc.
    let stocks: &[&[&str]]=&[
        &["GREAT_BALL","FRESH_WATER"],
        &["ULTRA_BALL","GREAT_BALL","SODA_POP","FRESH_WATER"],
        &["ULTRA_BALL","GREAT_BALL","LEMONADE","SODA_POP","FRESH_WATER","MOOMOO_MILK"],
        &["ULTRA_BALL","REPEAT_BALL","TIMER_BALL","LEMONADE","SODA_POP","FRESH_WATER","MOOMOO_MILK","LAVA_COOKIE"],
    ];
    assert_eq!(g.shop.as_ref().unwrap().stock.iter().map(String::as_str).collect::<Vec<_>>(),stocks[usize::from(tier-1)]);
    for _ in 0..100 {if g.shop.is_none(){break;}field082_tap(g,GbButton::B);}
    assert!(g.shop.is_none());field082_finish(g,"shop farewell and release");
}

#[test]
fn two_island_legacy_eager_customers_follow_the_last_visited_shop_tier_on_continue() {
    let customers = ["FLAG_HIDE_TWO_ISLAND_WOMAN", "FLAG_HIDE_TWO_ISLAND_BEAUTY",
                     "FLAG_HIDE_TWO_ISLAND_POKE_MANIAC"];
    for (tier, mask) in [(1, 0), (2, 0b001001), (3, 0b011011), (4, 0b111111)] {
        let mut game = sevii_shop_fixture(mask);
        for flag in customers { game.clear_flag(flag); }
        game.enter_map("TwoIsland", 28, 8);
        assert_eq!(game.vars.get("VAR_MAP_SCENE_TWO_ISLAND"), tier);
        let explicit = game.to_save();
        let mut raw = serde_json::to_value(&explicit).unwrap();
        raw.as_object_mut().unwrap().remove("two_island_customers_scripted");
        let legacy = SaveState::from_json(&raw.to_string()).unwrap();
        let before = legacy.to_json();
        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&legacy);
        for (index, flag) in customers.iter().enumerate() {
            let expected_hidden = usize::from(tier) < index + 2;
            assert_eq!(loaded.has_flag(flag), expected_hidden, "tier {tier}, {flag}");
            let npc = loaded.npcs.iter().find(|npc| npc.object_flag.as_deref() == Some(*flag)).unwrap();
            assert_eq!(npc.hidden, expected_hidden, "saved live customer {flag}");
            assert_eq!(npc.active, !expected_hidden, "physical slot for {flag}");
        }
        assert_eq!(legacy.to_json(), before);
        let migrated = loaded.to_save();
        loaded.load_save(&migrated);
        assert_eq!(loaded.to_save().flags, migrated.flags);
        // A current save may explicitly set different flags (including via Studio).
        loaded.load_save(&explicit);
        assert!(customers.iter().all(|flag| !loaded.has_flag(flag)));
    }
}
#[test]
fn sevii_postgame_original_shop_introductions_gate_each_expansion_and_repeat_on_same_stock() {
    let mut g=sevii_shop_fixture(0);sevii_shop_open(&mut g,1,false);assert!(g.has_flag("FLAG_TWO_ISLAND_SHOP_INTRODUCED"));
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    for tier in 2..=4 {g.enter_map("TwoIsland",28,5);g.actor.set_facing(Direction::Up);assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"),tier);sevii_shop_open(&mut g,tier,false);}
    sevii_shop_open(&mut g,4,true);let save=g.to_save();let mut loaded=FireRedGame::new("TwoIsland").unwrap();loaded.load_save(&save);sevii_shop_open(&mut loaded,4,true);
}

#[test]
fn sevii_postgame_original_hidden_berry_full_stack_remains_available_after_save() {
    // Declared spawned-item / capacity fixture. The original obtain_item.inc
    // sets the hidden flag only after successful pickup, unlike Lostelle's
    // one-shot thank-you gift. Exercise the common field script with real A.
    let flag = "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PERSIM_BERRY";
    let mut g = game_on("ThreeIsland_BerryForest", 46, 33);
    g.text_speed = 2;
    g.clear_flag(flag);
    assert!(g.bag.add("BERRY_POUCH", 1));
    assert!(g.bag.add("PERSIM_BERRY", 999));
    g.actor.set_facing(Direction::Up);
    let bag = g.bag.clone();
    let money = g.money;
    field082_tap(&mut g, GbButton::A);
    assert_eq!(g.script_run.as_ref().unwrap().label, "EventScript_HiddenItemScript");
    let text = field082_finish(&mut g, "hidden berry refuses a full stack").join(" ");
    assert!(text.contains("PERSIM BERRY") && text.contains("The BAG is full"), "{text}");
    assert_eq!(g.bag, bag);
    assert!(!g.has_flag(flag));
    assert_eq!(g.money, money);

    let mut loaded = FireRedGame::new("PalletTown").unwrap();
    loaded.load_save(&g.to_save());
    assert!(!loaded.has_flag(flag));
    assert!(loaded.bag.take("PERSIM_BERRY")); // explicit fixture capacity change
    loaded.actor.set_facing(Direction::Up);
    field082_tap(&mut loaded, GbButton::A);
    let text = field082_finish(&mut loaded, "hidden berry retry after save").join(" ");
    assert!(text.contains("PERSIM BERRY") && !text.contains("The BAG is full"), "{text}");
    assert_eq!(loaded.bag.count("PERSIM_BERRY"), 999);
    assert!(loaded.has_flag(flag));

    let mut collected = FireRedGame::new("PalletTown").unwrap();
    collected.load_save(&loaded.to_save());
    assert!(collected.has_flag(flag));
    assert!(collected.bag.take("PERSIM_BERRY"));
    collected.actor.set_facing(Direction::Up);
    field082_tap(&mut collected, GbButton::A);
    field082_finish(&mut collected, "collected berry cannot be picked twice");
    assert_eq!(collected.bag.count("PERSIM_BERRY"), 998);
    assert_eq!(collected.money, money);
}

#[test]
fn sevii_postgame_original_lostelle_berry_capacity_never_blocks_rescue_or_defers_reward() {
    // Capacity and the player's strong lead are declared fixtures. These are
    // not ordinary-play saves: without link rewards, Lostelle's first gift
    // cannot already be a 999-stack. All script and battle progress below
    // uses Game.update and actual pad input, including the level-30 Hypno.
    // Original: ThreeIsland_BerryForest/scripts.inc gives the berry, calls
    // NoRoomForBerry on failure, then unconditionally warps Lostelle home.
    for (quantity, full_items) in [(998, false), (999, false), (0, true)] {
        let mut g = game_on("ThreeIsland_BerryForest", 4, 9);
        g.text_speed = 2;
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC", "SWIFT"])];
        g.bag = firered_data::Bag::default();
        assert!(g.bag.add("BERRY_POUCH", 1));
        g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
        g.vars.set("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 1);
        let pocket = if full_items { "ITEMS" } else { "BERRY_POUCH" };
        let capacity = if full_items { 42 } else { 43 };
        let names: Vec<_> = g.items.iter()
            .filter(|item| item.pocket.as_deref() == Some(pocket))
            .take(capacity)
            .map(|item| item.name.clone())
            .collect();
        assert_eq!(names.len(), capacity);
        for name in names {
            assert!(g.bag.add(&name, if name == "IAPAPA_BERRY" { quantity } else { 1 }));
        }
        assert_eq!(g.bag.count("IAPAPA_BERRY"), quantity);
        let money = g.money;
        let bag = g.bag.clone();
        let refused = quantity == 999;
        g.actor.set_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        assert_eq!(g.script_run.as_ref().unwrap().label,
                   "ThreeIsland_BerryForest_EventScript_Lostelle");
        field029_drive_until(&mut g, "Lostelle plea before capacity branch", |g| g.battle.is_some());
        let hypno = &g.battle.as_ref().unwrap().enemy;
        assert_eq!((hypno.species.as_str(), hypno.level), ("HYPNO", 30));
        for _ in 0..12000 {
            story_battle_step(&mut g);
            if g.battle.is_none() { break; }
        }
        assert!(g.battle.is_none(), "the real Hypno encounter must finish");
        let mut text = field029_drive_until(&mut g, "berry offer and automatic reunion", |g|
            g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 3);
        text.extend(field082_finish(&mut g, "reunion releases the field"));
        let text = text.join(" ").replace('\n', " ");
        assert_eq!(text.contains("Your BERRY POUCH is full."), refused, "{text}");
        assert!(text.contains("Let's go home!"), "{text}");
        assert_eq!(g.map.name(), "TwoIsland_JoyfulGameCorner");
        assert!(g.has_flag("FLAG_RESCUED_LOSTELLE"));
        assert!(g.has_flag("FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST"));
        assert!(!g.has_flag("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE"));
        assert_eq!(g.bag.count("IAPAPA_BERRY"), quantity + u16::from(!refused));
        assert_eq!(g.money, money);
        if refused { assert_eq!(g.bag, bag); }

        let save = g.to_save();
        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&save);
        assert_eq!(loaded.bag, g.bag);
        assert!(loaded.has_flag("FLAG_RESCUED_LOSTELLE"));
        assert_eq!(loaded.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"), 3);
        // Explicit capacity change in this fixture, not a claim of an actual
        // item-use course. Lostelle's home script has no deferred berry gift.
        assert!(loaded.bag.take("IAPAPA_BERRY"));
        let count = loaded.bag.count("IAPAPA_BERRY");
        loaded.actor.set_facing(Direction::Up); // reunion's (6,6), Lostelle (6,5)
        field082_tap(&mut loaded, GbButton::A);
        assert_eq!(loaded.script_run.as_ref().unwrap().label,
                   "TwoIsland_JoyfulGameCorner_EventScript_Lostelle");
        field082_finish(&mut loaded, "Lostelle does not retry her berry gift at home");
        assert_eq!(loaded.bag.count("IAPAPA_BERRY"), count);
        loaded.enter_map("ThreeIsland_BerryForest", 4, 9);
        assert!(!on_field(&loaded).any(|n| n.script == "ThreeIsland_BerryForest_EventScript_Lostelle"));
        loaded.actor.set_facing(Direction::Up);
        field082_tap(&mut loaded, GbButton::A);
        field082_finish(&mut loaded, "rescued Lostelle cannot award again in the forest");
        assert_eq!(loaded.bag.count("IAPAPA_BERRY"), count);
    }
}

#[test]
fn sevii_postgame_original_lostelle_moon_stone_full_stack_defers_reward_across_save() {
    // Isolate the original father's reward branch after the rescue. Capacity
    // is a fixture; dialogue, item consumption, receipt and retry are scripted.
    let mut g = game_on("TwoIsland_JoyfulGameCorner", 5, 6);
    g.vars.set("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 3);
    g.set_flag("FLAG_RESCUED_LOSTELLE");
    g.bag.add("METEORITE", 1);
    let max = firered_data::items::MAX_ITEM_QUANTITY;
    g.bag.add("MOON_STONE", max);
    g.actor.set_facing(Direction::Up);
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "meteorite delivery with no room for the reward");
    assert_eq!(g.bag.count("METEORITE"), 0);
    assert_eq!(g.bag.count("MOON_STONE"), max);
    assert!(g.has_flag("FLAG_NO_ROOM_FOR_JOYFUL_GAME_CORNER_MOON_STONE"));
    assert!(!g.has_flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER"));
    assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"), 2);

    let save = g.to_save();
    let mut loaded = FireRedGame::new("PalletTown").unwrap();
    loaded.load_save(&save);
    assert_eq!(loaded.map.name(), "TwoIsland_JoyfulGameCorner");
    assert!(loaded.bag.take("MOON_STONE")); // make one slot in the reward stack
    field082_tap(&mut loaded, GbButton::A);
    let text = field082_finish(&mut loaded, "deferred reward after cold load").join(" ");
    assert!(text.contains("MOON STONE"), "{text}");
    assert!(!text.contains("METEORITE"), "delivery must not repeat: {text}");
    assert_eq!(loaded.bag.count("MOON_STONE"), max);
    assert_eq!(loaded.bag.count("METEORITE"), 0);
    assert!(loaded.has_flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER"));

    // The receipt moves the father on map entry and must prevent another gift
    // even after capacity is available and the save is loaded again.
    let mut completed = FireRedGame::new("PalletTown").unwrap();
    completed.load_save(&loaded.to_save());
    completed.enter_map("TwoIsland", 39, 10);
    completed.enter_map("TwoIsland_JoyfulGameCorner", 6, 4);
    completed.actor.set_facing(Direction::Up); // across the counter after re-entry
    assert_eq!(completed.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"), 4);
    assert!(completed.bag.take("MOON_STONE"));
    field082_tap(&mut completed, GbButton::A);
    field082_finish(&mut completed, "completed reward is not granted twice");
    assert_eq!(completed.bag.count("MOON_STONE"), max - 1);
}
