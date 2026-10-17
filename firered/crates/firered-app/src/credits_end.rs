//! Closing commands of original credits.c: ALLRIGHTSRESERVED224, THEEND240,
//! WAITBUTTON600. Staff/map scenes preceding these commands belong to Game.
use dotzuki_engine::render::{FrameBuffer,Rgba};
use dotzuki_renderer::input::{GbButton,InputState};
use crate::fade::{FadeColor,PaletteFade};

const COPYRIGHT_TILES:&[u8]=include_bytes!("../../../assets/credits_end/copyright-tiles.bin");
const COPYRIGHT_MAP:&[u8]=include_bytes!("../../../assets/credits_end/copyright-map.bin");
const COPYRIGHT_PAL:&[u8]=include_bytes!("../../../assets/credits_end/copyright-palette.bin");
const END_TILES:&[u8]=include_bytes!("../../../assets/credits_end/the_end-tiles.bin");
const END_MAP:&[u8]=include_bytes!("../../../assets/credits_end/the_end-map.bin");
const END_PAL:&[u8]=include_bytes!("../../../assets/credits_end/the_end-palette.bin");

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase { Exec,Destroy,Show,WaitButton,Terminate,Done }

pub(crate) struct CreditsEndScreen {
    phase:Phase,
    /// Next closing script command, advanced when EXEC_CMD starts it.
    command:u8,
    which:u8,
    timer:u16,
    subsequence:u8,
    visible:bool,
    page:Option<u8>,
    fade:Option<PaletteFade>,
    fade_color:FadeColor,
    previous_frame:Option<Vec<u8>>,
    callback:u64,
}

impl CreditsEndScreen {
    pub(crate) fn new()->Self {
        Self {phase:Phase::Exec,command:0,which:0,timer:0,subsequence:0,
            visible:false,page:None,fade:None,fade_color:FadeColor::Black,
            previous_frame:None,callback:0}
    }
    /// Optional last staff frame; preserve its ownership until source load0.
    pub(crate) fn set_previous_frame(&mut self,fb:&FrameBuffer) {
        if self.page.is_none() {self.previous_frame=Some(fb.data.clone());}
    }
    fn begin_fade(&mut self,delay:i32,start:u8,end:u8,color:FadeColor) {
        self.fade_color=color;
        self.fade=Some(PaletteFade::begin(delay,start,end,color,false));
    }
    /// One CB2_Credits callback: RollCredits first, UpdatePaletteFade after it.
    /// False is original return2/SoftReset; TERMINATE does not wait for fade.
    pub(crate) fn tick(&mut self,input:&InputState)->bool {
        self.callback=self.callback.wrapping_add(1);
        match self.phase {
            Phase::Exec=>if self.timer!=0 {self.timer-=1;}else{
                match self.command {
                    0|1=>{
                        self.which=self.command;
                        self.timer=if self.command==0 {224}else{240};
                        self.phase=Phase::Destroy;
                        self.begin_fade(4,0,16,FadeColor::Black);
                    }
                    2=>{self.phase=Phase::WaitButton;self.timer=600;}
                    _=>unreachable!(),
                }
                self.command+=1;
            },
            Phase::Destroy=>if !self.fade.as_ref().is_some_and(PaletteFade::active) {
                self.subsequence=0;self.phase=Phase::Show;
            },
            Phase::Show=>match self.subsequence {
                // Reset display/palette/tasks and load original BG assets.
                0=>{self.visible=false;self.fade=None;self.page=Some(self.which);
                    self.previous_frame=None;self.subsequence=1;}
                1=>{self.subsequence=2;}
                2=>{self.visible=true;
                    self.begin_fade(0,if self.which==0 {16}else{0},0,FadeColor::Black);
                    self.subsequence=3;}
                3=>if !self.fade.as_ref().is_some_and(PaletteFade::active) {
                    self.subsequence=0;self.phase=Phase::Exec;
                },
                _=>unreachable!(),
            },
            Phase::WaitButton=>{
                if input.is_just_pressed(GbButton::A) || self.timer==0 {
                    self.begin_fade(0,0,16,FadeColor::White);
                    self.phase=Phase::Terminate;
                } else {self.timer-=1;}
            }
            // In original RollCredits this case reaches unconditional return2,
            // even while gPaletteFade.active. CB2 therefore skips fade update.
            Phase::Terminate|Phase::Done=>{self.phase=Phase::Done;return false;}
        }
        if let Some(fade)=self.fade.as_mut() {fade.tick();}
        true
    }
    pub(crate) fn at_the_end(&self)->bool {self.phase==Phase::WaitButton}
    pub(crate) fn debug_state(&self)->serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"callback":self.callback,
            "command":self.command,"which":self.which,"timer":self.timer,"subsequence":self.subsequence,
            "visible":self.visible,"page":self.page,"at_the_end":self.at_the_end(),
            "fade_active":self.fade.as_ref().is_some_and(PaletteFade::active),
            "fade_bg":self.fade.as_ref().map(PaletteFade::bg_coeff),
            "fade_obj":self.fade.as_ref().map(PaletteFade::obj_coeff)})
    }
    fn color(&self,c:Rgba)->Rgba {
        self.fade.as_ref().map(|f|crate::fade::blend_rgb(c,self.fade_color,f.bg_coeff())).unwrap_or(c)
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        fb.clear(Rgba::BLACK);
        if self.page.is_none() {
            if let Some(previous)=&self.previous_frame {
                for y in 0..160usize {for x in 0..240usize {
                    let p=(y*240+x)*4;
                    if p+3<previous.len() {fb.set_pixel(x as u32,y as u32,self.color(Rgba::new(previous[p],previous[p+1],previous[p+2],previous[p+3])));}
                }}
            }
            return;
        }
        if !self.visible {return;}
        let(tiles,map,pal)=if self.page==Some(0) {(COPYRIGHT_TILES,COPYRIGHT_MAP,COPYRIGHT_PAL)}else{(END_TILES,END_MAP,END_PAL)};
        for y in 0..160usize {for x in 0..240usize {
            let offset=((y/8)*32+x/8)*2;
            let entry=u16::from_le_bytes([map[offset],map[offset+1]]);
            let(mut xx,mut yy)=(x%8,y%8);
            if entry&0x400!=0 {xx=7-xx;}if entry&0x800!=0 {yy=7-yy;}
            let byte=tiles[usize::from(entry&0x3ff)*32+yy*4+xx/2];
            let index=usize::from((byte>>((xx%2)*4))&15);
            // Sole BG in 4bpp mode; source maps use palettebank0. Index0
            // displays palette0's backdrop, rather than transparent RGBA.
            let bank=if index==0 {0}else{usize::from(entry>>12)};
            let p=(bank*16+index)*2;let word=u16::from_le_bytes([pal[p],pal[p+1]]);
            let ch=|shift:u32|{let q=((word>>shift)&31u16)as u8;(q<<3)|(q>>2)};
            fb.set_pixel(x as u32,y as u32,self.color(Rgba::new(ch(0),ch(5),ch(10),255)));
        }}
    }
}

#[cfg(test)]
#[path="credits_end_tests.rs"]
mod tests;
