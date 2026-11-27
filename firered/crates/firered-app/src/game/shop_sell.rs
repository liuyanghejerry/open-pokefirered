//! item_menu.c Task_ItemContext_Sell through Task_WaitPressAB_AfterSell.
use super::*;
use super::shop_menu::{ShopMenu, ShopPrompt, SellText};
use super::shop_inventory::InventoryEvent;

impl ShopMenu {
    fn sale_text(&mut self, game: &mut FireRedGame, label: &str, stage: SellText) {
        game.native_enable_text_speedup(); // DisplayMessageAndContinueTask
        let item = self.prompt.as_ref().map(|p| p.item.as_str()).unwrap_or("");
        let total = self.prompt.as_ref().map_or(0, |p| p.price * u32::from(p.qty));
        let literal = firered_data::field_text_native::literal;
        let ctx = firered_data::field_text_native::Context { player: vec![255], rival: vec![255],
            strings: [literal(&self.items.display_name(item)).expect("native item name"), vec![255],
                literal(&total.to_string()).expect("native price")], female: game.player_female };
        let raw = firered_data::field_text_native::line(label, &ctx).expect("original shop sale string");
        self.sell_printer = Some(crate::mail_message::MailMessage::new(raw, 2, game.text_speed)
            .expect("admitted original bag sale printer"));
        self.sell_text = Some(stage);
    }
    fn resume_sale_inventory(&mut self, game: &mut FireRedGame) {
        self.prompt = None; self.message.clear(); self.sell_text = None;
        self.sell_printer = None; self.await_ack = false; self.sell_money_open = false;
        if let Some(inventory) = &mut self.inventory { inventory.resume(game); }
    }
    pub(super) fn update_sell(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        let blocked = self.prompt.is_some() || self.sell_text.is_some() || self.await_ack;
        let event = self.inventory.as_mut().expect("SELL inventory owner").tick(game, input, blocked);
        match event {
            InventoryEvent::Closed => { self.return_to_entry(); return true; }
            InventoryEvent::Item(item) => {
                let price = self.items.get(&item).map_or(0, |i| u32::from(i.price) / 2);
                let count = game.bag.count(&item);
                // The original rejects price ZERO, not half-price zero (odd unit prices).
                let unsellable = self.items.get(&item).is_none_or(|i| i.price == 0);
                self.prompt = Some(ShopPrompt { item, qty: 1, max: count.min(99), price, sell: true,
                    confirm: count == 1, yes: true, frame: 0 });
                if unsellable {
                    self.sale_text(game, "gText_OhNoICantBuyThat", SellText::Reject);
                } else if count == 1 {
                    self.sell_money_open = true;
                    self.sale_text(game, "gText_ICanPayThisMuch_WouldThatBeOkay", SellText::Confirm);
                } else {
                    self.sale_text(game, "gText_HowManyWouldYouLikeToSell", SellText::Quantity);
                }
                return true;
            }
            InventoryEvent::None => {}
        }
        if let Some(stage) = self.sell_text {
            let printer = self.sell_printer.as_mut().expect("sale text task");
            let done = printer.run(input, game.sfx.se_playing_after(0)).expect("native sale text runtime");
            for sound in printer.take_sounds() {
                match sound {
                    crate::mail_message::Sound::Se(id) => { game.sfx.play(id); }
                    crate::mail_message::Sound::Bgm(id) => { game.sfx.bgm(id); }
                    crate::mail_message::Sound::PauseMusic => { game.sfx.pause_bgm(); }
                    crate::mail_message::Sound::ResumeMusic => { game.sfx.resume_bgm(); }
                }
            }
            if !done { return true; }
            self.sell_text = None;
            match stage {
                SellText::Reject => self.resume_sale_inventory(game),
                SellText::Receipt => {
                    // Task_FinalizeSaleToShop runs only AFTER the receipt printer ends.
                    let p = self.prompt.take().expect("sale being finalized");
                    let total = p.price * u32::from(p.qty);
                    for _ in 0..p.qty { game.bag.take(&p.item); }
                    game.money = game.money.saturating_add(total).min(999_999);
                    self.record_transaction(firered_data::quest_log::shop::Kind::Sell, &p.item, p.qty);
                    game.sfx.play(firered_data::sfx::SE_SHOP);
                    self.await_ack = true;
                    // List rebuilding/position sanitizing follows deletion, before ACK.
                    if let Some(i) = &mut self.inventory { i.refresh_after_sale(game); }
                }
                SellText::Quantity => { self.sell_money_open = true; }
                SellText::Confirm => {}
            }
            return true;
        }
        if self.await_ack {
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                self.resume_sale_inventory(game);
            }
            return true;
        }
        let Some(mut p) = self.prompt.take() else { return true; };
        p.frame = p.frame.wrapping_add(1);
        if p.confirm {
            // Original yes/no input handles A/B before directional keys.
            if input.is_just_pressed(GbButton::A) {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                if p.yes {
                    self.prompt = Some(p);
                    self.sale_text(game, "gText_TurnedOverItemsWorthYen", SellText::Receipt);
                } else { self.resume_sale_inventory(game); }
                return true;
            } else if input.is_just_pressed(GbButton::B) {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                self.resume_sale_inventory(game);
                return true;
            }
            let old = p.yes;
            if input.is_just_pressed(GbButton::Up) { p.yes = true; }
            else if input.is_just_pressed(GbButton::Down) { p.yes = false; }
            if old != p.yes { game.sfx.play(firered_data::sfx::SE_SELECT); }
            self.prompt = Some(p);
        } else {
            // AdjustQuantityAccordingToDPadInput compares the entire DPAD mask;
            // diagonals do nothing, and an unchanged clamp still permits A/B.
            let directions: Vec<_> = [GbButton::Up, GbButton::Down, GbButton::Left, GbButton::Right]
                .into_iter().filter(|b| joy_rept(*b)).collect();
            let before = p.qty;
            if directions.len() == 1 {
                let dir = match directions[0] { GbButton::Up => Direction::Up, GbButton::Down => Direction::Down,
                    GbButton::Left => Direction::Left, _ => Direction::Right };
                p.qty = crate::battle::adjust_quantity(p.qty, p.max, dir);
            }
            if p.qty != before {
                game.sfx.play(firered_data::sfx::SE_SELECT);
            } else if input.is_just_pressed(GbButton::A) {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                p.confirm = true;
                self.prompt = Some(p);
                self.sale_text(game, "gText_ICanPayThisMuch_WouldThatBeOkay", SellText::Confirm);
                return true;
            } else if input.is_just_pressed(GbButton::B) {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                self.resume_sale_inventory(game); return true;
            }
            self.prompt = Some(p);
        }
        true
    }
    pub(super) fn queue_sell_windows(&mut self, money: u32) {
        use super::shop_sell_windows::{SellUi, Quantity};
        let ready = self.sell_text.is_none();
        let quantity = self.prompt.as_ref().filter(|p| ready && !p.confirm)
            .map(|p| Quantity { qty: p.qty, total: p.price * u32::from(p.qty) });
        let arrows = self.prompt.as_ref().filter(|p| ready && !p.confirm && p.max > 1).map(|p| p.frame);
        let yes_no = self.prompt.as_ref().filter(|p| ready && p.confirm).map(|p| p.yes);
        self.sell_windows.queue(SellUi { money: self.sell_money_open.then_some(money), quantity,
            yes_no, message: self.sell_printer.is_some(), buy:false, in_bag:None, cleared_yes_no:false }, arrows);
    }
    pub(super) fn draw_sell(&self, fb: &mut FrameBuffer) { self.sell_windows.draw(fb); }
}
