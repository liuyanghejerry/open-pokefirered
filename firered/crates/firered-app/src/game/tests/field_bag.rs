// Controlled fixtures; real START input, native callbacks and ordinary item effects.
fn field_bag_fixture()->FireRedGame{
    let mut g=game_on("PalletTown_PlayersHouse_2F",7,5);g.text_speed=2;
    g.party=vec![Mon::new(&g.pokedex,"SQUIRTLE",15,&["TACKLE"])];
    g.bag=firered_data::Bag::default();
    for (name,count) in [("POTION",3),("ANTIDOTE",2),("POKE_BALL",5),("TM03",1),("ORAN_BERRY",2)]{assert!(g.bag.add(name,count));}
    g
}
fn field_bag_state(g:&FireRedGame)->serde_json::Value{g.debug_server_state()["native_party_bag_parent"].clone()}
fn field_bag_ready(g:&mut FireRedGame){tm_field_wait(g,"native field Bag ready",|g|{let h=field_bag_state(g);h["field_bag"]["stage"]=="Active"&&h["callback"]=="RunBag"&&h["task"]=="BagInput"&&h["ready"]==true});}
fn field_bag_root(g:&mut FireRedGame){
    if g.menu.is_none() { press(g,GbButton::Start); }
    tm_field_wait(g,"START ready",|g|{let d=g.debug_server_state();d["menu"]["state"]=="root"&&d["menu"]["locked"]==false});
    menu_cursor_to(g,"BAG");press(g,GbButton::A);field_bag_ready(g);
}
fn field_bag_pocket(g:&mut FireRedGame,pocket:u8){
    for _ in 0..4{let current=field_bag_state(g)["bag_pocket"].as_u64().unwrap()as u8;if current==pocket{return;}press(g,if current<pocket{GbButton::Right}else{GbButton::Left});field_bag_ready(g);}
    panic!("pocket {pocket}");
}
fn field_bag_select(g:&mut FireRedGame,name:&str){
    let wanted=g.items.get(name).unwrap().pocket.as_deref().unwrap().to_string();let pocket=["ITEMS","KEY_ITEMS","POKE_BALLS"].iter().position(|p|*p==wanted).unwrap()as u8;
    field_bag_pocket(g,pocket);let index=g.bag.slots.iter().filter(|(n,q)|*q>0&&g.items.get(n).and_then(|i|i.pocket.as_deref())==Some(wanted.as_str())).position(|(n,_)|n==name).unwrap();
    for _ in 0..40{let h=field_bag_state(g);let current=(h["bag_row"][pocket as usize].as_u64().unwrap()+h["bag_scroll"][pocket as usize].as_u64().unwrap())as usize;if current==index{break;}press(g,if current<index{GbButton::Down}else{GbButton::Up});}
    press(g,GbButton::A);tm_field_wait(g,"Bag context",|g|field_bag_state(g)["field_bag"]["panel"]=="Context");
}
fn field_bag_choice(g:&mut FireRedGame,name:&str){
    let choices=field_bag_state(g)["field_bag"]["choices"].as_array().unwrap().clone();let target=choices.iter().position(|s|s==name).unwrap();
    for _ in 0..8{let cur=field_bag_state(g)["field_bag"]["cursor"].as_u64().unwrap()as usize;if cur==target{break;}press(g,if cur<target{GbButton::Down}else{GbButton::Up});}press(g,GbButton::A);
}
#[test]
fn field_bag_start_owns_three_nonwrapping_pockets_and_returns_to_start(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],0);
    press(&mut g,GbButton::Left);field_bag_ready(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],0);
    field_bag_pocket(&mut g,2);press(&mut g,GbButton::Right);field_bag_ready(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],2);
    field_bag_pocket(&mut g,1);press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"Bag exit to START",|g|g.native_party_bag_parent.is_none()&&g.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Root));
    let m=g.menu.as_ref().unwrap();assert_eq!(m.root_items()[m.cursor],"BAG");
    field_bag_root(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],1);
}
#[test]
fn field_bag_toss_receipt_defers_inventory_until_ab_and_clamps_list(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"POTION");field_bag_choice(&mut g,"TOSS");
    assert_eq!(field_bag_state(&g)["field_bag"]["panel"],"Quantity");press(&mut g,GbButton::Up);assert_eq!(field_bag_state(&g)["field_bag"]["quantity"],2);
    press(&mut g,GbButton::A);assert_eq!(field_bag_state(&g)["field_bag"]["panel"],"Confirm");press(&mut g,GbButton::A);
    assert_eq!(field_bag_state(&g)["field_bag"]["panel"],"Receipt");assert_eq!(g.bag.count("POTION"),3);
    press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(g.bag.count("POTION"),1);
    field_bag_select(&mut g,"POTION");field_bag_choice(&mut g,"TOSS");assert_eq!(field_bag_state(&g)["field_bag"]["panel"],"Confirm");press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(g.bag.count("POTION"),1);
}
#[test]
fn field_bag_register_and_deselect_keep_same_key_row(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"TM_CASE");field_bag_choice(&mut g,"REGISTER");field_bag_ready(&mut g);assert_eq!(g.registered_item.as_deref(),Some("TM_CASE"));
    let row=g.bag_menu_memory.main[1];field_bag_select(&mut g,"TM_CASE");assert_eq!(field_bag_state(&g)["field_bag"]["choices"],serde_json::json!(["OPEN","DESELECT","CANCEL"]));
    field_bag_choice(&mut g,"DESELECT");field_bag_ready(&mut g);assert_eq!(g.registered_item,None);assert_eq!(g.bag_menu_memory.main[1],row);
}
#[test]
fn field_bag_select_moves_within_one_pocket_and_cancel_changes_no_inventory(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);let before=g.bag.slots.clone();
    press(&mut g,GbButton::Select);tm_field_wait(&mut g,"moving",|g|field_bag_state(g)["field_bag"]["panel"]=="Moving");
    press(&mut g,GbButton::Down);press(&mut g,GbButton::Down);press(&mut g,GbButton::A);field_bag_ready(&mut g);
    let items:Vec<_>=g.bag.slots.iter().filter(|(n,_)|g.items.get(n).and_then(|i|i.pocket.as_deref())==Some("ITEMS")).map(|(n,_)|n.as_str()).collect();assert_eq!(items,vec!["ANTIDOTE","POTION"]);
    let mut a=g.bag.slots.clone();let mut b=before;a.sort();b.sort();assert_eq!(a,b);
    press(&mut g,GbButton::Select);tm_field_wait(&mut g,"moving cancel",|g|field_bag_state(g)["field_bag"]["panel"]=="Moving");let before=g.bag.slots.clone();press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(g.bag.slots,before);
}
#[test]
fn field_bag_tm_container_returns_through_native_bag_loader(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"TM_CASE");field_bag_choice(&mut g,"OPEN");tm_field_ready(&mut g);
    assert_eq!(field_bag_state(&g)["field_bag"]["stage"],"Container");press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],1);
    assert!(field_bag_state(&g)["field_tm"].is_null());assert_eq!(g.bag.count("TM03"),1);
}
#[test]
fn field_bag_give_cancel_reopens_native_field_list(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"POTION");field_bag_choice(&mut g,"GIVE");
    tm_field_wait(&mut g,"normal GIVE picker",|g|field_bag_state(g)["callback"]=="RunParty"&&field_bag_state(g)["ready"]==true);press(&mut g,GbButton::B);field_bag_ready(&mut g);
    assert_eq!(g.bag.count("POTION"),3);assert_eq!(g.party[0].held_item,None);assert_eq!(field_bag_state(&g)["bag_pocket"],0);
}
#[test]
fn field_bag_medicine_target_and_return_preserve_field_owner(){
    let mut g=field_bag_fixture();g.party[0].status=Some(firered_data::StatusCondition::Poison);field_bag_root(&mut g);field_bag_select(&mut g,"ANTIDOTE");field_bag_choice(&mut g,"USE");
    medicine_picker(&mut g);press(&mut g,GbButton::A);
    assert!(g.party[0].status.is_some());assert_eq!(g.bag.count("ANTIDOTE"),2);
    medicine_skip(&mut g);assert_eq!(g.party[0].status,None);assert_eq!(g.bag.count("ANTIDOTE"),1);
    medicine_ack(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],0);
}

#[test]
fn field_bag_berry_pouch_cancel_rebuilds_native_field_bag(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"BERRY_POUCH");field_bag_choice(&mut g,"OPEN");
    tm_field_wait(&mut g,"field pouch",|g|g.pouch.is_some()&&g.native_field_bag_yields());
    press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(g.bag.count("ORAN_BERRY"),2);assert_eq!(field_bag_state(&g)["bag_pocket"],1);
}
#[test]
fn field_bag_berry_give_keeps_outer_field_callback_and_returns_after_pouch(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"BERRY_POUCH");field_bag_choice(&mut g,"OPEN");
    tm_field_wait(&mut g,"field pouch",|g|g.pouch.is_some()&&g.native_field_bag_yields());press(&mut g,GbButton::A);
    tm_field_wait(&mut g,"pouch action",|g|g.pouch.as_ref().is_some_and(|p|matches!(p.stage,PouchStage::Menu{..})));
    press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
    tm_field_wait(&mut g,"pouch GIVE",|g|field_bag_state(g)["callback"]=="RunParty"&&field_bag_state(g)["ready"]==true);press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"pouch callback restored",|g|g.pouch.is_some()&&g.native_field_bag_yields());press(&mut g,GbButton::B);field_bag_ready(&mut g);
    assert_eq!(g.bag.count("ORAN_BERRY"),2);assert_eq!(g.party[0].held_item,None);assert_eq!(field_bag_state(&g)["bag_pocket"],1);
}
#[test]
fn field_bag_tm_teaching_returns_to_tm_then_native_key_pocket(){
    let mut g=field_bag_fixture();field_bag_root(&mut g);field_bag_select(&mut g,"TM_CASE");field_bag_choice(&mut g,"OPEN");tm_field_ready(&mut g);
    tm_field_action(&mut g,0);tm_field_picker(&mut g);press(&mut g,GbButton::A);tm_field_ack_to_list(&mut g);
    assert_eq!(g.party[0].moves[1].0,"WATER_PULSE");assert_eq!(g.bag.count("TM03"),0);
    press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(field_bag_state(&g)["bag_pocket"],1);
}

#[test]
fn field_bag_berry_position_survives_both_bag_reopenings(){
    let mut g=field_bag_fixture();assert!(g.bag.add("RAZZ_BERRY",2));field_bag_root(&mut g);field_bag_select(&mut g,"BERRY_POUCH");field_bag_choice(&mut g,"OPEN");
    tm_field_wait(&mut g,"pouch first",|g|g.pouch.is_some()&&g.native_field_bag_yields());press(&mut g,GbButton::Down);assert_eq!(g.pouch.as_ref().unwrap().cursor,1);
    press(&mut g,GbButton::B);field_bag_ready(&mut g);assert_eq!(g.bag_menu_memory.berry.row,1);
    field_bag_select(&mut g,"BERRY_POUCH");field_bag_choice(&mut g,"OPEN");tm_field_wait(&mut g,"pouch second",|g|g.pouch.is_some()&&g.native_field_bag_yields());assert_eq!(g.pouch.as_ref().unwrap().cursor,1);
}

#[test]
fn field_bag_bike_use_waits_for_field_reload_and_closes_start(){
    let mut g=field_bag_fixture();g.enter_map("PalletTown",12,10);assert!(g.bag.add("BICYCLE",1));field_bag_root(&mut g);field_bag_select(&mut g,"BICYCLE");field_bag_choice(&mut g,"USE");
    assert!(!g.bike_riding);tm_field_wait(&mut g,"bike field callback",|g|g.native_party_bag_parent.is_none());
    assert!(g.bike_riding);assert!(g.menu.is_none());assert_eq!(g.bag.count("BICYCLE"),1);
}

#[test]
fn field_bag_device_pages_with_empty_party_keep_saved_bag_callback(){
    for (name,state) in [("TOWN_MAP",crate::battle::MenuState::TownMap),("FAME_CHECKER",crate::battle::MenuState::Fame)] {
        let mut g=field_bag_fixture();g.party.clear();assert!(g.bag.add(name,1));field_bag_root(&mut g);
        field_bag_select(&mut g,name);let before=g.bag.slots.clone();field_bag_choice(&mut g,"USE");
        tm_field_wait(&mut g,"device child owns input",|g|g.native_field_bag_yields()&&g.menu.as_ref().is_some_and(|m|m.state==state));
        if state == crate::battle::MenuState::TownMap {
            tm_field_wait(&mut g, "Town Map unfolded", |g| g.menu.as_ref().and_then(|m| m.native_fly_map.as_ref()).is_some_and(|map| map.ready()));
        } else {
            idle_frames(&mut g, 60);
        }
        assert_eq!(g.menu.as_ref().unwrap().state,state);assert!(g.native_party_bag_parent.is_some());
        press(&mut g,GbButton::B);field_bag_ready(&mut g);
        assert_eq!(field_bag_state(&g)["bag_pocket"],1);assert_eq!(g.bag.slots,before);assert!(g.party.is_empty());
    }
}

#[test]
fn field_bag_repel_waits_for_sound_and_uses_native_pause_printer(){
    for (name,steps) in [("REPEL",100),("SUPER_REPEL",200),("MAX_REPEL",250)] {
        let mut g=field_bag_fixture();g.party.clear();g.player_name="RED".into();g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");assert!(g.bag.add(name,2));field_bag_root(&mut g);
        field_bag_select(&mut g,name);field_bag_choice(&mut g,"USE");
        assert_eq!(field_bag_state(&g)["field_bag"]["stage"],"RepelWait");assert_eq!(g.repel_steps,0);assert_eq!(g.bag.count(name),2);
        assert!(field_bag_used_item_events(&g).is_empty());
        press(&mut g,GbButton::B);press(&mut g,GbButton::A);assert_eq!(g.bag.count(name),2);assert_eq!(g.repel_steps,0);
        tm_field_wait(&mut g,"Repel sound finishes",|g|field_bag_state(g)["task"]=="BagWaitMessage");
        assert_eq!(g.repel_steps,steps);assert_eq!(g.bag.count(name),1);
        let id=g.items.iter().position(|i|i.name==name).unwrap()as u16;
        tm_field_wait(&mut g,"message frame published by VBlank",|g|field_bag_state(g)["resources"]["published_bag"]["message_visible"]==true);
        let visible=field_bag_state(&g)["resources"]["published_bag"]["rows"].clone();
        assert!(visible.as_array().unwrap().iter().any(|row|row==&serde_json::json!([id,2])),"message retains original ListMenu quantity until its return callback");
        assert_eq!(field_bag_state(&g)["resources"]["published_bag"]["message_visible"],true,"list retention must not suppress the new message frame");
        let expected_event=firered_data::quest_log::UsedItem{item:id,species:0xffff,param:0xffff};
        assert_eq!(field_bag_used_item_events(&g),vec![expected_event]);
        let h=field_bag_state(&g);let raw:Vec<u8>=serde_json::from_value(h["resources"]["printer"]["raw"].clone()).unwrap();
        let display=g.items.display_name(name);let mut expected=firered_data::quest_log::text::encode_name(&format!("RED used the\n{display}."));expected.pop();expected.extend([252,9,255]);assert_eq!(raw,expected);
        tm_field_wait(&mut g,"native PAUSE_UNTIL_PRESS",|g|field_bag_state(g)["resources"]["printer"]["state"]=="Wait");
        press(&mut g,GbButton::B);for _ in 0..8{g.update(&InputState::new());}
        assert_eq!(field_bag_state(&g)["task"],"BagWaitMessage","B releases pause but cannot dismiss Bag's A-only callback");
        press(&mut g,GbButton::A);field_bag_ready(&mut g);assert_eq!(g.repel_steps,steps);
        let visible=field_bag_state(&g)["resources"]["published_bag"]["rows"].clone();
        assert!(visible.as_array().unwrap().iter().any(|row|row==&serde_json::json!([id,1])),"acknowledgement rebuilds ListMenu");
        field_bag_select(&mut g,name);field_bag_choice(&mut g,"USE");assert_eq!(field_bag_state(&g)["task"],"BagWaitMessage");assert_eq!(g.bag.count(name),1);assert_eq!(g.repel_steps,steps);
        let raw:Vec<u8>=serde_json::from_value(field_bag_state(&g)["resources"]["printer"]["raw"].clone()).unwrap();
        let mut expected=firered_data::quest_log::text::encode_name("But the effects of a REPEL\nlingered from earlier.");expected.pop();expected.extend([252,9,255]);assert_eq!(raw,expected);
        assert_eq!(field_bag_used_item_events(&g),vec![expected_event],"refusal does not record a second use");
    }
}

fn field_bag_used_item_events(g:&FireRedGame)->Vec<firered_data::quest_log::UsedItem>{
    g.quest_log.scenes().iter().flat_map(|scene|firered_data::quest_log::decode_script(scene.script()).commands)
        .filter_map(|c|match c{firered_data::quest_log::Command::Event{header,payloads,..}if header&0xfff==firered_data::quest_log::USED_ITEM_EVENT=>Some(payloads),_=>None})
        .flatten().filter_map(|p|firered_data::quest_log::UsedItem::from_payload(&p)).collect()
}

#[test]
fn field_bag_final_repel_returns_to_empty_native_item_list(){
    let mut g=field_bag_fixture();g.bag=firered_data::Bag::default();assert!(g.bag.add("REPEL",1));field_bag_root(&mut g);
    field_bag_select(&mut g,"REPEL");field_bag_choice(&mut g,"USE");
    tm_field_wait(&mut g,"used last Repel",|g|field_bag_state(g)["task"]=="BagWaitMessage");assert_eq!(g.bag.count("REPEL"),0);
    for _ in 0..120{g.update(&InputState::new());}press(&mut g,GbButton::A);for _ in 0..8{g.update(&InputState::new());}press(&mut g,GbButton::A);field_bag_ready(&mut g);
    assert_eq!(field_bag_state(&g)["bag_row"][0],0);assert_eq!(field_bag_state(&g)["bag_scroll"][0],0);assert_eq!(g.repel_steps,100);
    press(&mut g,GbButton::A);tm_field_wait(&mut g,"empty CANCEL returns START",|g|g.native_party_bag_parent.is_none()&&g.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Root));
}

#[test]
fn field_bag_escape_rope_defers_consumption_to_field_and_warps_out(){
    let mut g=field_bag_fixture();
    g.player_name="RED".into();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.set_escape_warp("Route4",-1,19,6);
    assert!(g.bag.add("ESCAPE_ROPE",2));
    // 1. Disallowed indoor map: Oak refusal inside Bag, no item spent, no Quest Log event.
    field_bag_root(&mut g);
    field_bag_select(&mut g,"ESCAPE_ROPE");
    field_bag_choice(&mut g,"USE");
    assert_eq!(field_bag_state(&g)["task"],"BagWaitMessage");
    assert_eq!(g.bag.count("ESCAPE_ROPE"),2);
    assert!(field_bag_used_item_events(&g).is_empty());
    tm_field_wait(&mut g,"Oak refusal pause",|g|field_bag_state(g)["resources"]["printer"]["state"]=="Wait");
    press(&mut g,GbButton::A);
    field_bag_ready(&mut g);
    press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"Bag exit to START",|g|g.native_party_bag_parent.is_none());
    press(&mut g,GbButton::B);

    // 2. Allowed dungeon map (MtMoon_1F -> Route4): item consumed only on field callback, then rope_task warps out.
    g.enter_map("MtMoon_1F",5,5);
    g.set_escape_warp("Route4",-1,19,6);
    let rope_id=g.items.iter().position(|i|i.name=="ESCAPE_ROPE").unwrap() as u16;
    let section=firered_data::quest_log::native_map_section("MtMoon_1F").unwrap();
    field_bag_root(&mut g);
    field_bag_select(&mut g,"ESCAPE_ROPE");
    field_bag_choice(&mut g,"USE");
    tm_field_wait(&mut g,"Bag returning to field",|g|field_bag_state(g)["field_bag"]["stage"]=="Returning");
    assert_eq!(g.bag.count("ESCAPE_ROPE"),2,"ItemUseOnFieldCB_EscapeRope removes item after returning to field");
    assert_eq!(field_bag_used_item_events(&g),vec![firered_data::quest_log::UsedItem{item:rope_id,species:0xffff,param:section}]);
    tm_field_wait(&mut g,"Escape Rope field message",|g|g.native_party_bag_parent.is_none());
    assert_eq!(g.bag.count("ESCAPE_ROPE"),1);
    assert!(g.rope_item_pending && g.dialogue.is_some());
    finish_rope_for_test(&mut g);
    assert_eq!(g.map.name(),"Route4");
    assert_eq!(g.actor.tile(),(19,6));
}
