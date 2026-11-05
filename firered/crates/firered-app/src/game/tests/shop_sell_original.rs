// Controlled fixtures; all menu actions below use real pad input and callbacks.
fn shop_sale_open() -> FireRedGame {
    let mut g = game_on("CeruleanCity_Mart", 2, 4);
    press(&mut g, GbButton::Up); press(&mut g, GbButton::A);
    field029_drive_until(&mut g, "clerk shop entry", |g| g.shop.is_some());
    press(&mut g, GbButton::Down); press(&mut g, GbButton::A);
    shop_sale_wait_ready(&mut g);
    g
}
fn shop_sale_wait_ready(g: &mut FireRedGame) {
    field029_wait_until(g, "native shop inventory loader", |g|
        g.shop.as_ref().is_some_and(|s| s.inventory.as_ref().is_some_and(|i| i.ready())
            && s.sell_windows.debug()["pending"] == false));
}
fn shop_sale_wait_text(g: &mut FireRedGame) {
    field029_wait_until(g, "native sale printer callback", |g|
        g.shop.as_ref().is_some_and(|s|s.sell_text.is_none()));
}
fn shop_sale_capture(g: &mut FireRedGame, phase: &str) {
    if let Ok(folder) = std::env::var("FRLG_SELL_CAPTURE_DIR") {
        // Capture the published display after its IRQ, not a pending CPU write.
        idle_frames(g,1);
        let folder = std::path::PathBuf::from(folder); std::fs::create_dir_all(&folder).unwrap();
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb); fb.save_png(&folder.join(format!("{phase}.png"))).unwrap();
    }
}
fn shop_sale_receipt_commits_after_printing_and_keeps_the_bag() {
    let mut g = shop_sale_open();
    shop_sale_capture(&mut g, "bag");
    let money = g.money; let count = g.bag.count("POTION");
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    let p = g.shop.as_ref().unwrap().prompt.as_ref().unwrap();
    assert_eq!((p.item.as_str(),p.qty,p.max,p.confirm),("POTION",1,3,false));
    press(&mut g, GbButton::Up); // quantity2
    shop_sale_capture(&mut g, "quantity");
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    shop_sale_capture(&mut g, "confirm");
    press(&mut g, GbButton::A); // YES starts receipt; no eager sale
    assert_eq!((g.money,g.bag.count("POTION")),(money,count));
    assert_eq!(g.shop.as_ref().unwrap().sell_text,Some(shop_menu::SellText::Receipt));
    idle_frames(&mut g, 2);
    assert_eq!((g.money,g.bag.count("POTION")),(money,count));
    shop_sale_wait_text(&mut g);
    assert_eq!((g.money,g.bag.count("POTION")),(money+300,count-2));
    assert!(g.shop.as_ref().unwrap().await_ack);
    shop_sale_capture(&mut g, "receipt");
    press(&mut g, GbButton::B); shop_sale_wait_ready(&mut g);
    assert!(g.shop.as_ref().unwrap().prompt.is_none());
    assert!(g.shop.as_ref().unwrap().sell_printer.is_none());
    shop_sale_capture(&mut g, "after-sale");
    // One potion remains, so the next selection skips quantity.
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    assert!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().confirm);
    press(&mut g, GbButton::B); shop_sale_wait_ready(&mut g);
    assert!(g.shop.as_ref().unwrap().prompt.is_none(), "confirmation B returns to bag");
    assert_eq!(g.bag.count("POTION"),1);
}
#[test]
fn shop_sale_cancel_quantity_and_no_restore_inventory_without_transaction() {
    let mut g = shop_sale_open(); let before = (g.money,g.bag.slots.clone());
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g, GbButton::B); shop_sale_wait_ready(&mut g);
    assert!(g.shop.as_ref().unwrap().prompt.is_none());
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g, GbButton::Down); press(&mut g, GbButton::A);
    shop_sale_wait_ready(&mut g);
    assert!(g.shop.as_ref().unwrap().prompt.is_none(), "NO returns to bag, not quantity");
    assert_eq!((g.money,g.bag.slots.clone()), before);
}
#[test]
fn shop_sale_key_items_remain_visible_and_zero_price_is_rejected() {
    let mut g = shop_sale_open();
    g.bag.add("BICYCLE",1); // controlled unsellable key-item fixture
    // Native pocket order ITEMS, KEY ITEMS, POKE BALLS.
    press(&mut g, GbButton::Right); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["resources"]["bag_pocket"],1);
    let before = (g.money,g.bag.slots.clone());
    press(&mut g, GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().sell_text,Some(shop_menu::SellText::Reject));
    assert!(g.shop.as_ref().unwrap().prompt.is_some());
    // Native PAUSE_UNTIL_PRESS owns an acknowledgement at the end.
    idle_frames(&mut g, 800);
    assert!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_money"].is_null(),
            "the original rejection task never creates a money window");
    shop_sale_capture(&mut g, "reject");
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    assert_eq!((g.money,g.bag.slots.clone()),before);
    assert!(g.shop.as_ref().unwrap().prompt.is_none());
}
#[test]
fn shop_sale_money_caps_and_last_stack_rebuilds_the_list() {
    let mut g = shop_sale_open();
    // Controlled economic boundary fixture, not a genuine-mainline claim.
    g.money = 999_990;
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g, GbButton::Down); // 1 wraps to3
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g, GbButton::A); shop_sale_wait_text(&mut g);
    assert_eq!(g.money,999_999); assert_eq!(g.bag.count("POTION"),0);
    assert_eq!(g.shop.as_ref().unwrap().history.entries()[0].total_money,450,
               "Quest Log records nominal sale value, not the nine yen the capped wallet gained");
    press(&mut g, GbButton::A); shop_sale_wait_ready(&mut g);
    press(&mut g, GbButton::A);
    assert_ne!(g.shop.as_ref().unwrap().prompt.as_ref().map(|p|p.item.as_str()),Some("POTION"));
}
#[test]
fn shop_sale_pocket_memory_survives_exit_and_reentry() {
    let mut g = shop_sale_open();
    press(&mut g, GbButton::Right); shop_sale_wait_ready(&mut g);
    press(&mut g, GbButton::B);
    field029_wait_until(&mut g, "shop entry return", |g|
        g.shop.as_ref().is_some_and(|s|s.phase==shop_menu::ShopPhase::Entry));
    press(&mut g, GbButton::Down); press(&mut g, GbButton::A); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["resources"]["bag_pocket"],1);
}
#[test]
fn shop_sale_tm_case_opens_and_rejects_hm_then_returns_to_key_pocket() {
    let mut g = shop_sale_open();
    // Controlled case fixture; native item sorting on entry puts HM before TM.
    g.bag.add("TM_CASE",1); g.bag.add("HM01",1); g.bag.add("TM39",1);
    press(&mut g,GbButton::Right); shop_sale_wait_ready(&mut g);
    // Locate the physical TM_CASE key-item row through the real list.
    let names:Vec<_> = g.bag.slots.iter().filter(|(n,_)|g.items.get(n).and_then(|i|i.pocket.as_deref())==Some("KEY_ITEMS")).map(|(n,_)|n.clone()).collect();
    for _ in 0..names.iter().position(|n|n=="TM_CASE").unwrap() { press(&mut g,GbButton::Down); }
    press(&mut g,GbButton::A); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Tm");
    shop_sale_capture(&mut g,"tm-case");
    press(&mut g,GbButton::A);
    field029_wait_until(&mut g,"TM sell delegate",|g|g.shop.as_ref().unwrap().prompt.is_some());
    assert_eq!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().item,"HM01");
    assert_eq!(g.shop.as_ref().unwrap().sell_text,Some(shop_menu::SellText::Reject));
    idle_frames(&mut g,800); press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    // The priced TM remains sellable, and removing its last copy must rebuild the case.
    press(&mut g,GbButton::Down); press(&mut g,GbButton::A);
    field029_wait_until(&mut g,"priced TM selection",|g|g.shop.as_ref().unwrap().prompt.is_some());
    shop_sale_wait_text(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().item,"TM39");
    assert!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().confirm);
    let money = g.money;
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    assert_eq!(g.bag.count("TM39"),0);
    assert_eq!(g.money,money+g.items.get("TM39").unwrap().price as u32/2);
    press(&mut g,GbButton::A); shop_sale_wait_ready(&mut g);
    shop_sale_capture(&mut g,"tm-after-sale");
    press(&mut g,GbButton::B); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Bag");
    assert_eq!(g.bag_menu_memory.pocket,1);
}
#[test]
fn shop_sale_berry_pouch_returns_to_bag_instead_of_leaving_shop() {
    let mut g = shop_sale_open(); g.bag.add("BERRY_POUCH",1); g.bag.add("ORAN_BERRY",2);
    press(&mut g,GbButton::Right); shop_sale_wait_ready(&mut g);
    let names:Vec<_> = g.bag.slots.iter().filter(|(n,_)|g.items.get(n).and_then(|i|i.pocket.as_deref())==Some("KEY_ITEMS")).map(|(n,_)|n.clone()).collect();
    for _ in 0..names.iter().position(|n|n=="BERRY_POUCH").unwrap() { press(&mut g,GbButton::Down); }
    press(&mut g,GbButton::A); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Pouch");
    assert!(g.pouch.is_none(), "SELL cannot leak a field-USE pouch owner");
    shop_sale_capture(&mut g,"berry-pouch");
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().item,"ORAN_BERRY");
    press(&mut g,GbButton::B); shop_sale_wait_ready(&mut g);
    press(&mut g,GbButton::B); shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Bag");
}

#[test]
fn shop_sale_combined_confirm_keys_follow_original_a_before_direction_priority() {
    let mut g = shop_sale_open();
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    let before = (g.money,g.bag.slots.clone());
    init_keys(); let mut input = InputState::new(); input.begin_frame();
    input.press(GbButton::A); input.press(GbButton::Down); g.update(&input);
    assert_eq!(g.shop.as_ref().unwrap().sell_text,Some(shop_menu::SellText::Receipt));
    assert_eq!((g.money,g.bag.slots.clone()),before,"YES starts printing before any sale");
}

#[test]
fn shop_sale_amount_diagonal_does_not_adjust_and_a_still_confirms() {
    let mut g = shop_sale_open();
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    init_keys(); let mut input = InputState::new(); input.begin_frame();
    input.press(GbButton::Up); input.press(GbButton::Right); input.press(GbButton::A);
    g.update(&input);
    let p = g.shop.as_ref().unwrap().prompt.as_ref().unwrap();
    assert_eq!(p.qty,1); assert!(p.confirm);
    assert_eq!(g.shop.as_ref().unwrap().sell_text,Some(shop_menu::SellText::Confirm));
}

fn shop_sale_frame(g: &mut FireRedGame) -> FrameBuffer {
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    g.draw(&mut fb); fb
}
fn shop_sale_pixels(fb:&FrameBuffer,x:usize,y:usize,w:usize,h:usize)->Vec<u8> {
    (y..y+h).flat_map(|row|fb.data[(row*240+x)*4..(row*240+x+w)*4].iter().copied()).collect()
}
fn shop_sale_assert_receipt_publication(g:&mut FireRedGame,prefix:&str) {
    let old_money=g.money;
    press(g,GbButton::A); // YES: printer owns the receipt before the transaction.
    for _ in 0..3000 {
        let before=shop_sale_frame(g);
        idle_frames(g,1);
        if g.shop.as_ref().unwrap().await_ack {
            let commit=shop_sale_frame(g);
            assert!(g.money>old_money);
            assert_eq!(shop_sale_pixels(&before,8,8,64,24),shop_sale_pixels(&commit,8,8,64,24),
                       "CPU transaction cannot publish the money before its CopyWindow/VBlank");
            assert_eq!(shop_sale_pixels(&before,100,8,124,96),shop_sale_pixels(&commit,100,8,124,96),
                       "CPU transaction cannot mutate a published list, including TM rows");
            assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_money"],old_money);
            if let Ok(folder)=std::env::var("FRLG_SELL_CAPTURE_DIR") {
                commit.save_png(&std::path::PathBuf::from(folder).join(format!("{prefix}-commit.png"))).unwrap();
            }
            idle_frames(g,1); let published=shop_sale_frame(g);
            assert_ne!(shop_sale_pixels(&commit,8,8,64,24),shop_sale_pixels(&published,8,8,64,24));
            assert_ne!(shop_sale_pixels(&commit,100,8,124,96),shop_sale_pixels(&published,100,8,124,96));
            assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_money"],g.money);
            if let Ok(folder)=std::env::var("FRLG_SELL_CAPTURE_DIR") {
                published.save_png(&std::path::PathBuf::from(folder).join(format!("{prefix}-published.png"))).unwrap();
            }
            let inv=g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug();
            if inv["container"]=="Tm" {
                assert_eq!(inv["tm"]["leaf"]["task"],"Selected","receipt retains the native selected cursor task");
            } else {
                assert_eq!(inv["resources"]["published_bag"]["selected_cursor"],true);
                assert_eq!(inv["resources"]["published_bag"]["scroll_arrows"],false);
                assert_eq!(inv["resources"]["published_bag"]["switch_arrows"],false);
            }
            press(g,GbButton::A); shop_sale_wait_ready(g);
            assert!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_money"].is_null());
            return;
        }
    }
    panic!("receipt never completed");
}
#[test]
fn shop_sale_receipt_money_and_bag_list_publish_together_at_the_next_vblank() {
    let mut g=shop_sale_open();
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g);
    idle_frames(&mut g,1);
    shop_sale_assert_receipt_publication(&mut g,"bag-atomic");
}
#[test]
fn shop_sale_quantity_and_yes_no_pixels_wait_for_vblank_and_cancel_keeps_receipt_until_irq() {
    let mut g=shop_sale_open();
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g); idle_frames(&mut g,1);
    let old=shop_sale_frame(&mut g); press(&mut g,GbButton::Up); let cpu=shop_sale_frame(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["cpu_quantity"],2);
    assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_quantity"],1);
    assert_eq!(shop_sale_pixels(&old,136,72,96,32),shop_sale_pixels(&cpu,136,72,96,32));
    idle_frames(&mut g,1); let vb=shop_sale_frame(&mut g);
    assert_ne!(shop_sale_pixels(&cpu,136,72,96,32),shop_sale_pixels(&vb,136,72,96,32));
    press(&mut g,GbButton::A); shop_sale_wait_text(&mut g); idle_frames(&mut g,1);
    let yes=shop_sale_frame(&mut g); press(&mut g,GbButton::Down); let pending=shop_sale_frame(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["cpu_yes"],false);
    assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_yes"],true);
    assert_eq!(shop_sale_pixels(&yes,168,72,48,32),shop_sale_pixels(&pending,168,72,48,32));
    idle_frames(&mut g,1); let no=shop_sale_frame(&mut g);
    assert_ne!(shop_sale_pixels(&pending,168,72,48,32),shop_sale_pixels(&no,168,72,48,32));
    press(&mut g,GbButton::B); let cancelled=shop_sale_frame(&mut g);
    assert_eq!(shop_sale_pixels(&no,16,120,208,32),shop_sale_pixels(&cancelled,16,120,208,32),
               "freeing the CPU printer cannot erase the previously published text");
    idle_frames(&mut g,1);
    assert_eq!(g.shop.as_ref().unwrap().sell_windows.debug()["visible_message"],false);
}
#[test]
fn shop_sale_tm_row_deletion_and_money_do_not_leak_before_vblank() {
    let mut g=shop_sale_open();g.bag.add("TM_CASE",1);g.bag.add("TM39",1);
    press(&mut g,GbButton::Right);shop_sale_wait_ready(&mut g);
    press(&mut g,GbButton::A);shop_sale_wait_ready(&mut g); // the only key item is TM CASE
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Tm");
    press(&mut g,GbButton::A);
    field029_wait_until(&mut g,"TM receipt fixture",|g|g.shop.as_ref().unwrap().prompt.is_some());
    shop_sale_wait_text(&mut g);idle_frames(&mut g,1);
    shop_sale_assert_receipt_publication(&mut g,"tm-atomic");
}
#[test]
fn shop_sale_berry_row_and_money_publish_together_after_receipt() {
    let mut g=shop_sale_open();g.bag.add("BERRY_POUCH",1);g.bag.add("ORAN_BERRY",1);
    press(&mut g,GbButton::Right);shop_sale_wait_ready(&mut g);
    press(&mut g,GbButton::A);shop_sale_wait_ready(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().inventory.as_ref().unwrap().debug()["container"],"Pouch");
    press(&mut g,GbButton::A);shop_sale_wait_text(&mut g);idle_frames(&mut g,1);
    shop_sale_assert_receipt_publication(&mut g,"berry-atomic");
}

fn shop_log_events(g:&FireRedGame)->Vec<(u16,Vec<u8>)> {
    use firered_data::quest_log::{decode_script,Command,EVENT_MASK};
    g.quest_log.scenes().iter().flat_map(|s|decode_script(s.script()).commands).flat_map(|c|match c {
        Command::Event{header,payloads,..} if matches!(header&EVENT_MASK,37|38)=>
            payloads.into_iter().map(|p|(header&EVENT_MASK,p)).collect::<Vec<_>>(),
        _=>Vec::new(),
    }).collect()
}
fn shop_log_open()->FireRedGame {
    let mut g=game_on("CeruleanCity_Mart",2,4);
    press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
    field029_drive_until(&mut g,"shop log greeting",|g|g.shop.is_some());g
}
fn shop_log_return_entry(g:&mut FireRedGame) {
    press(g,GbButton::B);
    field029_wait_until(g,"shop log return entry",|g|
        g.shop.as_ref().is_some_and(|s|s.phase==shop_menu::ShopPhase::Entry));
}
#[test]
fn shop_quest_log_aggregates_on_exit_in_first_transaction_order_and_survives_serialization() {
    let mut g=shop_sale_open();
    assert_eq!(g.shop.as_ref().unwrap().map_section,Some(91),"original region_map_sections.json index");
    press(&mut g,GbButton::A);shop_sale_wait_text(&mut g); // POTION quantity
    press(&mut g,GbButton::A);shop_sale_wait_text(&mut g); // confirm
    press(&mut g,GbButton::A);
    assert!(g.shop.as_ref().unwrap().history.entries().iter().all(|e|e.kind==0),"unprinted receipt is not a transaction");
    shop_sale_wait_text(&mut g);assert!(g.shop.as_ref().unwrap().await_ack);
    assert_eq!(g.shop.as_ref().unwrap().history.entries()[0].kind,2);
    press(&mut g,GbButton::A);shop_sale_wait_ready(&mut g);shop_log_return_entry(&mut g);
    assert!(shop_log_events(&g).is_empty(),"returning to entry does not flush the session");
    press(&mut g,GbButton::A); // BUY
    for _ in 0..2 {
        shop_buy_first(&mut g); // POKE BALL messages, confirmation and receipt callback
        press(&mut g,GbButton::B); // receipt ACK
    }
    assert!(shop_log_events(&g).is_empty());shop_log_return_entry(&mut g);
    let h=g.shop.as_ref().unwrap().history.entries();
    assert_eq!((h[0].kind,h[0].quantity,h[0].total_money),(2,1,150));
    assert_eq!((h[1].kind,h[1].quantity,h[1].total_money,h[1].multiple_transactions),(1,2,400,true));
    press(&mut g,GbButton::B);assert!(g.shop.is_none());
    let events=shop_log_events(&g);
    assert_eq!(events,vec![(38,vec![13,0,1,0,0,0,150,0,91,0]),
        (37,vec![4,0,2,0,0,0,144,1,91,1])],"native ids, money word order, map and flags");
    let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut cold=game_on("PalletTown",8,9);cold.load_save(&saved);
    assert_eq!(shop_log_events(&cold),events,"native scene bytes survive a controlled save serialization roundtrip");
}
#[test]
fn shop_quest_log_empty_visit_and_failed_capacity_purchase_do_not_record_or_charge() {
    let mut empty=shop_log_open();press(&mut empty,GbButton::B);
    assert!(empty.shop.is_none());assert!(shop_log_events(&empty).is_empty());
    let mut g=shop_log_open();
    g.bag.slots.iter_mut().find(|(n,_)|n=="POKE_BALL").unwrap().1=999;
    let money=g.money;press(&mut g,GbButton::A); // BUY
    shop_buy_wait_ready(&mut g);
    press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::A);
    assert_eq!(g.money,money,"failed AddBagItem must not charge");
    assert_eq!(g.bag.count("POKE_BALL"),999);
    assert!(g.shop.as_ref().unwrap().history.entries().iter().all(|e|e.kind==0));
    assert!(g.shop.as_ref().unwrap().message.contains("no more room"));
    shop_buy_ack_refusal(&mut g);shop_log_return_entry(&mut g);press(&mut g,GbButton::B);
    assert!(shop_log_events(&g).is_empty());
}
