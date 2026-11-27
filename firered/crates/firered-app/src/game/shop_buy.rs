//! shop.c's buy message callbacks. Goods/history commit at YES; money/stat/SE
//! commit at BuyMenuSubtractMoney only after the receipt printer completes.
use super::*;
use super::shop_menu::{ShopMenu, ShopPrompt};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BuyText { HowMany, Confirm, TryMakePurchase, Receipt, Refusal }

impl FireRedGame {
    pub(super) fn shop_message_font(&self) -> u8 {
        let color = match self.selected_object_event() {
            Some(ObjectSlotOwner::Npc(i)) => firered_data::npc_text_color(&self.npcs[i].sprite_name),
            _ => firered_data::SpeakerColor::Neutral,
        };
        if color == firered_data::SpeakerColor::Male { 4 } else { 5 }
    }
}
impl ShopMenu {
    fn buy_message(&mut self, game: &mut FireRedGame, label: &str, step: BuyText) {
        game.native_enable_text_speedup(); // DisplayMessageAndContinueTask
        let p=self.prompt.as_ref();
        let literal=firered_data::field_text_native::literal;
        let ctx=firered_data::field_text_native::Context { player:vec![255],rival:vec![255],female:game.player_female,
            strings:[literal(&p.map(|p|self.items.display_name(&p.item)).unwrap_or_default()).expect("native item"),
                literal(&p.map_or(1,|p|p.qty).to_string()).expect("native quantity"),
                literal(&p.map_or(0,|p|p.price*u32::from(p.qty)).to_string()).expect("native price")] };
        let raw=firered_data::field_text_native::line(label,&ctx).expect("original mart string");
        let mut printer=crate::mail_message::MailMessage::npc_menu(raw,self.mart_font,game.text_speed)
            .expect("native mart printer");
        if let Some(previous)=&self.buy_printer {printer.reuse_window(previous).expect("same native window2");}
        self.buy_printer=Some(printer);self.buy_text=Some(step);
    }
    fn return_to_buy_list(&mut self) {
        self.prompt=None;self.buy_printer=None;self.buy_text=None;self.buy_charge=None;
        self.await_ack=false;self.message.clear();
        self.buy_windows.delay_publish(1);
        self.buy_list.delay_publish(1);
    }
    pub(super) fn update_buy(&mut self, input:&InputState, game:&mut FireRedGame)->bool {
        if self.buy_text == Some(BuyText::TryMakePurchase) {
            self.buy_text = None;
            let p = self.prompt.take().expect("pending YES purchase confirmation");
            if game.add_bag_item(&p.item, p.qty) {
                self.record_transaction(firered_data::quest_log::shop::Kind::Buy, &p.item, p.qty);
                self.buy_charge = Some(p.price * u32::from(p.qty));
                self.message = "Here you are!\nThank you!".into();
                self.prompt = Some(p);
                self.buy_message(game, "gText_HereYouGoThankYou", BuyText::Receipt);
                self.prompt = None;
            } else {
                self.message = "You have no more room for this\nitem.".into();
                self.buy_message(game, "gText_NoMoreRoomForThis", BuyText::Refusal);
            }
            return true;
        }
        if let Some(step)=self.buy_text {
            let printer=self.buy_printer.as_mut().expect("buy printer callback");
            let done=printer.run(input,game.sfx.se_playing_after(0)).expect("native buy text runtime");
            for sound in printer.take_sounds() {match sound {
                crate::mail_message::Sound::Se(id)=>{game.sfx.play(id);}
                crate::mail_message::Sound::Bgm(id)=>{game.sfx.bgm(id);}
                crate::mail_message::Sound::PauseMusic=>{game.sfx.pause_bgm();}
                crate::mail_message::Sound::ResumeMusic=>{game.sfx.resume_bgm();}
            }}
            if !done {return true;}
            self.buy_text=None;
            match step {
                BuyText::HowMany=>{
                    let p=self.prompt.as_mut().unwrap();
                    p.qty=1;p.frame=0;p.max=if p.price==0 {99}else{(game.money/p.price).min(99) as u16};
                    self.buy_windows.delay_publish(1);
                }
                BuyText::Confirm=>{},
                BuyText::TryMakePurchase => unreachable!("handled before printer run"),
                BuyText::Refusal=>self.return_to_buy_list(),
                BuyText::Receipt=>{
                    let price=self.buy_charge.take().expect("pending successful purchase");
                    game.game_stats.increment("GAME_STAT_SHOPPED");
                    game.money=game.money.saturating_sub(price);
                    game.sfx.play(firered_data::sfx::SE_SHOP);
                    self.await_ack=true;
                }
            }
            return true; // this printer's edge cannot also choose/ack a new task
        }
        if self.await_ack {
            if input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B) {
                game.sfx.play(firered_data::sfx::SE_SELECT);self.return_to_buy_list();
            }
            return true;
        }
        if let Some(mut p)=self.prompt.take() {
            if p.confirm {
                if input.is_just_pressed(GbButton::A) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    if !p.yes {self.return_to_buy_list();return true;}
                    // Task_CallYesOrNoCallback clears YES/NO now and schedules
                    // BuyMenuTryMakePurchase for the following callback.
                    if !game.bag.clone().add_with_items(&game.items, &p.item, p.qty) {
                        self.message = "You have no more room for this\nitem.".into();
                    }
                    self.prompt=Some(p);
                    self.buy_text=Some(BuyText::TryMakePurchase);
                } else if input.is_just_pressed(GbButton::B) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);self.return_to_buy_list();
                } else {
                    let old=p.yes;
                    if input.is_just_pressed(GbButton::Up) {p.yes=true;}
                    else if input.is_just_pressed(GbButton::Down) {p.yes=false;}
                    if old!=p.yes {game.sfx.play(firered_data::sfx::SE_SELECT);}
                    self.prompt=Some(p);
                }
            } else {
                p.frame=p.frame.wrapping_add(1);
                let dirs:Vec<_>=[GbButton::Up,GbButton::Down,GbButton::Left,GbButton::Right]
                    .into_iter().filter(|b|joy_rept(*b)).collect();
                let before=p.qty;
                if dirs.len()==1 {
                    let dir=match dirs[0] {GbButton::Up=>Direction::Up,GbButton::Down=>Direction::Down,
                        GbButton::Left=>Direction::Left,_=>Direction::Right};
                    p.qty=crate::battle::adjust_quantity(p.qty,p.max,dir);
                }
                if p.qty!=before {game.sfx.play(firered_data::sfx::SE_SELECT);self.prompt=Some(p);}
                else if input.is_just_pressed(GbButton::A) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);p.confirm=true;p.yes=true;self.prompt=Some(p);
                    self.video.selection_vblanks=1;
                    self.buy_windows.hold_arrows_one_vblank();
                    self.buy_message(game,"gText_Var1AndYouWantedVar2",BuyText::Confirm);
                } else if input.is_just_pressed(GbButton::B) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);self.return_to_buy_list();
                } else {self.prompt=Some(p);}
            }
            return true;
        }
        if input.is_just_pressed(GbButton::A) {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            if self.cursor==self.stock.len() {self.exit_buy();return true;}
            let item=self.stock[self.cursor].clone();let price=self.items.get(&item).map_or(0,|i|u32::from(i.price));
            if price>game.money {
                self.message="You don't have enough money.".into();
                self.buy_message(game,"gText_YouDontHaveMoney",BuyText::Refusal);
            } else {
                self.prompt=Some(ShopPrompt {item,qty:1,max:1,price,sell:false,confirm:false,yes:true,frame:0});
                self.buy_message(game,"gText_Var1CertainlyHowMany",BuyText::HowMany);
            }
        } else if input.is_just_pressed(GbButton::B) {
            game.sfx.play(firered_data::sfx::SE_SELECT);self.exit_buy();
        } else if joy_rept(GbButton::Up)&&self.cursor>0 {self.move_buy_cursor(false);game.sfx.play(firered_data::sfx::SE_SELECT);}
        else if joy_rept(GbButton::Down)&&self.cursor<self.stock.len() {self.move_buy_cursor(true);game.sfx.play(firered_data::sfx::SE_SELECT);}
        true
    }
    pub(super) fn queue_buy_windows(&mut self, game:&FireRedGame) {
        use super::shop_sell_windows::{SellUi,Quantity};
        self.queue_buy_list();
        let ready=self.buy_text.is_none();
        let amount=self.prompt.as_ref().filter(|p|ready&&!p.confirm);
        self.buy_windows.queue(SellUi {money:Some(game.money),quantity:amount.map(|p|Quantity {qty:p.qty,total:p.price*u32::from(p.qty)}),
            yes_no:self.prompt.as_ref().filter(|p|ready&&p.confirm).map(|p|p.yes),
            in_bag:amount.map(|p|game.bag.count(&p.item)),
            message:self.buy_printer.is_some(),
            buy:true,
            cleared_yes_no:self.buy_text==Some(BuyText::TryMakePurchase)},
            amount.filter(|p|p.max!=1).and_then(|p|p.frame.checked_sub(2)));
    }
}
