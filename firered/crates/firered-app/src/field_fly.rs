//! The four bird callbacks and affine programs in field_effect.c.
//! Tasks run before these sprite callbacks; VBlank publishes their OAM.
use crate::move_anim::AffineAnim;
use dotzuki_engine::render::FrameBuffer;
use firered_data::move_anim_gfx::AffineOp::{End, Frame, Jump};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Callback { LeaveBall, Swoop, WithPlayer, ReturnBall }

#[derive(Clone, Debug)]
pub(crate) struct Bird {
    pub data: [i16; 8],
    pub x: i16,
    pub y: i16,
    pub x2: i16,
    pub y2: i16,
    pub image: u8,
    pub invisible: bool,
    pub callback: Callback,
    pub affine: Option<AffineAnim>,
    pub player: Option<(i16, i16)>,
    female: bool,
}

impl Bird {
    pub(crate) fn new(female: bool) -> Self {
        Self { data: [0;8], x:255, y:180, x2:0, y2:0, image:0,
            invisible:false, callback:Callback::LeaveBall, affine:None, player:None, female }
    }
    pub(crate) fn done(&self) -> bool { self.data[7] != 0 }
    pub(crate) fn swoop(&mut self) {
        self.callback=Callback::Swoop;self.x=120;self.y=0;self.x2=0;self.y2=0;
        self.data=[0;8];self.data[6]=64;
    }
    pub(crate) fn carry(&mut self, arriving:bool) {
        self.data[6]=0;
        self.image=u8::from(self.female)*2+if arriving {2}else{1};
        self.affine=Some(AffineAnim::new(if arriving {
            vec![Frame{x:512,y:512,rot:0,dur:1},Frame{x:-16,y:-16,rot:0,dur:1},Jump{target:1}]
        } else {vec![Frame{x:24,y:24,rot:0,dur:1},Jump{target:0}]}));
        self.callback=Callback::WithPlayer;
    }
    pub(crate) fn try_change(&mut self) {
        if self.affine.as_ref().is_some_and(|a| {let (pa,_,_,pd)=a.matrix();pa==256||pd==256}) {
            self.affine=None;self.image=0;self.callback=Callback::Swoop;
        }
    }
    pub(crate) fn return_to_ball(&mut self) { self.swoop();self.callback=Callback::ReturnBall; }
    pub(crate) fn sprite(&mut self) {
        match self.callback {
            Callback::LeaveBall if !self.done()=> {
                if self.data[0]==0 {
                    self.affine=Some(AffineAnim::new(vec![Frame{x:8,y:8,rot:-30,dur:0},
                        Frame{x:28,y:28,rot:0,dur:30},End]));
                    self.x=if self.female {118}else{128};self.y=-48;
                    self.data[0]+=1;self.data[1]=64;self.data[2]=256;
                }
                self.data[1]+=self.data[2]>>8;
                self.x2=cos(self.data[1],120);self.y2=sin(self.data[1],120);
                if self.data[2]<2048 {self.data[2]+=96;}
                if self.data[1]>129 {self.data[7]+=1;self.affine=None;}
            }
            Callback::ReturnBall if !self.done()=> {
                if self.data[0]==0 {
                    self.affine=Some(AffineAnim::new(vec![Frame{x:256,y:256,rot:64,dur:0},
                        Frame{x:-10,y:-10,rot:0,dur:22},End]));
                    self.x=if self.female {100}else{112};self.y=-32;
                    self.data[0]+=1;self.data[1]=240;self.data[2]=2048;self.data[4]=128;
                }
                self.data[1]+=self.data[2]>>8;self.data[3]+=self.data[2]>>8;self.data[1]&=255;
                self.x2=cos(self.data[1],32);self.y2=sin(self.data[1],120);
                if self.data[2]>256 {self.data[2]-=self.data[4];}
                if self.data[4]<256 {self.data[4]+=24;}
                if self.data[2]<256 {self.data[2]=256;}
                if self.data[3]>=60 {self.data[7]+=1;self.affine=None;self.invisible=true;}
            }
            Callback::Swoop | Callback::WithPlayer=> {
                let carried=self.callback==Callback::WithPlayer;
                self.x2=cos(self.data[2],if carried {180}else{140});self.y2=sin(self.data[2],72);
                self.data[2]=(self.data[2]+if carried {2}else{4})&255;
                if self.data[6]!=64 {self.player=Some((self.x+self.x2,self.y+self.y2-8));}
                if self.data[2]>=128 {self.data[7]=1;if carried {self.affine=None;}}
            }
            _=>{}
        }
        if let Some(a)=&mut self.affine {a.native_tick();}
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        if self.invisible {return;}
        const PIXELS:&[u8]=include_bytes!("../../../assets/fly_field/bird.4bpp");
        const PAL:&[u8]=include_bytes!("../../../assets/fly_field/player.pal");
        let (a,b,c,d)=self.affine.as_ref().map_or((256,0,0,256),AffineAnim::matrix);
        let radius=if self.affine.is_some() {64}else{32};
        let cx=i32::from(self.x+self.x2);let cy=i32::from(self.y+self.y2);
        for y in (cy-radius).max(0)..(cy+radius).min(160) {
            for x in (cx-radius).max(0)..(cx+radius).min(240) {
                let sx=((a*(x-cx)+b*(y-cy))>>8)+32;
                let sy=((c*(x-cx)+d*(y-cy))>>8)+32;
                if !(0..64).contains(&sx)||!(0..64).contains(&sy) {continue;}
                let p=usize::from(self.image)*2048+((sy/8*8+sx/8)*32+sy%8*4+sx%8/2) as usize;
                let q=(PIXELS[p]>>(sx%2*4))&15;
                if q==0 {continue;}
                let color=u16::from_le_bytes([PAL[q as usize*2],PAL[q as usize*2+1]]);
                let rgb=[(color&31) as u8,((color>>5)&31) as u8,((color>>10)&31) as u8].map(|v|(v<<3)|(v>>2));
                let at=(y as usize*240+x as usize)*4;fb.data[at..at+4].copy_from_slice(&[rgb[0],rgb[1],rgb[2],255]);
            }
        }
    }
}
fn sin(angle:i16,amplitude:i32)->i16 {((i32::from(firered_data::trig::sine_table()[angle as usize&255])*amplitude)>>8) as i16}
fn cos(angle:i16,amplitude:i32)->i16 {sin(angle.wrapping_add(64),amplitude)}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_fly_bird_callbacks_affines_and_pixels_match_original_c() {
        let mut bird=Bird::new(false);
        for line in include_str!("../../../assets/fly_field/original/bird.jsonl").lines() {
            let row:serde_json::Value=serde_json::from_str(line).unwrap();
            let gender=row["gender"].as_u64().unwrap();let kind=row["kind"].as_u64().unwrap();let frame=row["frame"].as_u64().unwrap();
            if frame==0 {
                bird=Bird::new(gender!=0);
                if kind==1 {bird.return_to_ball();}
                if kind>=2 {bird.swoop();}
                if kind==3 {bird.carry(true);}
            }
            if kind==2&&frame==18 {bird.carry(false);}
            if kind==3&&frame>0&&frame<=33 {bird.try_change();}
            if kind==3&&frame==33 {bird.data[6]=64;}
            bird.sprite();
            let tag=format!("gender={gender} kind={kind} frame={frame}");
            assert_eq!(serde_json::json!([bird.x,bird.y,bird.x2,bird.y2]),row["position"],"{tag}");
            assert_eq!(serde_json::json!(bird.data),row["data"],"{tag}");
            assert_eq!(serde_json::json!(bird.affine.as_ref().map_or((256,0,0,256),AffineAnim::matrix)),row["matrix"],"{tag}");
            assert_eq!(u64::from(bird.affine.is_some()),row["affine"].as_u64().unwrap(),"{tag}");
            assert_eq!(u64::from(bird.invisible),row["invisible"].as_u64().unwrap(),"{tag}");
            assert_eq!(u64::from(bird.image),row["image"].as_u64().unwrap(),"{tag}");
            assert_eq!(serde_json::json!(bird.player.unwrap_or((0,0))),row["player"],"{tag}");
            if let Some(hash)=row["rgba_fnv1a64"].as_str() {
                let mut fb=FrameBuffer{data:vec![0;240*160*4],width:240,height:160,dirty_region:dotzuki_engine::render::DirtyRegion::full(240,160)};bird.draw(&mut fb);
                let actual=fb.data.iter().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(*b)).wrapping_mul(0x100000001b3));
                assert_eq!(actual.to_string(),hash,"pixels {tag}");
            }
        }
    }
}
