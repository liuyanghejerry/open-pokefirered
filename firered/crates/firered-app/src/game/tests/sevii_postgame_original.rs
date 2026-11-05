const SEVII_NUGGET_FLAG: &str = "FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL";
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
fn sevii_postgame_original_shop_introductions_gate_each_expansion_and_repeat_on_same_stock() {
    let mut g=sevii_shop_fixture(0);sevii_shop_open(&mut g,1,false);assert!(g.has_flag("FLAG_TWO_ISLAND_SHOP_INTRODUCED"));
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    for tier in 2..=4 {g.enter_map("TwoIsland",28,5);g.actor.set_facing(Direction::Up);assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"),tier);sevii_shop_open(&mut g,tier,false);}
    sevii_shop_open(&mut g,4,true);let save=g.to_save();let mut loaded=FireRedGame::new("TwoIsland").unwrap();loaded.load_save(&save);sevii_shop_open(&mut loaded,4,true);
}
