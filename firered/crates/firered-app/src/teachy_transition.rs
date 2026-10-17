//! Teachy TV's real field battle transition. The first course selects
//! WhiteBarsFade, the other three Slice (`teachy_tv.c:1172-1205`). The bodies
//! reuse the existing native task/sprite clocks instead of a fixed timeout.

use dotzuki_engine::render::{FrameBuffer,Rgba};
use firered_data::battle_transition::{SliceState,WhiteBarsFadeState};
use crate::teachy_tv::BattleTransition;

pub(crate) struct TeachyTransition {
    kind:BattleTransition,
    frame:u32,
    camera_x:i16,
    slice:SliceState,
    bars:WhiteBarsFadeState,
    done:bool,
    visible:VisibleTransition,
}
#[derive(Clone)]
struct VisibleTransition {frame:u32,done:bool,blink:u8,slice_x:i32,row0_window:i32,hofs:Option<[i16;160]>,light:[u8;160],dark:u8}
impl TeachyTransition {
    pub(crate) fn new(kind:BattleTransition)->Self {Self::with_camera_x(kind,0)}
    /// InitTransitionData snapshots FieldCameraGetPixelOffsetAtGround. This
    /// is an absolute BG1/2/3HOFS register value, replacing the TV BG3 scroll.
    pub(crate) fn with_camera_x(kind:BattleTransition,camera_x:i16)->Self {
        Self {kind,frame:0,camera_x,slice:SliceState::new(),bars:WhiteBarsFadeState::new(),done:false,
            visible:VisibleTransition {frame:0,done:false,blink:0,slice_x:0,row0_window:240,hofs:None,light:[0;160],dark:0}}
    }
    pub(crate) fn tick(&mut self)->bool {
        if self.done {return true;}
        self.frame+=1;
        if self.frame<=crate::game::INTRO_BLINK_FRAMES+crate::game::INTRO_HANDOVER_FRAMES {return false;}
        self.done=match self.kind {BattleTransition::Slice=>self.slice.step(240),BattleTransition::WhiteBarsFade=>self.bars.step()};
        self.done
    }
    pub(crate) fn is_done(&self)->bool {self.done}
    pub(crate) fn done(&self)->bool {self.done}
    pub(crate) fn frame(&self)->u32 {self.frame}
    /// Latch the completed CPU scanline buffers/registers. A CPU task cannot
    /// alter the frame already being displayed; this is called by the same
    /// VBlank owner that transfers the TV's BG tilemaps and OAM.
    pub(crate) fn vblank(&mut self) {
        self.visible=VisibleTransition {frame:self.frame,done:self.done,blink:self.blink_coefficient(),
            slice_x:self.slice.effect_x,row0_window:self.slice.row0_window(240),hofs:self.cpu_hofs(),
            light:std::array::from_fn(|y|self.bars.lighten(y)),dark:self.bars.darkness()};
    }
    pub(crate) fn blink_coefficient(&self)->u8 {
        if self.frame>crate::game::INTRO_BLINK_FRAMES {return 0;}
        let p=(self.frame%16) as u8;if p<=8 {p*2}else{(16-p)*2}
    }
    /// Renderers sample each native 256px-wide BG tilemap at x+HOFS. They
    /// leave BG0 and OBJ coordinates untouched; draw() supplies the WIN0 mask
    /// over the final composition, including those objects.
    pub(crate) fn bg_hofs(&self)->Option<[i16;160]> {
        self.visible.hofs
    }
    fn cpu_hofs(&self)->Option<[i16;160]> {
        if self.kind!=BattleTransition::Slice || self.slice.effect_x==0 {return None;}
        let x=self.slice.effect_x as i16;
        let mut offsets=[0;160];offsets[0]=self.camera_x.wrapping_add(self.slice.row0_scroll(240) as i16);
        for (y,offset) in offsets.iter_mut().enumerate().skip(1) {*offset=if y&1==1 {self.camera_x.wrapping_sub(x)}else{self.camera_x.wrapping_add(x)};}
        Some(offsets)
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        if self.visible.done {fb.clear(Rgba::BLACK);return;}
        if self.visible.frame<=crate::game::INTRO_BLINK_FRAMES {
            let coefficient=self.visible.blink;
            if coefficient!=0 {for pixel in fb.data.chunks_exact_mut(4) {
                let c=crate::fade::blend_rgb_target(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]),[11;3],coefficient);
                pixel.copy_from_slice(&[c.r,c.g,c.b,c.a]);
            }}
            return;
        }
        if self.visible.frame<=crate::game::INTRO_BLINK_FRAMES+crate::game::INTRO_HANDOVER_FRAMES {return;}
        match self.kind {
            BattleTransition::Slice=>{
                let effect=self.visible.slice_x;
                for y in 0..160i32 {for x in 0..240i32 {
                    let hidden=if y==0 {x>=self.visible.row0_window}else if y&1==1 {x<effect}else{x>=240-effect};
                    if hidden {fb.set_pixel(x as u32,y as u32,Rgba::BLACK);}
                }}
            },
            BattleTransition::WhiteBarsFade=>{
                for y in 0..160u32 {
                    let light=u32::from(self.visible.light[y as usize]);let dark=u32::from(self.visible.dark);
                    if light==0&&dark==0 {continue;}
                    if let Some(row)=fb.row_slice_mut(y) {for pixel in row.chunks_exact_mut(4) {for c in 0..3 {
                        let value=u32::from(pixel[c]>>3);let mut value=(value<<3)|(value>>2);
                        if light!=0 {value=blend_byte(value,c as u32*8,true,light);}
                        if dark!=0 {value=blend_byte(value,c as u32*8,false,dark);}
                        pixel[c]=value as u8;
                    }}}
                }
            },
        }
    }
    pub(crate) fn debug_snapshot(&self)->serde_json::Value {serde_json::json!({
        "kind":format!("{:?}",self.kind),"frame":self.frame,"done":self.done,
        "blink_coefficient":self.blink_coefficient(),"camera_x":self.camera_x,
        "slice_x":self.slice.effect_x,"slice_row0_window":self.slice.row0_window(240),
        "bars_phase":self.bars.phase(),"bars_darken":self.bars.darkness()})}
}

/// Existing mGBA-compatible hardware BLDY arithmetic, also used by the main
/// game's WhiteBarsFade renderer. Mask after each packed-channel operation.
fn blend_byte(value:u32,shift:u32,lift:bool,amount:u32)->u32 {
    let mask=0xffu32<<shift;let packed=value<<shift;
    let out=if lift {packed+((mask-packed)*amount)/16}else{packed-(packed*amount)/16};
    (out&mask)>>shift
}

/// CB2_ReshowBattleScreenAfterMenu's native loader, for the temporary bag
/// and party callbacks. There are21 main states; state6 calls the real
/// seven-state singles healthbox loader and returns only on its state6.
pub(crate) struct PokedudeReshow {
    state:u8,helper:u8,fade:Option<crate::move_anim::HwFade>,visible_coeff:u8,done:bool,
}
impl PokedudeReshow {
    pub(crate) fn new()->Self {Self {state:0,helper:0,fade:None,visible_coeff:16,done:false}}
    pub(crate) fn vblank(&mut self) {
        self.visible_coeff=self.fade.as_ref().map_or(16,|fade|fade.coefficient());
    }
    pub(crate) fn tick(&mut self)->bool {
        if self.done {return true;}
        if let Some(fade)=&mut self.fade {fade.tick();self.done=!fade.active();return self.done;}
        match self.state {
            6=>{if self.helper==6 {self.helper=0;self.state+=1;}else {self.helper+=1;}},
            20=>{self.fade=Some(crate::move_anim::HwFade::begin(0,16,0));self.state+=1;},
            _=>self.state+=1,
        }
        false
    }
    pub(crate) fn battle_callback_active(&self)->bool {self.fade.is_some()}
    pub(crate) fn is_done(&self)->bool {self.done}
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        let coefficient=u32::from(self.visible_coeff);
        if coefficient>=16 {fb.clear(Rgba::BLACK);return;}
        if coefficient==0 {return;}
        // This is the actual BLDCNT hardware darkening of every display
        // target, unlike the BG/OBJ alternating software palette fades.
        for pixel in fb.data.chunks_exact_mut(4) {for c in 0..3 {
            let value=u32::from(pixel[c]>>3);let value=(value<<3)|(value>>2);
            pixel[c]=blend_byte(value,c as u32*8,false,coefficient) as u8;
        }}
    }
    pub(crate) fn debug_snapshot(&self)->serde_json::Value {serde_json::json!({
        "main_state":self.state,"helper_state":self.helper,"hardware_y":self.fade.as_ref().map(|f|f.coefficient()),
        "visible_coeff":self.visible_coeff,"done":self.done})}
}

#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/battle-transition.rs"]
mod tests;
