//! The POKé DUDE controller, separate from normal wild battles and Oak's
//! WEEDLE demonstration. Tables and command gates are from
//! `src/battle_controller_pokedude.c:2000-2705`.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{Mon, Pokedex};
use firered_data::encounters::EncounterRng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Course { Battle=0, Status=1, Matchups=2, Catching=3 }
impl Course {
    pub(crate) fn from_id(id:u8)->Option<Self> {Some(match id {0=>Self::Battle,1=>Self::Status,2=>Self::Matchups,3=>Self::Catching,_=>return None})}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DemoRequest { StatusBag, CatchingBag, MatchupsParty }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command { ChooseAction, ChooseMove, OpenBag, ChoosePokemon, UsedMove, GainedExp, FastAsleep, End }

#[derive(Clone, Copy, Debug)]
struct InputScript { cursor:[u8;2], delay:[u8;2] }
const fn pick(player:u8,foe:u8)->InputScript {InputScript {cursor:[player,foe],delay:[64,0]}}
// Retail US ROM 0x479008..0x479060 stores these four arrays adjacent.
// Matchups legitimately asks for a fourth action: the native controller reads
// its next array's first Fight row. Preserve that ROM continuation safely.
const ACTION_NATIVE:&[InputScript]=&[
    pick(0,0),InputScript {cursor:[4,4],delay:[0,0]},
    pick(0,0),pick(1,0),pick(0,0),
    pick(0,0),pick(2,0),pick(0,0),
    pick(0,0),pick(0,0),pick(1,0),
];
const REPEAT_MOVE:InputScript=InputScript {cursor:[255,255],delay:[0,0]};
const MOVE_BATTLE:&[InputScript]=&[pick(2,2),REPEAT_MOVE];
const MOVE_STATUS:&[InputScript]=&[pick(2,2),pick(2,0),pick(2,0),REPEAT_MOVE];
const MOVE_MATCHUPS:&[InputScript]=&[pick(2,0),pick(0,0),pick(0,0),REPEAT_MOVE];
const MOVE_CATCHING:&[InputScript]=&[pick(0,2),pick(2,2),REPEAT_MOVE];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct InputTick {pub cursor:u8,pub answer:Option<u8>,pub select_sound:bool}
#[derive(Clone, Debug, Default)]
pub(crate) struct BattlerInput {pub action_idx:usize,pub move_idx:usize,pub timer:u8}
impl BattlerInput {
    pub(crate) fn tick(&mut self,course:Course,side:usize,moves:bool,cursor:u8)->InputTick {
        let scripts=match (course,moves) {
            (Course::Battle,false)=>&ACTION_NATIVE[0..],(Course::Status,false)=>&ACTION_NATIVE[2..],
            (Course::Matchups,false)=>&ACTION_NATIVE[5..],(Course::Catching,false)=>&ACTION_NATIVE[8..],
            (Course::Battle,true)=>MOVE_BATTLE,(Course::Status,true)=>MOVE_STATUS,
            (Course::Matchups,true)=>MOVE_MATCHUPS,(Course::Catching,true)=>MOVE_CATCHING,
        };
        let index=if moves {&mut self.move_idx}else{&mut self.action_idx};
        let Some(script)=scripts.get(*index) else {return InputTick {cursor,..InputTick::default()}};
        let mut tick=InputTick {cursor,..InputTick::default()};
        if script.delay[side]==self.timer {
            self.timer=0;tick.answer=Some(script.cursor[side]);tick.select_sound=side==0;
            *index+=1;
            if scripts.get(*index).is_some_and(|next|next.cursor[side]==if moves {255}else{4}) {*index=0;}
        } else {
            if cursor!=script.cursor[side] && script.delay[side]/2==self.timer {tick.cursor=script.cursor[side];tick.select_sound=true;}
            self.timer=self.timer.wrapping_add(1);
        }
        tick
    }
}

#[derive(Clone, Copy, Debug)]
struct Header {command:Command,side:usize,text:&'static str,kind:u8}
const fn h(command:Command,side:usize,text:&'static str,kind:u8)->Header {Header {command,side,text,kind}}
const BATTLE_TEXT:&[Header]=&[
    h(Command::ChooseAction,0,"SpeedierBattlerGoesFirst",1),
    h(Command::UsedMove,1,"MyRattataFasterThanPidgey",1),
    h(Command::ChooseAction,0,"BattlersTakeTurnsAttacking",1),
    h(Command::GainedExp,0,"MyRattataWonGetsEXP",1),
];
const STATUS_TEXT:&[Header]=&[
    h(Command::ChooseAction,0,"UhOhRattataPoisoned",0),
    h(Command::ChooseAction,0,"UhOhRattataPoisoned",2),
    h(Command::OpenBag,0,"HealStatusRightAway",1),
    h(Command::UsedMove,1,"UsingItemTakesTurn",1),
    h(Command::GainedExp,0,"YayWeManagedToWin",1),
];
const MATCHUPS_TEXT:&[Header]=&[
    h(Command::UsedMove,1,"WaterNotVeryEffectiveAgainstGrass",1),
    h(Command::ChooseAction,0,"GrassEffectiveAgainstWater",1),
    h(Command::ChoosePokemon,0,"LetsTryShiftingMons",1),
    h(Command::UsedMove,1,"ShiftingUsesTurn",1),
    h(Command::ChooseAction,0,"ButterfreeDoubleResistsGrass",1),
    h(Command::ChooseMove,0,"ButterfreeGoodAgainstOddish",1),
    h(Command::GainedExp,0,"YeahWeWon",1),
];
const CATCHING_TEXT:&[Header]=&[
    h(Command::ChooseAction,0,"WeakenMonBeforeCatching",1),
    h(Command::ChooseAction,0,"WeakenMonBeforeCatching",0),
    h(Command::ChooseAction,0,"BestIfTargetStatused",1),
    h(Command::FastAsleep,1,"CantDoubleUpOnStatus",1),
    h(Command::OpenBag,0,"LetMeThrowBall",1),
    h(Command::End,0,"PickBestKindOfBall",1),
];

pub(crate) struct Pokedude {
    pub course:Course,
    pub inputs:[BattlerInput;2],
    pub message_no:usize,
    pub voice:Option<Voiceover>,
    pub selection:u8,
    pub demo:Option<DemoRequest>,
    pub demo_taken:bool,
    pub deferred_step:bool,
    pub recheck:bool,
    pub quit:bool,
    pub last_message:Vec<String>,
    pub exit_normal:Option<(u8,u8)>,
    pub exit_fast:Option<(u8,u8)>,
}
impl Pokedude {
    pub(crate) fn new(course:Course)->Self {Self {course,inputs:Default::default(),message_no:0,voice:None,selection:0,demo:None,demo_taken:false,deferred_step:false,recheck:false,quit:false,last_message:Vec::new(),exit_normal:None,exit_fast:None}}
    pub(crate) fn gate(&mut self,command:Command,side:usize)->Option<(&'static str,bool)> {
        let headers=match self.course {Course::Battle=>BATTLE_TEXT,Course::Status=>STATUS_TEXT,Course::Matchups=>MATCHUPS_TEXT,Course::Catching=>CATCHING_TEXT};
        let header=headers.get(self.message_no)?;
        if header.command!=command || header.side!=side {return None;}
        self.message_no+=1;
        (header.kind!=0).then_some((header.text,header.kind==2))
    }
    pub(crate) fn intercept(&mut self,command:Command,side:usize,per:usize)->bool {
        let Some((text,healthbox))=self.gate(command,side) else {return false;};
        self.inputs[side].timer=0;
        let mut voice=Voiceover::new(text,healthbox,command==Command::GainedExp,per);voice.command=command;
        self.voice=Some(voice);true
    }
    pub(crate) fn mix(&self,c:Rgba,obj:bool,player_healthbox:bool)->Rgba {
        // ResetPaletteFadeControl + BeginNormalPaletteFade reads Unfaded
        // again when B interrupts a voiceover; its previous dark wash is not
        // multiplied into the cancellation fade.
        if let Some((bg,object))=self.exit_normal {return crate::fade::blend_rgb(c,crate::fade::FadeColor::Black,if obj {object}else{bg});}
        let c=self.voice.as_ref().map_or(c,|v|crate::fade::blend_rgb(c,crate::fade::FadeColor::Black,v.coeff(obj,player_healthbox)));
        self.exit_fast.map_or(c,|(bg,object)|crate::fade::subtract_rgb555(c,if obj {object}else{bg}))
    }
    pub(crate) fn mix_voice_window(&self,c:Rgba)->Rgba {
        let c=self.exit_normal.map_or(c,|(bg,_)|crate::fade::blend_rgb(c,crate::fade::FadeColor::Black,bg));
        self.exit_fast.map_or(c,|(bg,_)|crate::fade::subtract_rgb555(c,bg))
    }
}

/// Source service states 0..4 / 0..6. A fade changes only its selected
/// palettes; the persistent coefficients preserve the initial darkening
/// while the temporary healthbox palettes are restored independently.
pub(crate) struct Voiceover {
    pub state:u8,pub healthbox:bool,pub exp:bool,
    pub command:Command,
    fade:Option<crate::fade::PaletteFade>,mask:u8,next_obj:bool,
    coeffs:[u8;3],pub page:crate::game::BattleLearnPage,se_left:u32,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum VoiceEffect {LoadHealthbox,SaveBg0,ZeroBg0,DrawFrame,Print,Select,Victory,RestoreBg0,RemoveFrame,FreeHealthbox,Return,Fade(u8,u8,u8)}

/// One invocation of the actual controller function. `printer_done` is the
/// native IsTextPrinterActive(24) predicate; palette stepping remains a CB2
/// service after this command's callback, rather than an aggregate timeout.
pub(crate) fn voice_callback(healthbox:bool,state:&mut u8,palette_busy:bool,printer_done:bool,new_a:bool,exp:bool)->Vec<VoiceEffect> {
    use VoiceEffect::*;let mut effects=Vec::new();
    match (healthbox,*state) {
        (_,0) if !palette_busy=>{if healthbox {effects.push(LoadHealthbox);}effects.push(Fade(1,0,8));*state+=1;},
        (false,1) if !palette_busy=>{effects.extend([SaveBg0,DrawFrame]);*state+=1;},
        (false,2)=>{effects.extend([ZeroBg0,Print]);*state+=1;},
        (true,1) if !palette_busy=>{effects.push(Fade(2,8,0));*state+=1;},
        (true,2) if !palette_busy=>{effects.push(DrawFrame);*state+=1;},
        (true,3)=>{effects.push(Print);*state+=1;},
        (false,3)|(true,4) if printer_done&&new_a=>{
            effects.push(Select);effects.push(if healthbox {Fade(2,0,8)}else{Fade(1,8,0)});*state+=1;
        },
        (true,5) if !palette_busy=>{effects.push(Fade(1,8,0));*state+=1;},
        (false,4)|(true,6) if !palette_busy=>{
            if exp {effects.push(Victory);}
            effects.push(if healthbox {FreeHealthbox}else{RestoreBg0});effects.extend([RemoveFrame,Return]);*state=0;
        },
        _=>{}
    }
    effects
}
impl Voiceover {
    fn new(label:&str,healthbox:bool,exp:bool,per:usize)->Self {
        static TEXT:std::sync::LazyLock<serde_json::Value>=std::sync::LazyLock::new(||
            serde_json::from_str(include_str!("../../../assets/text/lines.json")).expect("native text table"));
        let key=format!("Pokedude_Text_{label}");
        let text=TEXT["lines"].get(&key).and_then(serde_json::Value::as_str).expect("native Pokedude text");
        Self {state:0,healthbox,exp,command:Command::ChooseAction,fade:None,mask:0,next_obj:false,coeffs:[0;3],page:crate::game::BattleLearnPage::new(text,false,per),se_left:0}
    }
    fn begin_fade(&mut self,mask:u8,from:u8,to:u8) {
        self.mask=mask;
        self.fade=Some(crate::fade::PaletteFade::begin(4,from,to,crate::fade::FadeColor::Black,self.next_obj));
        self.copy_fade();
    }
    fn copy_fade(&mut self) {
        if let Some(f)=self.fade {
            if self.mask==1 {self.coeffs[0]=f.bg_coeff();self.coeffs[1]=f.obj_coeff();self.coeffs[2]=f.obj_coeff();}
            else {self.coeffs[2]=f.obj_coeff();}
            self.next_obj=!f.next_is_bg();
        }
    }
    pub(crate) fn coeff(&self,obj:bool,player_healthbox:bool)->u8 {self.coeffs[if player_healthbox {2}else if obj {1}else{0}]}
    pub(crate) fn visible(&self)->bool {if self.healthbox {self.state>=3}else{self.state>=2}}
    pub(crate) fn tick(&mut self,per:usize,input:&InputState)->(bool,Vec<crate::sfx::SfxRequest>) {
        let busy=self.fade.is_some_and(|f|f.active());let mut audio=Vec::new();let mut done=false;
        let text_done=if self.state==if self.healthbox {4}else{3} {
            let (end,events)=self.page.update_with_line_height(per,input,&mut self.se_left,15);audio.extend(events);end
        }else{false};
        let effects=voice_callback(self.healthbox,&mut self.state,busy,text_done,input.is_just_pressed(GbButton::A),self.exp);
        for effect in effects {match effect {
            VoiceEffect::Fade(mask,from,to)=>self.begin_fade(mask,from,to),
            VoiceEffect::Return=>done=true,
            // Page confirmation already emits the source SELECT cue.
            _=>{}
        }}
        if let Some(f)=&mut self.fade {f.tick();}self.copy_fade();
        (done,audio)
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        if !self.visible() {return;}
        crate::game::draw_field_message_frame(fb,false);
        for y in 120..152u32 {for x in 16..224u32 {fb.set_pixel(x,y,Rgba::rgb(255,255,255));}}
        let lines=self.page.lines();let (top,scroll,_)=self.page.scroll_view();
        let text_visible=self.state>=if self.healthbox {4}else{3};
        let mut count=if text_visible {self.page.revealed().saturating_sub(lines.iter().take(top).map(|s|s.chars().count()).sum::<usize>())}else{0};
        let mut layer=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        for (row,line) in lines.iter().skip(top).take(3).enumerate() {
            let shown:String=line.chars().take(count).collect();
            draw_native_male_text(&mut layer,16,121+15*row as i32-scroll,&shown);
            count=count.saturating_sub(line.chars().count());
        }
        for y in 120..152u32 {for x in 16..224u32 {if let Some(c)=layer.get_pixel(x,y).filter(|c|c.a!=0) {fb.set_pixel(x,y,c);}}}
        if text_visible && self.page.native_prompt_waiting() {
            let row=lines.len().saturating_sub(top+1).min(1);
            let line=lines.get(top+row).map(String::as_str).unwrap_or("");
            let x=16+crate::teachy_tv_render::male_text_width(line);
            draw_native_down_arrow(fb,x,121+15*row as i32,self.page.native_arrow_frame(),(16,120,224,152));
        }
    }
}

/// FONT_MALE, copied from the retail glyph sheets, uses its own widths.
fn draw_native_male_text(fb:&mut FrameBuffer,mut x:i32,y:i32,text:&str) {
    let glyphs=include_bytes!("../../../assets/teachy_tv_native/male.shades");
    let widths=include_bytes!("../../../assets/teachy_tv_native/male.widths");
    for code in firered_data::LatinFont::expand_codes(text) {
        let width=widths.get(code as usize).copied().unwrap_or(6) as i32;
        for dy in 0..14i32 {for dx in 0..width {
            let shade=glyphs.get(code as usize*256+dy as usize*16+dx as usize).copied().unwrap_or(0);
            let color=match shade {1=>Rgba::rgb(99,99,99),2=>Rgba::rgb(214,214,206),_=>continue};
            let (px,py)=(x+dx,y+dy);
            if px>=0 && py>=0 && px<240 && py<160 {fb.set_pixel(px as u32,py as u32,color);}
        }}
        x+=width;
    }
}

/// The font's original arrow, not the dark alternate used by the ordinary
/// battle textbox. Native TextPrinterDrawDownArrow redraws every9 callbacks.
pub(crate) fn draw_native_down_arrow(fb:&mut FrameBuffer,x:i32,y:i32,phase:usize,clip:(i32,i32,i32,i32)) {
    let data=include_bytes!("../../../assets/teachy_tv_native/down_arrows.shades");
    let frame_x=[0,16,32,16][phase%4];
    for dy in 0..12i32 {for dx in 0..10i32 {
        let index=usize::from(data[dy as usize*128+frame_x+dx as usize]);
        let (px,py)=(x+dx,y+dy);
        if index!=0 && px>=clip.0 && py>=clip.1 && px<clip.2 && py<clip.3 {
            let color=firered_data::text_codes::WINDOW_PALETTE[index];fb.set_pixel(px as u32,py as u32,Rgba::rgb(color[0],color[1],color[2]));
        }
    }}
}

/// The original CreateMonWithGenderNatureLetter rejection loop consumes
/// Random32 (low half first), keeps IV=0, and uses the real player's OT ID.
pub(crate) fn parties(dex:&Pokedex,course:Course,rng:&mut EncounterRng,ot_id:u32)->(Vec<Mon>,Mon) {
    fn mon(dex:&Pokedex,rng:&mut EncounterRng,ot:u32,species:&str,level:u8,moves:&[&str],nature:u8)->Mon {
        let ratio=dex.species(species).map_or(127,|s|s.gender_ratio);
        let personality=loop {let p=rng.next(65536)|(rng.next(65536)<<16);if p%25==u32::from(nature) && (p&255)>=u32::from(ratio) {break p;}};
        let mut mon=Mon::new_with_ivs(dex,species,level,moves,[0;6]);
        mon.ot_id=ot;mon.apply_personality(personality,dex);mon.hp=mon.max_hp;mon.shiny=mon.shiny_value()<8;mon
    }
    let rattata=|rng:&mut EncounterRng|mon(dex,rng,ot_id,"RATTATA",15,&["TACKLE","TAIL_WHIP","HYPER_FANG","QUICK_ATTACK"],1);
    let butterfree=|rng:&mut EncounterRng,catch:bool|mon(dex,rng,ot_id,"BUTTERFREE",15,if catch {&["CONFUSION","POISON_POWDER","SLEEP_POWDER","STUN_SPORE"]}else{&["CONFUSION","POISON_POWDER","STUN_SPORE","SLEEP_POWDER"]},19);
    match course {
        Course::Battle=>{let party=vec![rattata(rng)];(party,mon(dex,rng,ot_id,"PIDGEY",18,&["TACKLE","SAND_ATTACK","GUST","QUICK_ATTACK"],4))},
        Course::Status=>{let party=vec![rattata(rng)];(party,mon(dex,rng,ot_id,"ODDISH",14,&["ABSORB","SWEET_SCENT","POISON_POWDER"],19))},
        Course::Matchups=>{let party=vec![mon(dex,rng,ot_id,"POLIWAG",15,&["WATER_GUN","HYPNOSIS","BUBBLE"],19),butterfree(rng,false)];(party,mon(dex,rng,ot_id,"ODDISH",14,&["ABSORB","SWEET_SCENT","POISON_POWDER"],19))},
        Course::Catching=>{let party=vec![butterfree(rng,true)];(party,mon(dex,rng,ot_id,"JIGGLYPUFF",11,&["SING","DEFENSE_CURL","POUND"],23))},
    }
}

#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/battle.rs"]
mod tests;
