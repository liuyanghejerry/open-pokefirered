//! The original title-menu Mystery Gift owner and offline receive boundary.
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{
    SaveState,
    mystery_gift_native::{
        MysteryGiftSave876, StampResult, WONDER_CARD_BYTES, WONDER_NEWS_BYTES,
        WONDER_NEWS_RECV_FRIEND, WONDER_NEWS_RECV_WIRELESS, WONDER_NEWS_SENT, Wc3Receipt,
        WonderCardRef, received_gift_flag, MYSTERY_GIFT_TEMP_FLAGS, MYSTERY_GIFT_TEMP_VARS,
    },
    ram_script_native::RamScript1004,
};

#[path = "mystery_gift_menu_render.rs"]
mod render;
#[path="mystery_gift_menu_video.rs"]
mod video;
#[path = "mystery_gift_menu_wireless.rs"]
mod wireless;
const AURORA: &[u8] = include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3");
const MYSTIC: &[u8] = include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-eng-us.wc3");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Top, NoGift, Source, Carrier, Card, CardOptions,
    ReplaceConfirm, UnreceivedReplaceConfirm, DiscardConfirm,
    UnreceivedDiscardConfirm, WirelessReceiveWait, Sending, SendSuccess,
    ReceiveSuccess, Saving, SaveResult, Error, Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation { Receive, Send, Toss }

/// Native callback/video observations. These are read-only; input continues
/// through the same owner used by desktop and web.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
pub struct NativeSnapshot {
    /// 0=CB2_InitMysteryGift, 1=CB2_MysteryGiftEReader, 2=cleanup callback.
    pub callback:u8,
    pub setup_state:u8,
    pub task_state:u8,
    pub gift_state:u8,
    pub exiting_gift:bool,
    pub palette_active:bool,
    pub palette_transfer_disabled:bool,
    pub bg_enabled:[bool;4],
    pub vblank_enabled:bool,
    pub dma_busy:bool,
    pub card_window_count:usize,
    pub card_sprite_count:usize,
    pub cpu_window_hash:u64,
    pub vram_window_hash:u64,
    pub news_scroll_offset:u16,
    pub news_scroll_pixels:u16,
    pub news_scrolling:bool,
}

pub struct MysteryGiftMenu {
    committed: Box<SaveState>,
    phase: Phase,
    cursor: usize,
    is_news: bool,
    source_is_friend: bool,
    peer_name: String,
    link_dir: Option<wireless::LinkDir>,
    active_offer_id: Option<u64>,
    wireless_pending: Option<Box<wireless::WirelessOffer>>,
    queued: Option<Vec<u8>>,
    candidate: Option<Box<SaveState>>,
    operation: Operation,
    elapsed: u16,
    frame: u32,
    notice: &'static str,
    after_notice: Phase,
    error: Option<String>,
    error_return: Phase,
    sounds: Vec<u16>,
    video:Box<video::Video>,
    callback:u8,
    setup_state:u8,
    task_state:u8,
    phase_state:u8,
    pending_choice:Option<bool>,
    exit_target:Option<Phase>,
}
impl MysteryGiftMenu {
    pub fn new(save: Box<SaveState>) -> Self {
        let dir = wireless::default_link_dir();
        Self::new_with_link_dir(save, dir)
    }
    pub fn new_with_link_dir(save: Box<SaveState>, link_dir: Option<wireless::LinkDir>) -> Self {
        Self { committed:save, phase:Phase::Top, cursor:0, is_news:false,
            source_is_friend:false, peer_name:String::new(), link_dir,
            active_offer_id:None, wireless_pending:None,
            queued:None, candidate:None, operation:Operation::Receive,
            elapsed:0,frame:0,notice:"gText_DontHaveCardNewOneInput",after_notice:Phase::Source,
            error:None,error_return:Phase::Top,sounds:Vec::new(),video:Box::new(video::Video::new()),callback:0,setup_state:0,task_state:0,phase_state:0,pending_choice:None,exit_target:None }
    }
    pub fn set_link_dir(&mut self, link_dir: Option<wireless::LinkDir>) { self.link_dir = link_dir; }
    pub fn phase(&self) -> Phase { self.phase }
    pub fn notice_symbol(&self) -> &'static str { self.notice }
    pub fn menu_options(&self) -> Vec<&'static str> { self.options() }
    pub fn saved_stamps(&self) -> Vec<(u16, u16)> {
        if self.has_card() {
            self.committed.mystery_gift.as_ref().map(|g| g.stamps()).unwrap_or_default()
        } else {
            Vec::new()
        }
    }
    pub fn saved_max_stamps(&self) -> u8 {
        if self.has_card() {
            self.committed.mystery_gift.as_ref()
                .filter(|g| g.card().card_type() == firered_data::mystery_gift_native::CARD_TYPE_STAMP)
                .map(|g| g.card().max_stamps())
                .unwrap_or(0)
        } else {
            0
        }
    }
    pub fn ready(&self)->bool {
        self.callback==1&&!self.video.exiting&&!self.video.pal.active
            &&self.pending_choice.is_none()&&match self.phase {
                Phase::Card=>self.task_state==20&&!self.video.scrolling,
                Phase::ReceiveSuccess|Phase::SendSuccess|Phase::Saving|Phase::Exit=>false,
                Phase::Top=>self.task_state==1&&self.phase_state>=1,
                _=>self.phase_state>=1,
            }
    }
    pub fn native_snapshot(&self)->NativeSnapshot {
        let (cpu_window_hash,vram_window_hash)=self.video.window_hashes();
        NativeSnapshot {callback:self.callback,setup_state:self.setup_state,task_state:self.task_state,gift_state:self.video.gift_state,
            exiting_gift:self.video.exiting,palette_active:self.video.pal.active,palette_transfer_disabled:self.video.pal.disabled,
            bg_enabled:self.video.bg,vblank_enabled:self.video.vblank_enabled,dma_busy:self.video.busy(),
            card_window_count:self.video.card_window_count(),card_sprite_count:self.video.card_sprite_count(),cpu_window_hash,vram_window_hash,
            news_scroll_offset:self.video.scroll_offset,news_scroll_pixels:self.video.scroll_pixels,news_scrolling:self.video.scrolling}
    }
    #[cfg(test)]
    fn native_hold_dma(&mut self,hold:bool) {self.video.hold_dma=hold;}
    pub fn committed_save(&self) -> &SaveState { &self.committed }
    pub fn queue_packet(&mut self, packet: Vec<u8>) -> Result<(), String> {
        // Admission reads only; queueing must never install even a valid card.
        let receipt=Wc3Receipt::parse(&packet).map_err(|e|e.to_string())?;
        let mut ram=RamScript1004::cleared();ram.init_no_object_event(receipt.script);
        crate::game::FireRedGame::admit_mystery_gift_ram(&ram,&self.text_context()?)?;
        render::validate_card(receipt.card)?;
        self.queued=Some(packet);Ok(())
    }
    pub fn failure(&self)->Option<&str> {self.error.as_deref()}
    pub(crate) fn take_sounds(&mut self)->Vec<u16> {std::mem::take(&mut self.sounds)}
    fn text_context(&self)->Result<firered_data::field_text_native::Context,String> {
        use firered_data::field_text_native::{Context,literal};
        Ok(Context {player:literal(if self.committed.player_name.is_empty(){if self.committed.player_female {"LEAF"}else{"RED"}}else{&self.committed.player_name})?,
            rival:literal(if self.committed.rival_name.is_empty(){"BLUE"}else{&self.committed.rival_name})?,
            strings:std::array::from_fn(|_|vec![255]),female:self.committed.player_female})
    }
    fn has_card(&self)->bool {
        self.committed.mystery_gift.as_ref().zip(self.committed.ram_script.as_ref())
            .is_some_and(|(gift,ram)|gift.validate_saved_wonder_card(ram))
    }
    fn has_news(&self)->bool {
        self.committed.mystery_gift.as_ref().is_some_and(MysteryGiftSave876::validate_saved_wonder_news)
    }
    fn has_gift(&self)->bool {if self.is_news {self.has_news()}else{self.has_card()}}
    fn gift_unreceived(&self)->bool {
        if self.is_news || !self.has_card() {return false;}
        let id=self.committed.mystery_gift.as_ref().unwrap().card().flag_id();
        received_gift_flag(id).is_some_and(|id|!self.committed.has_flag_num(id) && !self.committed.flags.iter().chain(&self.committed.story_flags).any(|key|flag_id(key)==Some(id)))
    }
    fn can_send(&self)->bool {
        self.committed.mystery_gift.as_ref().is_some_and(|gift|
            if self.is_news {gift.0[6]!=0}else{gift.card().send_type()!=0})
    }
    fn options(&self)->Vec<&'static str> {
        let mut items=vec!["RECEIVE"];
        if self.can_send(){items.push("SEND");}
        // Original HandleMysteryGiftListMenu passes cannotToss=true for News.
        if !self.is_news {items.push("TOSS");}
        items.push("CANCEL");items
    }
    fn go(&mut self,phase:Phase) {
        self.video.clear_ui();
        self.phase=phase;self.cursor=0;self.elapsed=0;self.phase_state=0;self.pending_choice=None;
        if self.video.gift_loaded&&!matches!(phase,Phase::Card|Phase::CardOptions|Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm) {
            self.video.exiting=true;self.video.gift_state=0;self.exit_target=Some(phase);
            self.task_state=match phase {Phase::Source=>28,Phase::Sending=>29,Phase::Saving=>24,_=>27};return;
        }
        self.set_task_for_phase();
    }
    fn set_task_for_phase(&mut self) {
        self.task_state=match self.phase {Phase::Top=>0,Phase::Card if !self.video.gift_loaded=>18,Phase::Card=>20,Phase::CardOptions=>21,
            Phase::DiscardConfirm=>22,Phase::UnreceivedDiscardConfirm=>23,Phase::NoGift|Phase::Error=>2,Phase::Source=>3,
            Phase::WirelessReceiveWait=>6,Phase::Sending=>32,Phase::SendSuccess=>35,Phase::Exit=>37,
            Phase::Saving=>if self.operation==Operation::Toss{25}else{17},_=>self.task_state};
    }
    fn refresh_ui(&mut self) {
        let labels=self.options();
        self.video.refresh(self.phase,self.cursor,self.is_news,&labels,self.notice,&self.peer_name,self.source_is_friend,self.elapsed);
    }
    /// One invocation of the original Init/Task callback, before its next
    /// VBlank. A terminal child callback never also consumes parent input.
    fn native_callback(&mut self,input:&InputState)->bool {
        self.video.vblank();
        if self.callback==0 {
            self.video.setup(self.setup_state,usize::from(self.committed.frame_type)%10);
            if self.setup_state==3 {self.callback=1;}else{self.setup_state+=1;}
            return false;
        }
        if self.callback==2 {self.video.cleanup();return false;}
        if self.task_state==37 {self.callback=2;return false;}
        if self.video.exiting {
            if self.video.exit(self.exit_target!=Some(Phase::Top)) {self.exit_target=None;self.phase_state=0;self.set_task_for_phase();}
            return false;
        }
        if self.task_state==18 {
            if !self.video.gift_loaded {
                // Raw-save restoration is lossless and does not run receive
                // admission. Check the card's actual layout text read-only
                // before allocating/rendering, preserving its bytes and CRC.
                if !self.is_news {
                    let admitted=self.committed.mystery_gift.as_ref().ok_or_else(||"missing saved Wonder Card".to_string())
                        .and_then(|gift|render::validate_card(gift.card().as_bytes()));
                    if let Err(error)=admitted {self.fail(error,Phase::Top);return false;}
                }
                self.video.init_gift(self.is_news); // HandleLoadGift textState 0
            } else if self.video.enter(self.committed.mystery_gift.as_ref().expect("validated received gift")) {self.task_state=20;self.phase_state=1;}
            return false;
        }
        if self.phase==Phase::Card {
            if self.video.news {
                let a=input.is_just_pressed(GbButton::A);let b=input.is_just_pressed(GbButton::B);
                let up=input.is_just_pressed(GbButton::Up);let down=input.is_just_pressed(GbButton::Down);
                // WonderNews_GetInput switches on the complete NEW bitset.
                let count=usize::from(a)+usize::from(b)+usize::from(up)+usize::from(down);
                if self.video.scroll(count==1&&up,count==1&&down){return false;}
                if count!=1 {return false;}
            }
            return true;
        }
        if self.phase==Phase::Top&&self.task_state==0 {self.task_state=1;return false;}
        if self.phase_state==0 {
            self.refresh_ui();self.phase_state=1;
            if self.phase==Phase::Source {self.task_state=4;}
            return false;
        }
        true
    }
    fn show_notice(&mut self,text:&'static str,next:Phase) {self.notice=text;self.after_notice=next;self.go(Phase::NoGift);}
    fn fail(&mut self,error:String,return_to:Phase) {self.candidate=None;self.error=Some(error);self.error_return=return_to;self.go(Phase::Error);}
    fn begin_send(&mut self) {
        if !self.can_send() || !self.has_gift() {
            self.show_notice("gText_CantSendGiftToTrainer", if self.has_gift(){Phase::Card}else{Phase::Top});
            return;
        }
        let Some(dir) = self.link_dir.clone() else {
            self.show_notice("gText_CommunicationCanceled", Phase::Card);
            return;
        };
        let offer_id = wireless::next_offer_id();
        let sender_name = wireless::save_player_name(&self.committed);
        let sender_trainer_id = wireless::save_trainer_id(&self.committed);
        let sender_species_icon = wireless::save_species_icon(&self.committed);
        let offer = if self.is_news {
            let news = self.committed.mystery_gift.as_ref().unwrap().news().to_vec();
            wireless::WirelessOffer {
                offer_id,
                kind: "news".into(),
                sender_name,
                sender_trainer_id,
                sender_species_icon,
                game_version: 1,
                card_bytes: Vec::new(),
                ram_script_bytes: Vec::new(),
                news_bytes: news,
                state: "waiting".into(),
                recipient_name: String::new(),
                recipient_trainer_id: 0,
                recipient_species_icon: 0,
            }
        } else {
            let mut card = *self.committed.mystery_gift.as_ref().unwrap().card().as_bytes();
            MysteryGiftSave876::disable_wonder_card_sending(&mut card);
            let script = self.committed.ram_script.as_ref().unwrap().script().to_vec();
            wireless::WirelessOffer {
                offer_id,
                kind: "card".into(),
                sender_name,
                sender_trainer_id,
                sender_species_icon,
                game_version: 1,
                card_bytes: card.to_vec(),
                ram_script_bytes: script,
                news_bytes: Vec::new(),
                state: "waiting".into(),
                recipient_name: String::new(),
                recipient_trainer_id: 0,
                recipient_species_icon: 0,
            }
        };
        if let Err(err) = wireless::write_offer(&dir, &offer) {
            self.fail(err, Phase::Card);
            return;
        }
        self.active_offer_id = Some(offer_id);
        self.source_is_friend = true;
        self.go(Phase::Sending);
    }
    fn poll_sending(&mut self) -> bool {
        let Some(dir) = self.link_dir.clone() else { return false; };
        let Some(active_id) = self.active_offer_id else { return false; };
        let Some(offer) = wireless::read_offer(&dir) else { return false; };
        if offer.offer_id != active_id {
            return false;
        }
        match offer.state.as_str() {
            "waiting" | "ask_toss" => false,
            "accepted" => {
                wireless::remove_offer_if_id(&dir, active_id);
                self.active_offer_id = None;
                self.peer_name = offer.recipient_name.clone();
                if self.is_news {
                    let mut candidate = self.committed.clone();
                    let gift = candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
                    gift.set_wonder_news_reward(
                        WONDER_NEWS_SENT,
                        (self.frame as u16).wrapping_add(offer.recipient_trainer_id),
                    );
                    self.candidate = Some(candidate);
                } else if self.committed.mystery_gift.as_ref().is_some_and(|g| g.card().card_type() == 1 && g.card().max_stamps() > 0) {
                    let mut candidate = self.committed.clone();
                    let gift = candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
                    if matches!(
                        gift.try_save_stamp(offer.recipient_species_icon, offer.recipient_trainer_id),
                        StampResult::Added | StampResult::AddedComplete
                    ) {
                        self.candidate = Some(candidate);
                    } else {
                        self.candidate = None;
                    }
                } else {
                    self.candidate = None;
                }
                self.operation = Operation::Send;
                self.go(Phase::SendSuccess);
                true
            }
            "already_had" => {
                wireless::remove_offer_if_id(&dir, active_id);
                self.active_offer_id = None;
                self.peer_name = offer.recipient_name;
                self.show_notice(
                    if self.is_news { "gText_OtherTrainerHasNews" } else { "gText_OtherTrainerHasCard" },
                    Phase::Top,
                );
                true
            }
            "canceled" => {
                wireless::remove_offer_if_id(&dir, active_id);
                self.active_offer_id = None;
                self.show_notice("gText_OtherTrainerCanceled", Phase::Top);
                true
            }
            _ => {
                wireless::remove_offer_if_id(&dir, active_id);
                self.active_offer_id = None;
                self.show_notice("gText_CantSendGiftToTrainer", Phase::Top);
                true
            }
        }
    }
    fn begin_receive(&mut self) {
        self.wireless_pending = None;
        if self.queued.is_none()
            && self
                .link_dir
                .as_ref()
                .is_some_and(|dir| self.source_is_friend || self.is_news || wireless::read_offer(dir).is_some())
        {
            self.go(Phase::WirelessReceiveWait);
            return;
        }
        if self.is_news {
            self.show_notice("gText_NothingSentOver", if self.has_news(){Phase::Card}else{Phase::Top});
            return;
        }
        if self.queued.is_none() {
            if self.source_is_friend {
                self.show_notice("gText_NothingSentOver", if self.has_card(){Phase::Card}else{Phase::Top});
            } else {
                self.go(Phase::Carrier);
            }
            return;
        }
        if self.has_card() {
            let receipt=Wc3Receipt::parse(self.queued.as_deref().unwrap()).expect("queue was admitted");
            if self.committed.mystery_gift.as_ref().unwrap().card().as_bytes()==receipt.card {
                // This receive attempt ended with CLI_MSG_HAD_CARD. The
                // next RECEIVE needs a new carrier, not the old packet.
                self.queued=None;
                self.show_notice("gText_AlreadyHadCard",Phase::Top);return;
            }
            self.go(Phase::ReplaceConfirm);
        } else {self.prepare_receive();}
    }
    fn write_wireless_reply(&self, mut offer: wireless::WirelessOffer, state: &str) {
        if let Some(dir) = &self.link_dir {
            offer.state = state.into();
            offer.recipient_name = wireless::save_player_name(&self.committed);
            offer.recipient_trainer_id = wireless::save_trainer_id(&self.committed);
            offer.recipient_species_icon = wireless::save_species_icon(&self.committed);
            let _ = wireless::write_offer(dir, &offer);
        }
    }
    fn accept_wireless_card(&mut self, offer: wireless::WirelessOffer) {
        let result = (|| -> Result<Box<SaveState>, String> {
            let card: &[u8; WONDER_CARD_BYTES] = offer
                .card_bytes
                .as_slice()
                .try_into()
                .map_err(|_| "invalid wireless Wonder Card width".to_string())?;
            let script: &[u8; 995] = offer
                .ram_script_bytes
                .as_slice()
                .try_into()
                .map_err(|_| "invalid wireless RAM script width".to_string())?;
            render::validate_card(card)?;
            let mut candidate = self.committed.clone();
            let gift = candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
            let ram = candidate.ram_script.get_or_insert_with(RamScript1004::cleared);
            if !gift.save_wonder_card(card, ram) {
                return Err("wireless Wonder Card failed BPRE validation".into());
            }
            ram.init_no_object_event(script);
            crate::game::FireRedGame::admit_mystery_gift_ram(ram, &self.text_context()?)?;
            clear_related_save_owners(&mut candidate);
            Ok(candidate)
        })();
        match result {
            Ok(candidate) => {
                self.peer_name = offer.sender_name.clone();
                self.write_wireless_reply(offer, "accepted");
                self.candidate = Some(candidate);
                self.operation = Operation::Receive;
                self.go(Phase::ReceiveSuccess);
            }
            Err(_) => {
                self.write_wireless_reply(offer, "cant_accept");
                self.show_notice("gText_CantAcceptCardFromTrainer", Phase::Top);
            }
        }
    }
    fn poll_receiving(&mut self) -> bool {
        let Some(dir) = self.link_dir.clone() else { return false; };
        let Some(offer) = wireless::read_offer(&dir) else { return false; };
        if offer.state != "waiting" {
            return false;
        }
        let cant_msg = if self.is_news {
            "gText_CantAcceptNewsFromTrainer"
        } else {
            "gText_CantAcceptCardFromTrainer"
        };
        if !(1..=5).contains(&offer.game_version)
            || offer.kind != (if self.is_news { "news" } else { "card" })
        {
            self.write_wireless_reply(offer, "cant_accept");
            self.show_notice(cant_msg, Phase::Top);
            return true;
        }
        if self.is_news {
            let Ok(news): Result<&[u8; WONDER_NEWS_BYTES], _> = offer.news_bytes.as_slice().try_into() else {
                self.write_wireless_reply(offer, "cant_accept");
                self.show_notice(cant_msg, Phase::Top);
                return true;
            };
            if u16::from_le_bytes([news[0], news[1]]) == 0 {
                self.write_wireless_reply(offer, "cant_accept");
                self.show_notice(cant_msg, Phase::Top);
                return true;
            }
            if self.committed.mystery_gift.as_ref().is_some_and(|g| g.is_wonder_news_same_as_saved(news)) {
                self.write_wireless_reply(offer, "already_had");
                self.show_notice("gText_AlreadyHadNews", Phase::Top);
                return true;
            }
            let mut candidate = self.committed.clone();
            let gift = candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
            if !gift.save_wonder_news(news) {
                self.write_wireless_reply(offer, "cant_accept");
                self.show_notice(cant_msg, Phase::Top);
                return true;
            }
            let reward_kind = if self.source_is_friend {
                WONDER_NEWS_RECV_FRIEND
            } else {
                WONDER_NEWS_RECV_WIRELESS
            };
            gift.set_wonder_news_reward(
                reward_kind,
                (self.frame as u16).wrapping_add(offer.sender_trainer_id),
            );
            self.peer_name = offer.sender_name.clone();
            self.write_wireless_reply(offer, "accepted");
            self.candidate = Some(candidate);
            self.operation = Operation::Receive;
            self.go(Phase::ReceiveSuccess);
            return true;
        }
        let Ok(card): Result<&[u8; WONDER_CARD_BYTES], _> = offer.card_bytes.as_slice().try_into() else {
            self.write_wireless_reply(offer, "cant_accept");
            self.show_notice(cant_msg, Phase::Top);
            return true;
        };
        let Ok(script): Result<&[u8; 995], _> = offer.ram_script_bytes.as_slice().try_into() else {
            self.write_wireless_reply(offer, "cant_accept");
            self.show_notice(cant_msg, Phase::Top);
            return true;
        };
        if !WonderCardRef(card).validate() || render::validate_card(card).is_err() {
            self.write_wireless_reply(offer, "cant_accept");
            self.show_notice(cant_msg, Phase::Top);
            return true;
        }
        let mut ram_check = RamScript1004::cleared();
        ram_check.init_no_object_event(script);
        if self
            .text_context()
            .and_then(|ctx| crate::game::FireRedGame::admit_mystery_gift_ram(&ram_check, &ctx))
            .is_err()
        {
            self.write_wireless_reply(offer, "cant_accept");
            self.show_notice(cant_msg, Phase::Top);
            return true;
        }
        if self.has_card() {
            let saved_flag = self.committed.mystery_gift.as_ref().unwrap().card().flag_id();
            if saved_flag == WonderCardRef(card).flag_id() {
                self.write_wireless_reply(offer, "already_had");
                self.show_notice("gText_AlreadyHadCard", Phase::Top);
                return true;
            }
            self.peer_name = offer.sender_name.clone();
            let mut ask = offer.clone();
            ask.state = "ask_toss".into();
            let _ = wireless::write_offer(&dir, &ask);
            self.wireless_pending = Some(Box::new(offer));
            self.go(Phase::ReplaceConfirm);
            return true;
        }
        self.accept_wireless_card(offer);
        true
    }
    fn prepare_receive(&mut self) {
        let result=(|| {
            let packet=self.queued.as_deref().ok_or("no offline receive packet")?;
            let receipt=Wc3Receipt::parse(packet).map_err(|e|e.to_string())?;
            let mut candidate=self.committed.clone();
            let gift=candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
            let ram=candidate.ram_script.get_or_insert_with(RamScript1004::cleared);
            if !receipt.receive(gift,ram) {return Err("native Wonder Card receive rejected".into());}
            crate::game::FireRedGame::admit_mystery_gift_ram(ram,&self.text_context()?)?;
            clear_related_save_owners(&mut candidate);
            Ok(candidate)
        })();
        match result {
            Ok(candidate)=>{self.candidate=Some(candidate);self.operation=Operation::Receive;self.go(Phase::ReceiveSuccess);}
            Err(error)=>self.fail(error,Phase::Source),
        }
    }
    fn prepare_toss(&mut self) {
        let mut candidate=self.committed.clone();
        if self.is_news {
            if let Some(gift)=&mut candidate.mystery_gift {gift.0[..0x1c0].fill(0);}
        } else {
            let gift=candidate.mystery_gift.get_or_insert_with(MysteryGiftSave876::cleared);
            let ram=candidate.ram_script.get_or_insert_with(RamScript1004::cleared);
            gift.clear_saved_wonder_card_and_related(ram);
            clear_related_save_owners(&mut candidate);
        }
        self.candidate=Some(candidate);self.operation=Operation::Toss;self.go(Phase::Saving);
    }
    pub fn tick(&mut self, input: &InputState) -> bool {
        self.tick_with_save(input, |save| crate::storage::write_regular_save_state(save, false))
    }
    pub fn tick_with_save(&mut self, input: &InputState, mut writer: impl FnMut(&SaveState) -> Result<(), String>) -> bool {
        let processed=crate::game::read_keys(input);
        self.tick_owned(&processed,false,&mut writer)
    }
    /// Production Title passes the actual shared fanfare task predicate.
    /// The writer adapter above supplies an already-idle sound leaf for tests.
    pub fn tick_owned(&mut self, input: &InputState, fanfare_busy:bool, mut writer:impl FnMut(&SaveState)->Result<(),String>)->bool {
        self.frame=self.frame.wrapping_add(1);
        if self.callback==2 {self.video.vblank();self.video.cleanup();return true;}
        if !self.native_callback(input){return false;}
        let mut a=input.is_just_pressed(GbButton::A);let mut b=input.is_just_pressed(GbButton::B);
        let repeated=crate::game::repeated_keys();
        let mut up=input.is_just_pressed(GbButton::Up)||repeated&GbButton::Up.bit_mask()!=0;
        let mut down=input.is_just_pressed(GbButton::Down)||repeated&GbButton::Down.bit_mask()!=0;
        let list=matches!(self.phase,Phase::Top|Phase::Source|Phase::Carrier|Phase::CardOptions);
        if let Some(cancel)=self.pending_choice.take() {a=!cancel;b=cancel;up=false;down=false;}
        else if list&&(a||b) {
            // DoMysteryGiftListMenu state1 clears the window, state2 returns
            // the selected result on the next callback. B overrides A.
            self.pending_choice=Some(b);self.video.hide_list();self.sounds.push(5);return false;
        }
        if a||b {up=false;down=false;}
        if up&&down {down=false;}
        if a||b||up||down {self.sounds.push(5);} // SE_SELECT
        let old_phase=self.phase;let old_cursor=self.cursor;let old_elapsed=self.elapsed;
        match self.phase {
            Phase::Top=>{
                if up {self.cursor=self.cursor.saturating_sub(1);}if down {self.cursor=(self.cursor+1).min(2);}
                if b || (a&&self.cursor==2) {self.go(Phase::Exit);}
                else if a {
                    self.is_news=self.cursor==1;
                    if self.has_gift() {self.go(Phase::Card);}
                    else {self.show_notice(if self.is_news{"gText_DontHaveNewsNewOneInput"}else{"gText_DontHaveCardNewOneInput"},Phase::Source);}
                }
            }
            Phase::NoGift=>{if a||b {self.go(self.after_notice);}}
            Phase::Source=>{
                if up {self.cursor=self.cursor.saturating_sub(1);}if down {self.cursor=(self.cursor+1).min(2);}
                if b||(a&&self.cursor==2) {self.queued=None;self.wireless_pending=None;self.go(if self.has_gift(){Phase::Card}else{Phase::Top});}
                else if a {self.source_is_friend=self.cursor==1;self.begin_receive();}
            }
            Phase::WirelessReceiveWait=>{
                if self.poll_receiving() {return false;}
                if b {self.show_notice("gText_CommunicationCanceled",if self.has_gift(){Phase::Card}else{Phase::Top});}
            }
            Phase::Carrier=>{
                if up {self.cursor=self.cursor.saturating_sub(1);}if down {self.cursor=(self.cursor+1).min(2);}
                if b||(a&&self.cursor==2) {self.go(Phase::Source);}
                else if a {
                    let packet=if self.cursor==0{AURORA}else{MYSTIC};
                    match self.queue_packet(packet.to_vec()) {Ok(())=>self.begin_receive(),Err(error)=>self.fail(error,Phase::Source)}
                }
            }
            Phase::Card=>{
                if b {self.go(Phase::Top);}else if a {self.go(Phase::CardOptions);}

            }
            Phase::CardOptions=>{
                let items=self.options();
                if up {self.cursor=self.cursor.saturating_sub(1);}if down {self.cursor=(self.cursor+1).min(items.len()-1);}
                if b {self.go(Phase::Card);}else if a {
                    match items[self.cursor] {
                        "RECEIVE"=>self.go(Phase::Source),
                        "TOSS"=>self.go(Phase::DiscardConfirm),
                        "SEND"=>self.begin_send(),
                        _=>self.go(Phase::Card),
                    }
                }
            }
            Phase::Sending=>{
                if self.poll_sending() {return false;}
                if b {
                    if let (Some(dir),Some(id))=(&self.link_dir,self.active_offer_id.take()) {
                        wireless::remove_offer_if_id(dir,id);
                    }
                    self.show_notice("gText_CommunicationCanceled",Phase::Top);
                }
            }
            Phase::SendSuccess=>{
                self.elapsed=self.elapsed.saturating_add(1);
                if self.elapsed==1 {self.sounds.push(0x8000|258);}
                if self.elapsed>240&&!fanfare_busy {
                    if self.candidate.is_some() {self.go(Phase::Saving);}
                    else {self.go(Phase::Top);}
                }
            }
            Phase::ReplaceConfirm|Phase::UnreceivedReplaceConfirm|Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm=>{
                if up {self.cursor=0;}if down {self.cursor=1;}
                if b||(a&&self.cursor==1) {
                    if matches!(self.phase,Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm){self.go(Phase::CardOptions);}
                    else {
                        if let Some(offer)=self.wireless_pending.take() {
                            self.write_wireless_reply(*offer,"canceled");
                        }
                        self.queued=None;
                        self.show_notice("gText_CommunicationCanceled",Phase::Top);
                    }
                }
                else if a {
                    match self.phase {
                        Phase::ReplaceConfirm if self.gift_unreceived()=>self.go(Phase::UnreceivedReplaceConfirm),
                        Phase::ReplaceConfirm|Phase::UnreceivedReplaceConfirm=>{
                            if let Some(offer)=self.wireless_pending.take() {
                                self.accept_wireless_card(*offer);
                            } else {
                                self.prepare_receive();
                            }
                        }
                        Phase::DiscardConfirm if self.gift_unreceived()=>self.go(Phase::UnreceivedDiscardConfirm),
                        _=>self.prepare_toss(),
                    }
                }
            }
            Phase::ReceiveSuccess=>{
                // Native communication-completed message: 120 callbacks.
                // PrintSuccessMessage then waits >240 plus fanfare ownership.
                self.elapsed=self.elapsed.saturating_add(1);
                if self.elapsed==121 {self.sounds.push(0x8000|258);} // MUS_OBTAIN_ITEM fanfare request
                if self.elapsed>362&&!fanfare_busy {self.go(Phase::Saving);}
            }
            Phase::Saving=>{
                if self.elapsed==0 {self.elapsed=1;} else if let Some(candidate)=self.candidate.as_ref() {
                    match writer(candidate) {
                        Ok(())=>{self.committed=self.candidate.take().unwrap();self.queued=None;self.go(Phase::SaveResult);}
                        Err(error)=>self.fail(error,if self.operation==Operation::Toss{Phase::CardOptions}else{Phase::Source}),
                    }
                } else {self.fail("Mystery Gift save transaction has no candidate".into(),Phase::Top);}
            }
            Phase::SaveResult=>{if a||b {
                if self.operation==Operation::Toss {self.show_notice(if self.is_news{"gText_WonderNewsThrownAway"}else{"gText_WonderCardThrownAway"},Phase::Top);}
                else {self.go(Phase::Top);}
            }}
            Phase::Error=>{if a||b {self.error=None;self.go(self.error_return);}}
            Phase::Exit=>(),
        }
        if self.phase==old_phase&&(self.cursor!=old_cursor||self.elapsed!=old_elapsed&&self.elapsed==121) {self.refresh_ui();}
        false
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {self.video.draw(fb);}
}

fn flag_id(key:&str)->Option<u16> {
    let key=key.strip_prefix("hidden:").unwrap_or(key);
    if let Some(id)=firered_data::flags::Flags::shared().num(key){return Some(id);}
    let key=key.to_ascii_uppercase();
    if let Some(hex)=key.strip_prefix("FLAG_0X"){return u16::from_str_radix(hex,16).ok();}
    firered_data::flags::Flags::shared().num(&key)
        .or_else(||firered_data::flags::Flags::shared().num(&format!("FLAG_{key}")))
}
pub(crate) fn is_enabled_in_save(save:&SaveState)->bool {
    let native=firered_data::flags::Flags::shared().num("FLAG_SYS_MYSTERY_GIFT_ENABLED");
    native.is_some_and(|native|save.has_flag_num(native) || save.flags.iter().chain(&save.story_flags).any(|key|flag_id(key)==Some(native)))
}
fn clear_related_save_owners(save:&mut SaveState) {
    if let Some(trainer) = &mut save.ereader_trainer {
        *trainer = Default::default();
    }
    for &id in &MYSTERY_GIFT_TEMP_FLAGS {
        save.clear_flag_num(id);
    }
    save.flags.retain(|key|flag_id(key).is_none_or(|id|!MYSTERY_GIFT_TEMP_FLAGS.contains(&id)));
    save.story_flags.retain(|key|flag_id(key).is_none_or(|id|!MYSTERY_GIFT_TEMP_FLAGS.contains(&id)));
    save.vars.retain(|(key,_)|{let key=key.to_ascii_uppercase();firered_data::vars::Vars::shared().num(&key)
        .or_else(||firered_data::vars::Vars::shared().num(&format!("VAR_{key}")))
        .is_none_or(|id|!MYSTERY_GIFT_TEMP_VARS.contains(&id))});
}

#[cfg(test)]
#[path = "mystery_gift_menu_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mystery_gift_menu_lifecycle_tests.rs"]
mod native_mystery_gift_lifecycle;
