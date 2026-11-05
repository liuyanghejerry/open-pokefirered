//! Sacred Ash's automatic Party callbacks. There is no target input or PSA.
use super::*;

#[derive(Clone, Copy, Default)]
struct Member { present: bool, hp: u16, max_hp: u16, status: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Phase { Start, Hp, Report, Next, Close, Done }
#[derive(Clone, Copy, Debug)]
enum Effect {
    Hp(u8,u16), Sound, Ailment(u8), Level(u8), Animate(u8,bool), Amount(u16),
    Print(bool,bool), CopyBg, Record(u8), Consume, Close, Nickname(u8), Expand,
}
impl Effect {
    #[cfg(test)]
    fn wire(self) -> [u64;3] {
        match self {
            Self::Hp(s,h)=>[1,s.into(),h.into()], Self::Sound=>[2,0,0],
            Self::Ailment(s)=>[3,s.into(),0], Self::Level(s)=>[4,s.into(),0],
            Self::Animate(s,a)=>[5,s.into(),u64::from(a)],Self::Amount(n)=>[6,n.into(),0],
            Self::Print(restored,keep)=>[7,u64::from(restored),u64::from(keep)],Self::CopyBg=>[8,2,0],
            Self::Record(s)=>[9,s.into(),0],Self::Consume=>[10,1,0],Self::Close=>[11,0,0],
            Self::Nickname(s)=>[12,s.into(),0],Self::Expand=>[13,1,0],
        }
    }
}
pub(super) struct Ash {
    phase: Phase,
    pub(super) slot: u8,
    used: bool,
    had_effect: bool,
    last: u8,
    first: Option<u8>,
    visual: u8,
    hp: u16,
    max_hp: u16,
    start_hp: u16,
    left: u16,
}
impl Ash {
    fn from_members(party: &[Member;6]) -> Self {
        let slot=party.iter().position(|m|m.present&&m.hp==0).unwrap_or(0) as u8;
        Self {phase:Phase::Start,slot,used:false,had_effect:false,last:0,first:None,
            visual:slot,hp:0,max_hp:0,start_hp:0,left:0}
    }
    pub(super) fn new(game:&FireRedGame)->Self {Self::from_members(&members(game))}
    pub(super) fn debug(&self)->serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"slot":self.slot,
            "used_on_slot":self.used,"had_effect":self.had_effect,"last_slot":self.last,
            "first_used":self.first,"visual_slot":self.visual,"hp":self.hp,"max_hp":self.max_hp,"left":self.left})
    }
    fn use_slot(&mut self, party:&[Member;6], out:&mut Vec<Effect>) {
        let mon=party[usize::from(self.slot)];
        // The original table has REVIVE + full HP, without status/PP/friendship
        // flags or an egg check. Normal eggs already have positive HP.
        if !mon.present || mon.hp!=0 || mon.max_hp==0 {self.phase=Phase::Next;return;}
        out.extend([Effect::Hp(self.slot,mon.max_hp),Effect::Sound]);
        if !self.had_effect {self.first=Some(self.slot);}
        out.push(Effect::Ailment(self.slot));
        if !mon.status {out.push(Effect::Level(self.slot));}
        out.extend([Effect::Animate(self.last,false),Effect::Animate(self.slot,true)]);
        self.visual=self.slot;
        self.hp=mon.hp;self.start_hp=mon.hp;self.max_hp=mon.max_hp;self.left=mon.max_hp-mon.hp;
        self.used=true;self.had_effect=true;self.phase=Phase::Hp;
    }
    fn step(&mut self,party:&[Member;6],fade_active:bool,printer_active:bool)->Vec<Effect> {
        let mut out=Vec::new();
        match self.phase {
            Phase::Start if !fade_active=>{
                self.used=false;self.had_effect=false;self.last=self.slot;
                self.use_slot(party,&mut out);
            }
            Phase::Hp=>{
                self.hp+=1;self.left-=1;out.push(Effect::Hp(self.slot,self.hp));
                if self.left==0||self.hp==0||self.hp==self.max_hp {
                    if self.hp>self.start_hp {out.push(Effect::Amount(self.hp-self.start_hp));}
                    self.phase=Phase::Report;
                }
            }
            Phase::Report=>{
                out.extend([Effect::Nickname(self.slot),Effect::Expand,Effect::Print(true,false),Effect::CopyBg]);
                self.phase=Phase::Next;
            }
            Phase::Next if !printer_active=>{
                if self.used {self.used=false;self.last=self.slot;}
                self.slot+=1;
                if self.slot==6 {
                    if self.had_effect {out.extend([Effect::Record(self.first.unwrap()),Effect::Consume]);}
                    else {out.extend([Effect::Print(false,true),Effect::CopyBg]);}
                    self.phase=Phase::Close;self.slot=0;
                } else {self.use_slot(party,&mut out);}
            }
            Phase::Close if !printer_active=>{out.push(Effect::Close);self.phase=Phase::Done;}
            _=>{}
        }
        out
    }
}
fn members(game:&FireRedGame)->[Member;6] {
    std::array::from_fn(|i|game.party.get(i).map_or(Member::default(),|m|Member {
        present:true,hp:m.hp,max_hp:m.max_hp,status:m.status.is_some_and(|s|!s.is_none())}))
}
fn expanded_text(restored:bool,vars:[&str;2])->Vec<u8> {
    let raw:&[u8]=if restored {include_bytes!("../../../assets/sacred_ash_native/Restored.bin")}
        else {include_bytes!("../../../assets/sacred_ash_native/NoEffect.bin")};
    let mut out=Vec::new();let mut i=0;
    while i<raw.len() {
        if raw[i]==0xfd&&i+1<raw.len()&&matches!(raw[i+1],2|3) {
            let mut encoded=firered_data::quest_log::text::encode_name(vars[usize::from(raw[i+1]-2)]);
            encoded.pop();out.extend(encoded);i+=2;
        } else {out.push(raw[i]);i+=1;}
    }
    out
}
impl Medicine {
    pub(super) fn ash_step(&mut self,game:&mut FireRedGame,res:&mut Resources)->Action {
        let mut ash=self.ash.take().unwrap();
        let fade=res.fade_active();
        let effects=ash.step(&members(game),fade,self.printer_task);
        let mut action=Action::None;
        for effect in effects {
            match effect {
                Effect::Hp(slot,hp)=>game.party[usize::from(slot)].hp=hp,
                Effect::Sound=>{game.sfx.play(firered_data::sfx::SE_USE_ITEM);}
                Effect::Nickname(slot)=>game.script_strings[0]=game.party[usize::from(slot)].display_name().into(),
                Effect::Amount(n)=>game.script_strings[1]=n.to_string(),
                Effect::Print(restored,keep)=>{
                    let text=if restored {format!("{}'s HP was restored\nby {} point(s).",game.script_strings[0],game.script_strings[1])}
                        else {"It won't have any effect.".into()};
                    let raw=expanded_text(restored,[&game.script_strings[0],&game.script_strings[1]]);
                    self.print_raw(game,res,raw,text,keep);
                }
                Effect::Record(slot)=>{
                    let species=game.pokedex.native_species_id(game.party[usize::from(slot)].species_data()).unwrap_or(0);
                    let payload=firered_data::quest_log::UsedItem{item:self.item,species,param:0xffff}.payload();
                    game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT,&payload);
                }
                Effect::Consume=>{game.bag.take(&self.name);}
                Effect::Close=>action=Action::CloseParty,
                // The shared Party renderer derives these decorations from the
                // selected slot and current Mon; MailMessage owns its BG copy.
                Effect::Ailment(_)|Effect::Level(_)|Effect::Animate(_,_)|Effect::Expand|Effect::CopyBg=>{},
            }
        }
        self.cursor.slot=ash.slot;self.hp=ash.hp;self.start_hp=ash.start_hp;self.target_hp=ash.max_hp;
        self.display_hp=(ash.had_effect&&ash.slot==ash.visual).then_some(ash.hp);
        if let Some(menu)=&mut game.menu {menu.party_cursor=usize::from(ash.visual);}
        self.ash=Some(ash);action
    }

    /// The effect refreshes the ailment/level before the first HP task. Keep
    /// the old HP window for that frame without bringing back the FNT OBJ.
    pub(super) fn draw_ash_effect_frame(&self,game:&FireRedGame,fb:&mut FrameBuffer,
        fade:&crate::fade::PaletteFade,std_message_visible:bool)->bool {
        if self.ash.is_none(){return false;}
        let slot=usize::from(self.cursor.slot);
        let Some(display)=self.display_hp else{return false;};
        let Some(mon)=game.party.get(slot).filter(|m|m.hp!=display) else{return false;};
        let Some(menu)=&game.menu else{return false;};
        let _=mon;
        menu.draw_give_party_faded(fb,&game.party,fade,std_message_visible);
        let mut old_party=game.party.clone();old_party[slot].hp=display;
        let mut hp_window=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        menu.draw_give_party_faded(&mut hp_window,&old_party,fade,std_message_visible);
        let layout=firered_data::party_menu::Layout::Single;
        let (ox,oy)=crate::studio_ui::party_menu().map(|s|s.origin(layout,slot)).unwrap_or_else(||layout.window_origin(slot));
        for &(x,y,w,h) in &layout.info_rects(slot)[3..6] {
            for py in oy+y..oy+y+h {for px in ox+x..ox+x+w {
                if (0..240).contains(&px)&&(0..160).contains(&py) {
                    let at=(py as usize*240+px as usize)*4;
                    fb.data[at..at+4].copy_from_slice(&hp_window.data[at..at+4]);
                }
            }}
        }
        true
    }
}

#[cfg(test)]
#[path="party_sacred_ash_tests.rs"]
mod tests;
