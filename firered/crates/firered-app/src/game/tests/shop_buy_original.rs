fn shop_buy_wait_text(g:&mut FireRedGame) {
    field029_wait_until(g,"original buy message callback",|g|g.shop.as_ref().is_some_and(|s|s.buy_text.is_none()));
}
fn shop_buy_ack_refusal(g:&mut FireRedGame) {
    idle_frames(g,800);press(g,GbButton::A);shop_buy_wait_text(g);
}
fn shop_buy_first(g:&mut FireRedGame) {
    shop_buy_wait_ready(g);
    press(g,GbButton::A);shop_buy_wait_text(g); // how-many callback
    press(g,GbButton::A);shop_buy_wait_text(g); // confirm callback
    press(g,GbButton::A);shop_buy_wait_text(g); // receipt callback
}
fn shop_buy_wait_ready(g:&mut FireRedGame) {
    field029_wait_until(g,"native BUY loader and fade finishing tail",|g|g.shop.as_ref().is_some_and(|s|s.buy_ready()));
}
fn shop_buy_open()->FireRedGame {let mut g=shop_log_open();press(&mut g,GbButton::A);shop_buy_wait_ready(&mut g);g}
#[test]
fn shop_buy_receipt_separates_goods_history_and_money_stat_and_waits_for_new_ack() {
    let mut g=shop_buy_open();let money=g.money;let stats=g.game_stats.get("GAME_STAT_SHOPPED");
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::TryMakePurchase));
    idle_frames(&mut g,1); // Task_CallYesOrNoCallback -> BuyMenuTryMakePurchase
    assert_eq!(g.bag.count("POKE_BALL"),6);
    assert_eq!(g.shop.as_ref().unwrap().history.entries()[0].quantity,1);
    assert_eq!(g.money,money);assert_eq!(g.game_stats.get("GAME_STAT_SHOPPED"),stats);
    assert!(!g.shop.as_ref().unwrap().await_ack);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::Receipt));
    idle_frames(&mut g,2);assert_eq!(g.money,money);
    for _ in 0..2000 {
        idle_frames(&mut g,1);
        if g.shop.as_ref().unwrap().await_ack {
            assert_eq!(g.money,money-200);
            assert_eq!(g.game_stats.get("GAME_STAT_SHOPPED"),stats+1);
            assert_eq!(g.shop.as_ref().unwrap().buy_windows.debug()["visible_money"],money,
                       "wallet CPU change must wait for the next VBlank upload");
            idle_frames(&mut g,1);
            assert_eq!(g.shop.as_ref().unwrap().buy_windows.debug()["visible_money"],money-200);
            assert!(g.shop.as_ref().unwrap().await_ack);
            press(&mut g,GbButton::B);
            assert!(g.shop.as_ref().unwrap().buy_printer.is_none());return;
        }
    }
    panic!("receipt did not complete");
}
#[test]
fn shop_buy_message_completion_cannot_reuse_its_a_edge_for_quantity_or_confirmation() {
    let mut g=shop_buy_open();press(&mut g,GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::HowMany));
    assert_eq!(g.shop.as_ref().unwrap().buy_printer.as_ref().unwrap().battle_projection()["colors"],serde_json::json!([1,2,3]),
               "DisplayMessageAndContinueTask explicitly uses neutral menu colors");
    for _ in 0..500 {
        press(&mut g,GbButton::A);
        if g.shop.as_ref().unwrap().buy_text.is_none() {break;}
    }
    assert!(!g.shop.as_ref().unwrap().prompt.as_ref().unwrap().confirm,"printer edge only completes its callback");
    press(&mut g,GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::Confirm));
    for _ in 0..500 {
        press(&mut g,GbButton::A);
        if g.shop.as_ref().unwrap().buy_text.is_none() {break;}
    }
    assert_eq!(g.bag.count("POKE_BALL"),5,"confirm text edge cannot purchase");
}
#[test]
fn shop_buy_no_and_b_return_to_list_without_restoring_previous_quantity() {
    let mut g=shop_buy_open();let before=(g.money,g.bag.slots.clone());
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::Up);
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
    assert!(g.shop.as_ref().unwrap().prompt.is_none());
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    assert_eq!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().qty,1);
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    press(&mut g,GbButton::B);assert!(g.shop.as_ref().unwrap().prompt.is_none());
    assert_eq!((g.money,g.bag.slots.clone()),before);
}
#[test]
fn shop_buy_refusal_prints_and_waits_for_press_without_goods_money_stat_or_history() {
    let mut g=shop_buy_open();g.money=100;
    let before=(g.bag.slots.clone(),g.game_stats.get("GAME_STAT_SHOPPED"));
    press(&mut g,GbButton::A);idle_frames(&mut g,800);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::Refusal));
    assert!(!g.shop.as_ref().unwrap().await_ack,"refusal acknowledgement belongs to PAUSE_UNTIL_PRESS");
    assert_eq!(g.money,100);assert!(g.shop.as_ref().unwrap().history.events(91).is_empty());
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    assert!(g.shop.as_ref().unwrap().buy_printer.is_none());
    assert_eq!((g.bag.slots.clone(),g.game_stats.get("GAME_STAT_SHOPPED")),before);
}
#[test]
fn shop_buy_combined_keys_do_not_adjust_diagonals_and_confirm_a_precedes_down() {
    let mut g=shop_buy_open();let money=g.money;
    press(&mut g,GbButton::A);shop_buy_wait_text(&mut g);
    init_keys();let mut input=InputState::new();input.begin_frame();
    input.press(GbButton::Up);input.press(GbButton::Right);input.press(GbButton::A);g.update(&input);
    assert_eq!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().qty,1);
    assert_eq!(g.shop.as_ref().unwrap().buy_text,Some(shop_buy::BuyText::Confirm));
    shop_buy_wait_text(&mut g);
    init_keys();let mut input=InputState::new();input.begin_frame();
    input.press(GbButton::A);input.press(GbButton::Down);g.update(&input);
    idle_frames(&mut g,1); // Task_CallYesOrNoCallback -> BuyMenuTryMakePurchase
    assert_eq!(g.bag.count("POKE_BALL"),6,"A chooses the old YES before DOWN moves the cursor");
    assert_eq!(g.money,money);shop_buy_wait_text(&mut g);assert_eq!(g.money,money-200);
}
