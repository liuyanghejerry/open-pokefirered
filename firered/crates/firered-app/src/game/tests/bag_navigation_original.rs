// Controlled integration fixtures, not genuine-save progress proof. Native
// screen callbacks own navigation; no position setters after opening them.
fn bag_nav_fixture()->FireRedGame {
    let mut g=game_on("CeruleanCity_Mart",2,4);
    g.bag=firered_data::Bag::default();
    for pocket in ["ITEMS","TM_CASE","BERRY_POUCH"] {
        let names:Vec<_>=g.items.iter().filter(|i|i.pocket.as_deref()==Some(pocket)&&i.price>0)
            .take(12).map(|i|i.name.clone()).collect();
        for name in names {assert!(g.bag.add(&name,2));}
    }
    g
}
fn bag_nav_open_sell(g:&mut FireRedGame) {
    if g.shop.is_none() {
        press(g,GbButton::Up);press(g,GbButton::A);
        field029_drive_until(g,"clerk for navigation fixture",|g|g.shop.is_some());
    }
    press(g,GbButton::Down);press(g,GbButton::A);shop_sale_wait_ready(g);
}
fn bag_nav_container(g:&mut FireRedGame,name:&str) {
    while g.bag_menu_memory.pocket!=1 {
        press(g,if g.bag_menu_memory.pocket<1 {GbButton::Right}else{GbButton::Left});shop_sale_wait_ready(g);
    }
    let names:Vec<_>=g.bag.slots.iter().filter(|(n,_)|g.items.get(n).and_then(|i|i.pocket.as_deref())==Some("KEY_ITEMS"))
        .map(|(n,_)|n.as_str()).collect();
    let target=names.iter().position(|n|*n==name).unwrap();
    for _ in 0..30 {
        let p=g.bag_menu_memory.main[1];let cursor=usize::from(p.row+p.scroll);
        if cursor==target {break;}
        press(g,if cursor<target {GbButton::Down}else{GbButton::Up});
    }
    press(g,GbButton::A);shop_sale_wait_ready(g);
}
fn bag_nav_close_sell(g:&mut FireRedGame) {
    press(g,GbButton::B);
    field029_wait_until(g,"return to clerk",|g|g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::Entry);
}

#[test]
fn bag_navigation_tm_and_berry_keep_scrolled_positions_across_fresh_shop_inventory() {
    for (name,tm) in [("TM_CASE",true),("BERRY_POUCH",false)] {
        let mut g=bag_nav_fixture();bag_nav_open_sell(&mut g);bag_nav_container(&mut g,name);
        for _ in 0..10 {press(&mut g,GbButton::Down);}
        let before=if tm {g.bag_menu_memory.tm}else{g.bag_menu_memory.berry};
        assert_eq!(before.row+before.scroll,10);assert!(before.scroll>0);
        let bag_before=g.bag.slots.clone();let money=g.money;
        press(&mut g,GbButton::B);shop_sale_wait_ready(&mut g);
        bag_nav_close_sell(&mut g);bag_nav_open_sell(&mut g);bag_nav_container(&mut g,name);
        assert_eq!(if tm {g.bag_menu_memory.tm}else{g.bag_menu_memory.berry},before);
        let d=g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug();
        if tm {assert_eq!(d["tm"]["leaf"]["row"],before.row);assert_eq!(d["tm"]["leaf"]["scroll"],before.scroll);}
        else {assert_eq!(d["resources"]["pouch_row"],before.row);assert_eq!(d["resources"]["pouch_scroll"],before.scroll);}
        assert_eq!((g.bag.slots.clone(),g.money),(bag_before,money));
    }
}

#[test]
fn bag_navigation_shop_loader_sanitizes_nonvisible_pockets_before_switching() {
    use crate::storage_item_bag::BagPosition;
    let mut g=bag_nav_fixture();
    g.bag_menu_memory.main[1]=BagPosition {row:5,scroll:90};
    g.bag_menu_memory.main[2]=BagPosition {row:5,scroll:90};
    bag_nav_open_sell(&mut g);
    // Original CalculateInitialCursorPosAndItemsAbove visits all3 pockets.
    // KEY ITEMS has2 containers +CANCEL; BALLS only CANCEL in this fixture.
    assert_eq!(g.bag_menu_memory.main[1],BagPosition {row:2,scroll:0});
    assert_eq!(g.bag_menu_memory.main[2],BagPosition {row:0,scroll:0});
    press(&mut g,GbButton::Right);shop_sale_wait_ready(&mut g);
    let d=g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug();
    assert_eq!(d["resources"]["bag_row"][1],2);assert_eq!(d["resources"]["bag_scroll"][1],0);
}

#[test]
fn bag_navigation_shop_and_party_share_last_pocket_and_rows_without_callback_leaks() {
    let mut g=bag_nav_fixture();bag_nav_open_sell(&mut g);
    for _ in 0..10 {press(&mut g,GbButton::Down);}
    let items_position=g.bag_menu_memory.main[0];assert_eq!(items_position.row+items_position.scroll,10);
    press(&mut g,GbButton::Right);shop_sale_wait_ready(&mut g);press(&mut g,GbButton::Down);
    let key_position=g.bag_menu_memory.main[1];bag_nav_close_sell(&mut g);
    press(&mut g,GbButton::B);
    field029_drive_until(&mut g,"clerk farewell",|g|g.script_run.is_none()&&g.dialogue.is_none());
    bag_nav_open_sell(&mut g);
    assert_eq!(g.bag_menu_memory.pocket,1);assert_eq!(g.bag_menu_memory.main[0],items_position);
    bag_nav_close_sell(&mut g);press(&mut g,GbButton::B);
    field029_drive_until(&mut g,"second farewell",|g|g.script_run.is_none()&&g.dialogue.is_none());
    // Start the actual Party GIVE callback; the START shell's default Bag tab
    // must not overwrite the shared last KEY ITEMS pocket.
    g.menu=Some(g.new_start_menu());g.menu.as_mut().unwrap().state=crate::battle::MenuState::Party;
    g.begin_native_party_select_bag(0,&InputState::new());
    field029_wait_until(&mut g,"Party native Bag ready",|g| {
        let d=g.debug_server_state()["native_party_bag_parent"].clone();
        d["ready"]==true&&d["callback"]=="RunBag"
    });
    assert_eq!(g.bag_menu_memory.pocket,1);assert_eq!(g.bag_menu_memory.main[1],key_position);
    assert_eq!(g.native_party_bag_parent.as_ref().unwrap().core.context.bag.location,crate::party_bag_parent::BagLocation::Party);
    assert_eq!(g.native_party_bag_parent.as_ref().unwrap().core.context.bag.callback,crate::party_bag_parent::Callback::GiveHoldItem);
}

#[test]
fn bag_navigation_is_runtime_only_and_resets_on_cold_load_and_new_game() {
    let mut g=bag_nav_fixture();let save=g.to_save();
    g.bag_menu_memory.pocket=2;g.bag_menu_memory.tm=crate::storage_item_bag::BagPosition {row:4,scroll:3};
    assert_eq!(g.to_save().to_json(),save.to_json(),"cursor globals must not enter the save payload");
    g.load_save(&save);assert_eq!(g.bag_menu_memory,Default::default());
    g.bag_menu_memory.berry=crate::storage_item_bag::BagPosition {row:3,scroll:5};
    g.start_intro_with_backdrop(0);assert_eq!(g.bag_menu_memory,Default::default());
}

#[test]
fn bag_navigation_sale_rebuild_publishes_clamped_position_before_receipt_ack() {
    use crate::storage_item_bag::BagPosition;
    for container in ["Bag", "Tm", "Pouch"] {
        let mut g=bag_nav_fixture();bag_nav_open_sell(&mut g);
        match container {
            "Tm"=>bag_nav_container(&mut g,"TM_CASE"),
            "Pouch"=>bag_nav_container(&mut g,"BERRY_POUCH"),
            _=>{},
        }
        for _ in 0..11 {press(&mut g,GbButton::Down);}
        let position=|g:&FireRedGame|match container {
            "Tm"=>g.bag_menu_memory.tm,"Pouch"=>g.bag_menu_memory.berry,
            _=>g.bag_menu_memory.main[0],
        };
        let before=position(&g);assert_eq!(before.row+before.scroll,11);
        press(&mut g,GbButton::A);
        // TM CASE installs its selected task first and delegates on the next callback.
        field029_wait_until(&mut g,"selected sale task",|g|g.shop.as_ref().unwrap().prompt.is_some());
        shop_sale_wait_text(&mut g);
        let selected=g.shop.as_ref().unwrap().prompt.as_ref().unwrap().item.clone();
        assert_eq!(g.bag.count(&selected),2);
        press(&mut g,GbButton::Up); // Sell the entire last physical stack.
        press(&mut g,GbButton::A);shop_sale_wait_text(&mut g);
        press(&mut g,GbButton::A);shop_sale_wait_text(&mut g);
        assert_eq!(g.bag.count(&selected),0);
        let shop=g.shop.as_ref().unwrap();assert!(shop.await_ack);
        let d=shop.inventory.as_ref().unwrap().debug();
        let number=|v:&serde_json::Value|v.as_u64().unwrap() as u16;
        let actual=match container {
            "Tm"=>BagPosition {row:number(&d["tm"]["leaf"]["row"]),scroll:number(&d["tm"]["leaf"]["scroll"])},
            "Pouch"=>BagPosition {row:number(&d["resources"]["pouch_row"]),scroll:number(&d["resources"]["pouch_scroll"])},
            _=>BagPosition {row:number(&d["resources"]["bag_row"][0]),scroll:number(&d["resources"]["bag_scroll"][0])},
        };
        assert_ne!(actual,before,"removing the final row must clamp {container}'s scroll");
        assert_eq!(position(&g),actual,"{container}: original finalization publishes positions before ACK or another callback");
    }
}
