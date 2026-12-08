//! B_WIN_MSG's raw printer and the controller which owns its exec flag.
//! Glyphs, prompt/scroll/control codes and DMA use the existing native window.
//! The caller remains responsible for sprites, battle scripts and input owners.
use dotzuki_engine::render::{FrameBuffer,Rgba};
use dotzuki_renderer::input::InputState;
use crate::mail_message::{MailMessage,Sound,Error};
pub(crate) mod double_intro;
pub(crate) mod trainer_intro;
pub(crate) mod wild_intro;
pub(crate) mod escape;
pub(crate) mod learning;

#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct Policy {
    pub text_speed:u8,
    pub link:bool,
    pub pokedude:bool,
    pub quest_log_playback:bool,
}

/// Literal text is already expanded by the battle host. Keep native name
/// encoding (including accents/gender) and append control bytes separately.
/// Native imported names can use `Message::from_raw` without Unicode conversion.
pub(crate) fn expanded(text:&str)->Vec<u8> {
    let mut raw=Vec::new();
    for (index,line) in text.split('\n').enumerate() {
        if index!=0 {raw.push(0xfe);}
        let part=firered_data::quest_log::text::encode_name(line);
        raw.extend_from_slice(&part[..part.len().saturating_sub(1)]);
    }
    raw
}

pub(crate) type WindowPool = (
    firered_data::TextWindow,
    Option<firered_data::TextWindow>,
    bool,
);

pub(crate) struct Message {
    string_id:u16,
    printer:MailMessage,
    controller_pending:bool,
    error:Option<Error>,
    visible_epoch:u64,
}
impl Message {
    pub(crate) fn new(string_id:u16,text:&str,suffix:&[u8],policy:Policy)->Self {
        let mut raw=expanded(text);raw.extend_from_slice(suffix);raw.push(0xff);
        Self::from_raw(string_id,raw,policy)
    }
    pub(crate) fn from_raw(string_id:u16,raw:Vec<u8>,policy:Policy)->Self {
        Self::from_raw_with_pool(string_id, raw, policy, None, false, 0)
    }
    pub(crate) fn from_raw_with_pool(
        string_id: u16,
        raw: Vec<u8>,
        policy: Policy,
        pool: Option<WindowPool>,
        live_replace: bool,
        prev_epoch: u64,
    ) -> Self {
        Self {
            string_id,
            printer: MailMessage::battle_with_pool(
                raw,
                policy.text_speed,
                policy.link,
                policy.pokedude,
                policy.quest_log_playback,
                pool,
                live_replace,
            )
            .expect("valid expanded B_WIN_MSG"),
            controller_pending: true,
            error: None,
            visible_epoch: prev_epoch.wrapping_add(1),
        }
    }
    pub(crate) fn into_pool(self) -> (Option<WindowPool>, u64) {
        let epoch = self.visible_epoch;
        (self.printer.into_window_pool(), epoch)
    }
    #[inline]
    pub(crate) fn visible_epoch(&self) -> u64 {
        self.visible_epoch
    }
    #[inline]
    pub(crate) fn visible_window(&self) -> Option<&firered_data::TextWindow> {
        self.printer.visible()
    }
    /// CB1 runs the director before controllers. This return is sampled by
    /// the director; it cannot see printer EOS from the current CB2.
    pub(crate) fn complete(&self)->bool {!self.controller_pending && self.error.is_none()}
    /// Controllers in CB1 first sample last CB2's active flag, then the current
    /// CB2 runs RunTextPrinters. EOS N -> flag clear N+1 -> director N+2.
    pub(crate) fn tail(&mut self,input:&InputState,se_playing:bool)->Vec<Sound> {
        if self.error.is_some() {return Vec::new();}
        self.controller();self.printer(input,se_playing)
    }
    pub(crate) fn controller(&mut self) {
        if self.error.is_none() && !self.printer.active() {self.controller_pending=false;}
    }
    pub(crate) fn printer(&mut self,input:&InputState,se_playing:bool)->Vec<Sound> {
        if self.error.is_none() {
            if let Err(error)=self.printer.run(input,se_playing) {self.error=Some(error);}
        }
        self.printer.take_sounds()
    }
    pub(crate) fn reuse_window(&mut self,previous:&Self) {
        self.printer.reuse_window(&previous.printer).expect("same B_WIN_MSG");
        self.visible_epoch = previous.visible_epoch.wrapping_add(1);
    }
    pub(crate) fn vblank(&mut self) {
        if self.printer.vblank_changed() {
            self.visible_epoch = self.visible_epoch.wrapping_add(1);
        }
    }
    pub(crate) fn free_window_buffer(&mut self) {self.printer.free_window_buffer();}
    #[cfg(test)]
    pub(crate) fn debug_original_bytes_for_name_test(&self)->Vec<u8> {
        self.printer.debug_snapshot()["raw"].as_array().expect("actual printer bytes")
            .iter().map(|value|value.as_u64().unwrap() as u8).collect()
    }
    pub(crate) fn projection(&self)->serde_json::Value {
        let mut value=self.printer.battle_projection();
        value["string_id"]=self.string_id.into();
        value["controller_pending"]=self.controller_pending.into();
        value["error"]=self.error.as_ref().map(|e|format!("{e:?}")).into();
        value
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer,mix:impl Fn(Rgba)->Rgba) {
        let Some(pixels)=self.printer.visible() else {return;};
        let pal: [[u8; 4]; 16] = std::array::from_fn(|i| {
            let rgb = firered_data::battle_bg::textbox_color(i);
            let c = mix(Rgba::rgb(rgb[0], rgb[1], rgb[2]));
            [c.r, c.g, c.b, c.a]
        });
        if fb.width == 240 && fb.height >= 152 {
            for y in 0..32usize {
                let row_off = ((y + 120) * 240 + 8) * 4;
                for x in 0..224usize {
                    let c = pal[usize::from(pixels.at(x, y)) & 15];
                    let d = row_off + x * 4;
                    fb.data[d..d + 4].copy_from_slice(&c);
                }
            }
        } else {
            for y in 0..32usize {
                for x in 0..224usize {
                    let c = pal[usize::from(pixels.at(x, y)) & 15];
                    fb.set_pixel(x as u32 + 8, y as u32 + 120, Rgba::new(c[0], c[1], c[2], c[3]));
                }
            }
        }
    }
}

/// Consecutive original capture instructions after the nickname printer.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum NicknameCommand { WaitState, ResetState, CreateChoice, Input, DeclineBranch }


#[cfg(test)]
#[path = "battle_text/original_control.rs"]
mod original_control;
#[cfg(test)]
#[path = "battle_text/replacement_control.rs"]
mod replacement_control;

/// Native gCaughtMonStringIds selection and expanded original PC text. The
/// same typed result is used by the message host and actual PC placement.
#[derive(Clone, Debug)]
pub(crate) struct PcTransferText {
    pub string_id: u16,
    pub text: String,
    pub raw: Vec<u8>,
}
const PC_TEMPLATE_0: &[u8] = &[0xfd, 0x3, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe8, 0xe6, 0xd5, 0xe2, 0xe7, 0xda, 0xd9, 0xe6, 0xe6, 0xd9, 0xd8, 0x0, 0xe8, 0xe3, 0xfe, 0xcd, 0xe3, 0xe1, 0xd9, 0xe3, 0xe2, 0xd9, 0xb4, 0xe7, 0x0, 0xca, 0xbd, 0xad, 0xfb, 0xc3, 0xe8, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe4, 0xe0, 0xd5, 0xd7, 0xd9, 0xd8, 0x0, 0xdd, 0xe2, 0x0, 0xfe, 0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x2, 0xad, 0xb2, 0xff];
const PC_TEMPLATE_1: &[u8] = &[0xfd, 0x3, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe8, 0xe6, 0xd5, 0xe2, 0xe7, 0xda, 0xd9, 0xe6, 0xe6, 0xd9, 0xd8, 0x0, 0xe8, 0xe3, 0xfe, 0xbc, 0xc3, 0xc6, 0xc6, 0xb4, 0xcd, 0x0, 0xca, 0xbd, 0xad, 0xfb, 0xc3, 0xe8, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe4, 0xe0, 0xd5, 0xd7, 0xd9, 0xd8, 0x0, 0xdd, 0xe2, 0x0, 0xfe, 0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x2, 0xad, 0xb2, 0xff];
const PC_TEMPLATE_2: &[u8] = &[0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x4, 0xb2, 0x0, 0xe3, 0xe2, 0xfe, 0xcd, 0xe3, 0xe1, 0xd9, 0xe3, 0xe2, 0xd9, 0xb4, 0xe7, 0x0, 0xca, 0xbd, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xda, 0xe9, 0xe0, 0xe0, 0xad, 0xfb, 0xfd, 0x3, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe8, 0xe6, 0xd5, 0xe2, 0xe7, 0xda, 0xd9, 0xe6, 0xe6, 0xd9, 0xd8, 0x0, 0xe8, 0xe3, 0xfe, 0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x2, 0xad, 0xb2, 0xff];
const PC_TEMPLATE_3: &[u8] = &[0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x4, 0xb2, 0x0, 0xe3, 0xe2, 0xfe, 0xbc, 0xc3, 0xc6, 0xc6, 0xb4, 0xcd, 0x0, 0xca, 0xbd, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xda, 0xe9, 0xe0, 0xe0, 0xad, 0xfb, 0xfd, 0x3, 0x0, 0xeb, 0xd5, 0xe7, 0x0, 0xe8, 0xe6, 0xd5, 0xe2, 0xe7, 0xda, 0xd9, 0xe6, 0xe6, 0xd9, 0xd8, 0x0, 0xe8, 0xe3, 0xfe, 0xbc, 0xc9, 0xd2, 0x0, 0xb1, 0xfd, 0x2, 0xad, 0xb2, 0xff];
const PC_DISPLAY: [&str;4] = [
    "{STR_VAR_2} was transferred to\nSomeone's PC.\\pIt was placed in \nBOX “{STR_VAR_1}.”",
    "{STR_VAR_2} was transferred to\nBILL'S PC.\\pIt was placed in \nBOX “{STR_VAR_1}.”",
    "BOX “{STR_VAR_3}” on\nSomeone's PC was full.\\p{STR_VAR_2} was transferred to\nBOX “{STR_VAR_1}.”",
    "BOX “{STR_VAR_3}” on\nBILL'S PC was full.\\p{STR_VAR_2} was transferred to\nBOX “{STR_VAR_1}.”",
];
pub(crate) fn pc_transfer_text(box_name:&str,nickname:&str,old_box:&str,bills_pc:bool,full:bool)->PcTransferText {
    let index=usize::from(bills_pc)+2*usize::from(full);
    let template=[PC_TEMPLATE_0,PC_TEMPLATE_1,PC_TEMPLATE_2,PC_TEMPLATE_3][index];
    let names=[box_name,nickname,old_box];
    let native=names.map(firered_data::quest_log::text::encode_name);
    let mut raw=Vec::new();let mut at=0;
    while at<template.len() {
        if template[at]==0xfd {
            let slot=usize::from(template[at+1]-2);
            raw.extend(native[slot].iter().copied().take_while(|b|*b!=0xff));at+=2;
        } else {raw.push(template[at]);at+=1;}
    }
    // Only original template tokens are expanded; injected name contents are
    // never scanned again as control/placeholder syntax.
    let mut text=String::new();let mut remaining=PC_DISPLAY[index];
    while let Some(at)=remaining.find("{STR_VAR_") {
        text.push_str(&remaining[..at]);let token=&remaining[at..at+11];
        let slot=match token {"{STR_VAR_1}"=>0,"{STR_VAR_2}"=>1,"{STR_VAR_3}"=>2,_=>unreachable!()};
        text.push_str(names[slot]);remaining=&remaining[at+11..];
    }
    text.push_str(remaining);
    PcTransferText {string_id:367+index as u16,text,raw}
}


/// BufferStringBattle(STRINGID_INTROSENDOUT): the player/single branch selects
/// sText_GoPkmn. It is a special string ID, not gBattleStringsTable[1].
const INTRO_GO_PLAYER_SINGLE: &[u8] = include_bytes!("../../../assets/battle_native_text/go_player_single.bin");
const INTRO_GO_PLAYER_DISPLAY: &str = "Go! {B_PLAYER_MON1_NAME}!";
pub(crate) struct IntroPlayerSingleText {pub display:String,pub raw:Vec<u8>}
fn intro_player_single_raw(nickname:&[u8])->Vec<u8> {
    // Original FD05/GetMonData PLAYER_LEFT + StringGet_Nickname. Names are
    // copied as bytes, never recursively expanded as more template syntax.
    let end=nickname.iter().position(|&b|b==0xff).unwrap_or(nickname.len()).min(10);
    let name=&nickname[..end];let mut out=Vec::new();let mut at=0;
    while at<INTRO_GO_PLAYER_SINGLE.len() {
        let byte=INTRO_GO_PLAYER_SINGLE[at];
        if byte==0xfd {
            assert_eq!(INTRO_GO_PLAYER_SINGLE.get(at+1),Some(&5),"unimplemented Go template placeholder");
            out.extend_from_slice(name);at+=2;
        }else{out.push(byte);at+=1;if byte==0xff{break;}}
    }
    assert_eq!(out.last(),Some(&0xff),"original Go template must own EOS");out
}
pub(crate) fn intro_player_single(raw_flags:u32,nickname:&str)->IntroPlayerSingleText {
    assert_eq!(raw_flags&1,0,"double intro must use its own native template");
    let encoded=firered_data::quest_log::text::encode_name(nickname);
    let raw=intro_player_single_raw(&encoded);
    // This String is a portable debug/legacy projection only. The actual
    // window and controller consume the original expanded native bytes above.
    // Legal English naming-screen characters are one native byte each.
    let display_name=nickname.chars().take(10).collect::<String>();
    IntroPlayerSingleText {display:INTRO_GO_PLAYER_DISPLAY.replacen("{B_PLAYER_MON1_NAME}",&display_name,1),raw}
}
#[cfg(test)]
#[path = "battle_text/intro_player_single_original.rs"]
mod intro_player_single_original;
