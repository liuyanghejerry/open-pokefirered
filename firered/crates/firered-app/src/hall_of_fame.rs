//! Normal Hall-of-Fame ceremony, `src/hall_of_fame.c:InitHallOfFameScreen`
//! through `SetWarpsToRollCredits`. Save I/O belongs to the Game adapter.
//!
//! One tick is one main callback: task first, then sprite callbacks, then
//! palette update. The failure overlay replaces that callback, as the original
//! global RunSaveFailedScreen does. No field controller runs behind this UI.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{encounters::EncounterRng, hall_of_fame::HallOfFameTeam};
use crate::fade::{FadeColor, PaletteFade};

const BG_TILES: &[u8] = include_bytes!("../../../assets/hall_of_fame/bg_tiles.bin");
const BG_PAL: &[u8] = include_bytes!("../../../assets/hall_of_fame/bg_palette.bin");
const CONFETTI: &[u8] = include_bytes!("../../../assets/hall_of_fame/confetti.bin");
const DIALOG: &[u8] = include_bytes!("../../../assets/hall_of_fame/dialog_tiles.bin");
const DIALOG_PAL: &[u8] = include_bytes!("../../../assets/hall_of_fame/dialog_palette.bin");
const STD: &[u8] = include_bytes!("../../../assets/hall_of_fame/std_tiles.bin");
const STD_PAL: &[u8] = include_bytes!("../../../assets/hall_of_fame/std_palette.bin");
const FAILED_PAL: &[u8] = include_bytes!("../../../assets/hall_of_fame/save_failed_palette.bin");
const EGG: &[u8] = include_bytes!("../../../assets/hall_of_fame/egg_front.bin");
const DEOXYS: &[u8] = include_bytes!("../../../assets/hall_of_fame/deoxys_front.bin");
const FULL: [[i16; 4]; 6] = [[120,210,120,40],[326,220,56,40],[-86,220,184,40],
    [120,-62,120,88],[-70,-92,200,88],[310,-92,40,88]];
const HALF: [[i16; 4]; 3] = [[120,234,120,64],[326,244,56,64],[-86,244,184,64]];

#[derive(Clone, Debug)]
pub(crate) struct TrainerInfo {
    pub name: String,
    pub tid: u32,
    pub female: bool,
    pub hours: u16,
    pub minutes: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action { PrepareSave, Save, RetrySave { max_attempts: u8 }, Credits }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AudioCue {
    StartBgm(u16), PlaySe(u16), Cry(String), FadeBgm(u8), BgmVolume(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Init(u8), Background(u8), FadeIn, InitMon, InitSave, TrySave,
    DelaySave, StartMons, DisplayMon, WaitMon, AnotherMon, Welcome,
    Confetti, Border, SpawnTrainer, Trainer, ExitInput, ExitPalette, Exit, Done,
}

#[derive(Clone, Copy, Debug)]
struct MonSprite { x: i16, y: i16, dst: (i16,i16), arrived: bool, behind: bool, tint: u8 }
impl MonSprite {
    fn tick(&mut self) {
        // The two independent comparisons are intentional original code, not
        // a clamp/interpolation: each valid source coordinate lands exactly.
        if (self.x,self.y)!=self.dst {
            if self.x<self.dst.0 {self.x+=15;}
            if self.x>self.dst.0 {self.x-=15;}
            if self.y<self.dst.1 {self.y+=10;}
            if self.y>self.dst.1 {self.y-=10;}
        } else {self.arrived=true;}
    }
}

#[derive(Clone, Debug)]
struct Confetti { slot:u8, x:i16, y:i16, x2:i16, y2:i16, angle:i16, fast:bool, image:u8 }
impl Confetti {
    fn tick(&mut self,rng:&mut EncounterRng)->bool {
        if self.y2>120 {return false;}
        self.y2+=1+i16::from(self.fast);
        let amplitude=rng.next(4) as i32+8;
        // Signed C division truncates toward zero (including negative sine).
        self.x2=(amplitude*i32::from(firered_data::trig::sine_table()[self.angle as u8 as usize])/256) as i16;
        self.angle=self.angle.wrapping_add(4);true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dialog { None, Saving, Mon, Welcome, League }
#[derive(Clone, Debug)]
struct SaveFailure { state:u8, outcome:Option<bool>, awaiting_retry:bool }

pub(crate) struct HallOfFameScreen {
    team:HallOfFameTeam,
    trainer:TrainerInfo,
    phase:Phase,
    callback:u64,
    mon_index:usize,
    mon_count:usize,
    counter:u16,
    sprites:[Option<MonSprite>;6],
    portraits:[Option<Vec<u8>>;6],
    confetti:Vec<Confetti>,
    dialog:Dialog,
    bg_visible:bool,
    border_b:u8,
    trainer_x:Option<i16>,
    trainer_info:bool,
    live_play_time:(u16,u16),
    printed_play_time:(u16,u16),
    fade:Option<PaletteFade>,
    exit_copy:bool,
    awaiting_save:bool,
    failed:Option<SaveFailure>,
    last_save_error:Option<String>,
    audio:Vec<AudioCue>,
}

impl HallOfFameScreen {
    pub(crate) fn new(team:HallOfFameTeam,trainer:TrainerInfo)->Self {
        let dex=firered_data::Pokedex::shared();
        let portraits=std::array::from_fn(|i| {
            let mon=&team.mons[i];
            if mon.is_empty() {return None;}
            if mon.species==412 {return Some(EGG.to_vec());}
            let species=mon.species_name(dex)?;
            // Source LoadSpecialPokePic -> DuplicateDeoxysTiles copies the
            // second0x800 bytes into the visible front image in FireRed.
            let image=if species=="DEOXYS" {std::borrow::Cow::Borrowed(DEOXYS)}else{
                firered_data::IconDb::shared().front_for(&species,mon.personality)?
            };
            Some(if mon.is_shiny() {
                firered_data::battle_bg::tint_shiny(&species,&image).unwrap_or_else(||image.to_vec())
            } else {image.to_vec()})
        });
        let mon_count=team.mons.iter().filter(|m|!m.is_empty()).count();
        let play_time=(trainer.hours,trainer.minutes);
        Self {team,trainer,phase:Phase::Init(0),callback:0,mon_index:0,mon_count,counter:0,
            sprites:[None;6],portraits,confetti:Vec::new(),dialog:Dialog::None,bg_visible:false,
            border_b:7,trainer_x:None,trainer_info:false,live_play_time:play_time,printed_play_time:play_time,fade:None,exit_copy:false,
            awaiting_save:false,failed:None,last_save_error:None,audio:Vec::new()}
    }

    pub(crate) fn team(&self)->&HallOfFameTeam {&self.team}
    pub(crate) fn set_play_time(&mut self,hours:u16,minutes:u16) {self.live_play_time=(hours,minutes);}
    pub(crate) fn take_audio(&mut self)->Vec<AudioCue> {std::mem::take(&mut self.audio)}
    fn se(&mut self,name:&str) {if let Some(id)=firered_data::sfx::id_of(name) {self.audio.push(AudioCue::PlaySe(id));}}

    /// Called exactly once for each requested real I/O operation. Retry's
    /// result is the outcome of at most three real attempts by the owner.
    pub(crate) fn save_completed(&mut self,result:Result<(),String>) {
        if let Some(f)=self.failed.as_mut() {
            if f.state==5 && f.awaiting_retry {
                f.awaiting_retry=false;f.outcome=Some(result.is_ok());f.state=6;
                if let Err(e)=result {self.last_save_error=Some(e);}
            }
            return;
        }
        if !self.awaiting_save {return;}
        self.awaiting_save=false;
        self.se("SE_SAVE");
        if let Err(e)=result {
            self.last_save_error=Some(e);
            self.failed=Some(SaveFailure {state:0,outcome:None,awaiting_retry:false});
        }
    }

    pub(crate) fn tick(&mut self,input:&InputState,rng:&mut EncounterRng)->Option<Action> {
        self.callback+=1;
        if self.failed.is_some() {return self.tick_failed(input);}
        if self.awaiting_save {return None;}
        let phase=self.phase;
        let mut action=None;
        let mut idle=true;
        match phase {
            Phase::Init(n) => {idle=false;self.phase=if n<2 {Phase::Init(n+1)} else {Phase::Background(0)};}
            Phase::Background(n) => {
                idle=false;
                if n<4 {self.phase=Phase::Background(n+1);} else {
                    self.bg_visible=true;
                    self.fade=Some(PaletteFade::begin(0,16,0,FadeColor::Black,false));
                    self.phase=Phase::FadeIn;
                }
            }
            Phase::FadeIn => {
                idle=false;
                if let Some(f)=self.fade.as_mut() {f.tick();}
                if self.fade.as_ref().is_some_and(|f|!f.active()) {
                    self.fade=None;self.audio.push(AudioCue::StartBgm(firered_data::sfx::MUS_HALL_OF_FAME));
                    self.phase=Phase::InitMon;
                }
            }
            Phase::InitMon => {self.mon_index=0;self.sprites=[None;6];self.phase=Phase::InitSave;}
            Phase::InitSave => {self.dialog=Dialog::Saving;self.phase=Phase::TrySave;action=Some(Action::PrepareSave);}
            Phase::TrySave => {
                self.awaiting_save=true;self.counter=32;self.phase=Phase::DelaySave;action=Some(Action::Save);
            }
            Phase::DelaySave => if self.counter!=0 {self.counter-=1;}else{self.phase=Phase::StartMons;},
            Phase::StartMons => {self.phase=Phase::DisplayMon;}
            Phase::DisplayMon => {
                let p=if self.mon_count>3 {FULL[self.mon_index]}else{HALF[self.mon_index.min(2)]};
                self.sprites[self.mon_index]=Some(MonSprite {x:p[0],y:p[1],dst:(p[2],p[3]),arrived:false,behind:false,tint:0});
                self.dialog=Dialog::None;self.phase=Phase::WaitMon;
            }
            Phase::WaitMon => if self.sprites[self.mon_index].is_some_and(|s|s.arrived) {
                let mon=&self.team.mons[self.mon_index];
                if mon.species!=412 {if let Some(name)=mon.species_name(firered_data::Pokedex::shared()) {self.audio.push(AudioCue::Cry(name));}}
                self.dialog=Dialog::Mon;self.counter=120;self.phase=Phase::AnotherMon;
            },
            Phase::AnotherMon => if self.counter!=0 {self.counter-=1;}else {
                if self.mon_index<5 && !self.team.mons[self.mon_index+1].is_empty() {
                    for s in self.sprites.iter_mut().flatten() {s.tint=12;}
                    if let Some(s)=self.sprites[self.mon_index].as_mut() {s.behind=true;}
                    self.mon_index+=1;self.phase=Phase::DisplayMon;
                } else {self.phase=Phase::Welcome;}
            },
            Phase::Welcome => {
                for s in self.sprites.iter_mut().flatten() {s.tint=0;s.behind=false;}
                self.dialog=Dialog::Welcome;self.se("SE_APPLAUSE");self.counter=400;self.phase=Phase::Confetti;
            }
            Phase::Confetti => if self.counter!=0 {
                self.counter-=1;
                if self.counter&3==0 && self.counter>110 {
                    let x=rng.next(240) as i16;let y=-(rng.next(8) as i16);
                    let image=rng.next(17) as u8;let fast=rng.next(0x1_0000)&3==0;
                    // AnimateSprites walks physical sprite IDs. Reusing a
                    // vacated low slot changes per-particle RNG ownership.
                    if let Some(slot)=(self.mon_count as u8..64).find(|id|!self.confetti.iter().any(|s|s.slot==*id)) {
                        self.confetti.push(Confetti{slot,x,y,x2:0,y2:0,angle:0,fast,image});
                        self.confetti.sort_by_key(|s|s.slot);
                    }
                }
            }else{
                for s in self.sprites.iter_mut().flatten() {s.tint=12;s.behind=true;}
                self.dialog=Dialog::None;self.counter=7;self.phase=Phase::Border;
            },
            Phase::Border => if self.counter>15 {self.phase=Phase::SpawnTrainer;}else{self.counter+=1;self.border_b=self.counter as u8;},
            Phase::SpawnTrainer => {self.trainer_x=Some(120);self.counter=120;self.phase=Phase::Trainer;}
            Phase::Trainer => if self.counter!=0 {self.counter-=1;}else if self.trainer_x!=Some(192) {
                if let Some(x)=self.trainer_x.as_mut() {*x+=1;}
            }else{self.printed_play_time=self.live_play_time;self.trainer_info=true;self.dialog=Dialog::League;self.phase=Phase::ExitInput;},
            Phase::ExitInput => if input.is_just_pressed(GbButton::A) {self.audio.push(AudioCue::FadeBgm(4));self.phase=Phase::ExitPalette;},
            Phase::ExitPalette => {self.exit_copy=true;self.fade=Some(PaletteFade::begin(8,0,16,FadeColor::Black,false));self.phase=Phase::Exit;}
            Phase::Exit => if self.fade.as_ref().is_none_or(|f|!f.active()) {self.phase=Phase::Done;action=Some(Action::Credits);},
            Phase::Done => {}
        }
        if idle {
            for sprite in self.sprites.iter_mut().flatten() {sprite.tick();}
            self.confetti.retain_mut(|s|s.tick(rng));
            if let Some(f)=self.fade.as_mut() {f.tick();}
        }
        action
    }

    fn tick_failed(&mut self,input:&InputState)->Option<Action> {
        let mut action=None;let mut finished=false;
        let f=self.failed.as_mut().unwrap();
        match f.state {
            0=>{self.audio.push(AudioCue::BgmVolume(128));f.state=1;}
            1..=4=>{f.state+=1;}
            5=>if !f.awaiting_retry {f.awaiting_retry=true;action=Some(Action::RetrySave {max_attempts:3});},
            6=>if input.is_just_pressed(GbButton::A) {f.state=7;},
            7=>{f.state=8;}
            8=>{self.audio.push(AudioCue::BgmVolume(256));finished=true;}
            _=>unreachable!(),
        }
        if finished {self.failed=None;}
        action
    }

    pub(crate) fn debug_state(&self)->serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"callback":self.callback,"mon_index":self.mon_index,
            "mon_count":self.mon_count,"counter":self.counter,"awaiting_save":self.awaiting_save,
            "save_failed_state":self.failed.as_ref().map(|f|f.state),"save_failed_recovered":self.failed.as_ref().and_then(|f|f.outcome),
            "last_save_error":self.last_save_error,"trainer_x":self.trainer_x,"trainer_info":self.trainer_info,
            "female":self.trainer.female,
            "palette_copied_for_exit":self.exit_copy,
            "fade_bg":self.fade.as_ref().map(|f|f.bg_coeff()),"fade_obj":self.fade.as_ref().map(|f|f.obj_coeff()),
            "mon_xy":self.sprites.iter().map(|s|s.map(|s|(s.x,s.y,s.arrived))).collect::<Vec<_>>(),"confetti":self.confetti.len()})
    }
    pub(crate) fn is_female(&self) -> bool {
        self.trainer.female
    }

    fn fade_color(&self,c:Rgba,obj:bool)->Rgba {
        self.fade.as_ref().map(|f|crate::fade::blend_rgb(c,FadeColor::Black,if obj {f.obj_coeff()}else{f.bg_coeff()})).unwrap_or(c)
    }
    fn pal(pal:&[u8],i:usize)->Rgba {let p=&pal[i*4..];Rgba::new(p[0],p[1],p[2],p[3])}
    fn put(fb:&mut FrameBuffer,x:i32,y:i32,c:Rgba) {if (0..240).contains(&x)&&(0..160).contains(&y)&&c.a!=0 {fb.set_pixel(x as u32,y as u32,c);}}
    fn blend_border(&self,c:Rgba)->Rgba {
        let b=i32::from(self.border_b).min(16);
        let channel=|v:u8|{let q=((i32::from(v)>>3)*b/16).min(31);((q<<3)|(q>>2))as u8};
        Rgba::new(channel(c.r),channel(c.g),channel(c.b),c.a)
    }

    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        if let Some(f)=&self.failed {
            if (5..=7).contains(&f.state) {self.draw_failed(fb,f);return;}
            if (2..=4).contains(&f.state)||f.state==8 {fb.clear(Rgba::BLACK);return;}
        }
        fb.clear(Rgba::BLACK);
        if !self.bg_visible {return;}
        for y in 0..160 {for x in 0..240 {
            let idx=BG_TILES[2*64+(y%8)*8+x%8] as usize;
            Self::put(fb,x as i32,y as i32,self.fade_color(Self::pal(BG_PAL,idx),false));
        }}
        // Priority1 mons sit below BG1's alpha-blended top/bottom border.
        for i in (0..6).rev() {if self.sprites[i].is_some_and(|s|s.behind) {self.draw_mon(fb,i);}}
        for y in (0..16).chain(112..160) {for x in 0..240 {
            let o=(y*240+x)*4;let c=Rgba::new(fb.data[o],fb.data[o+1],fb.data[o+2],255);
            let c=self.blend_border(c);Self::put(fb,x as i32,y as i32,c);
        }}
        for s in self.confetti.iter().rev() {
            self.blit(fb,&CONFETTI[usize::from(s.image)*256..][..256],8,8,i32::from(s.x+s.x2)-4,i32::from(s.y+s.y2)-4,true,0);
        }
        for i in (0..6).rev() {if self.sprites[i].is_some_and(|s|!s.behind) {self.draw_mon(fb,i);}}
        if let Some(x)=self.trainer_x {
            if let Some(p)=firered_data::battle_bg::trainer_pic(if self.trainer.female {"TRAINER_PIC_LEAF"}else{"TRAINER_PIC_RED"}) {
                self.blit(fb,p.pixels,p.width,p.height,i32::from(x)-32,40,true,0);
            }
        }
        if self.trainer_info {self.draw_trainer_info(fb);}
        match self.dialog {
            Dialog::None=>{},
            // AddTextPrinterParameterized2 sets letterSpacing=1, but source
            // RenderText adds it only in Japanese mode; these strings are English.
            Dialog::Saving=>{self.dialog_frame(fb);self.text(fb,16,121,"SAVING…\nDON'T TURN OFF THE POWER.",DIALOG_PAL,2,3,0,15);}
            Dialog::League=>{self.dialog_frame(fb);self.text(fb,16,121,"LEAGUE CHAMPION!\nCONGRATULATIONS!",DIALOG_PAL,2,3,0,15);}
            Dialog::Welcome=>{
                let s="Welcome to the HALL OF FAME!";
                self.text(fb,16+(208-width(s))/2,121,s,DIALOG_PAL,1,2,0,14);
            }
            Dialog::Mon=>self.draw_mon_info(fb),
        }
    }

    fn draw_mon(&self,fb:&mut FrameBuffer,i:usize) {
        if let(Some(s),Some(pic))=(self.sprites[i],self.portraits[i].as_ref()) {
            self.blit(fb,pic,64,64,i32::from(s.x)-32,i32::from(s.y)-32,true,s.tint);
        }
    }
    fn blit(&self,fb:&mut FrameBuffer,pic:&[u8],w:usize,h:usize,x:i32,y:i32,obj:bool,tint:u8) {
        for yy in 0..h {for xx in 0..w {let p=(yy*w+xx)*4;if p+3>=pic.len()||pic[p+3]==0 {continue;}
            // Original sprites load RGB555 palette words. Shared RGBA keeps
            // source PNG RGB8 for shiny lookup, so normalize after that lookup.
            let native=|v:u8|{let q=v>>3;(q<<3)|(q>>2)};
            let c=Rgba::new(native(pic[p]),native(pic[p+1]),native(pic[p+2]),pic[p+3]);
            let c=crate::fade::blend_rgb_target(c,[22,24,29],tint);
            Self::put(fb,x+xx as i32,y+yy as i32,self.fade_color(c,obj));
        }}
    }
    fn text(&self,fb:&mut FrameBuffer,x:i32,y:i32,s:&str,pal:&[u8],fg:usize,shadow:usize,spacing:i32,line:i32) {
        for(i,text)in s.split('\n').enumerate() {
            crate::battle::draw_text_filled(fb,x,y+i as i32*line,text,self.fade_color(Self::pal(pal,fg),false),self.fade_color(Self::pal(pal,shadow),false),spacing,None);
        }
    }
    fn tile(&self,fb:&mut FrameBuffer,art:&[u8],tile:usize,x:i32,y:i32,vflip:bool) {
        for yy in 0..8 {for xx in 0..8 {
            let o=tile*256+((if vflip {7-yy}else{yy})*8+xx)*4;
            if o+3<art.len() {Self::put(fb,x+xx as i32,y+yy as i32,self.fade_color(Rgba::new(art[o],art[o+1],art[o+2],art[o+3]),false));}
        }}
    }
    fn rect(&self,fb:&mut FrameBuffer,x:i32,y:i32,w:i32,h:i32,c:Rgba) {
        let c=self.fade_color(c,false);for yy in y..y+h {for xx in x..x+w {Self::put(fb,xx,yy,c);}}
    }
    fn dialog_frame(&self,fb:&mut FrameBuffer) {
        // Original WindowFunc_DrawDialogFrameWithCustomTileAndPalette for
        // window0(left2,top15,width26,height4), 18 source menu-message tiles.
        self.rect(fb,16,120,208,32,Self::pal(DIALOG_PAL,1));
        for row in 0..6 {for col in 0..30 {
            let (t,flip)=match(row,col) {
                (0,0)=>(0,false),(0,1)=>(1,false),(0,28)=>(3,false),(0,29)=>(4,false),(0,_)=>(2,false),
                (5,0)=>(0,true),(5,1)=>(1,true),(5,28)=>(3,true),(5,29)=>(4,true),(5,_)=>(2,true),
                (1,0)=>(5,false),(1,1)=>(6,false),(1,28)=>(8,false),(1,29)=>(9,false),
                (2,0)=>(10,false),(2,1)=>(11,false),(2,28)=>(12,false),(2,29)=>(13,false),
                (3,0)=>(10,true),(3,1)=>(11,true),(3,28)=>(12,true),(3,29)=>(13,true),
                (4,0)=>(5,true),(4,1)=>(6,true),(4,28)=>(8,true),(4,29)=>(9,true),
                _=>continue,
            };self.tile(fb,DIALOG,t,col*8,112+row*8,flip);
        }}
    }
    fn draw_mon_info(&self,fb:&mut FrameBuffer) {
        let m=&self.team.mons[self.mon_index];let dex=firered_data::Pokedex::shared();let name=m.nickname_text();
        let egg=m.species==412;
        if !egg {
            let sp=m.species_name(dex).unwrap_or_default();let no=dex.national_no(&sp);
            let no=no.map(|n|format!("{n:03}")).unwrap_or_else(||"???".into());
            self.text(fb,32,121,&format!("No. {no}"),DIALOG_PAL,1,2,0,14);
        }
        self.text(fb,144-width(&name)/if egg {2}else{1},121,&name,DIALOG_PAL,1,2,0,14);
        if egg {return;}
        let sp=m.species_name(dex).unwrap_or_default();
        let display=firered_data::pokedex::species_display_name(&sp);
        let suffix=if matches!(sp.as_str(),"NIDORAN_M"|"NIDORAN_F") {" ".into()}else{
            match firered_data::pokedex::gender_of(&sp,m.personality) {
                firered_data::pokedex::Gender::Male=>"♂".to_string(),
                firered_data::pokedex::Gender::Female=>"♀".to_string(),_=>" ".to_string(),
            }
        };
        self.text(fb,144,121,&format!("/{display}{suffix}"),DIALOG_PAL,1,2,0,14);
        self.text(fb,48,137,&format!("Lv. {}",m.level),DIALOG_PAL,1,2,0,14);
        self.text(fb,112,137,&format!("IDNo.{:05}",m.ot_id as u16),DIALOG_PAL,1,2,0,14);
    }
    fn draw_trainer_info(&self,fb:&mut FrameBuffer) {
        // Source window1(2,2,17,6), std border one tile around it.
        self.rect(fb,16,16,136,48,Self::pal(STD_PAL,1));
        for row in 0..8 {for col in 0..19 {
            if row>0&&row<7&&col>0&&col<18 {continue;}
            let t=match(row,col){(0,0)=>0,(0,18)=>2,(0,_)=>1,(7,0)=>6,(7,18)=>8,(7,_)=>7,(_,0)=>3,_=>5};
            self.tile(fb,STD,t,8+col*8,8+row*8,false);
        }}
        self.text(fb,20,19,"NAME",STD_PAL,2,3,0,14);
        self.text(fb,146-width(&self.trainer.name),19,&self.trainer.name,STD_PAL,2,3,0,14);
        self.text(fb,20,34,"IDNo.",STD_PAL,2,3,0,14);
        self.text(fb,116,34,&format!("{:05}",self.trainer.tid as u16),STD_PAL,2,3,0,14);
        self.text(fb,20,48,"TIME",STD_PAL,2,3,0,14);
        self.text(fb,110,48,&format!("{:>3}:{:02}",self.printed_play_time.0.min(999),self.printed_play_time.1%100),STD_PAL,2,3,0,14);
    }
    fn draw_failed(&self,fb:&mut FrameBuffer,f:&SaveFailure) {
        fb.clear(Self::pal(FAILED_PAL,0));
        // UpdateMapBufferWithText: 28x10 at(1,5), HelpSystem font2 pen(2,2).
        fb.fill_rect(8,40,224,80,Self::pal(FAILED_PAL,1));
        let text=match f.outcome {
            Some(true)=>"Save completed.\n“Please press the A Button.”",
            Some(false)=>"The backup memory is damaged or\nthe game's battery has run dry.\nThe game can be played, but its\nprogress cannot be saved.\n“Please press the A Button.”",
            None=>"Save failed.\nChecking the backup memory‥\nPlease wait.\n“Time required:\nabout 1 minute”",
        };
        for(i,line)in text.split('\n').enumerate() {
            crate::battle::draw_text_filled(fb,10,42+i as i32*15,line,Self::pal(FAILED_PAL,2),Self::pal(FAILED_PAL,3),0,None);
        }
    }
}

fn width(s:&str)->i32 {
    firered_data::font::LatinFont::expand_codes(s).into_iter().map(|c|firered_data::font::LatinFont::width(c) as i32).sum()
}

#[cfg(test)]
#[path="hall_of_fame_tests.rs"]
mod tests;
