//! field_effect.c's ShowMon tasks, BG0 tilemap and mon sprite callback.
//! Task255 runs before AnimateSprites; VBlank publishes scroll/window/OAM.
use dotzuki_engine::render::FrameBuffer;

pub(crate) struct ShowMon {
    pub(crate) mon: usize,
    pub(crate) indoor: bool,
    pub(crate) data: [i16; 16],
    map: [u16; 1024],
    sprite: u8,
    x: i16,
    hold: i16,
    done: bool,
    win1: bool,
    visible: (i16, i16, u16, u16, bool),
}
impl ShowMon {
    pub(crate) fn new(mon: usize, indoor: bool) -> Self {
        Self { mon, indoor, data: [0;16], map:[0;1024], sprite:0, x:320, hold:0,
            done:false, win1:false, visible:(0,320,0xf0f1,0x5051,false) }
    }
    fn source(col:usize,row:usize,indoor:bool)->u16 {
        let source=firered_data::field_art::streaks_map(indoor);
        let at=(row*32+col)*2;
        u16::from_le_bytes([source[at],source[at+1]]) | 0xf000
    }
    fn animate_bg(&mut self) { self.data[1]=self.data[1].wrapping_sub(16); self.data[3]=self.data[3].wrapping_add(16); }
    pub(crate) fn task(&mut self) -> bool {
        match self.data[0] {
            0 => {
                if !self.indoor {self.data[1]=0xf0f1u16 as i16;self.data[2]=0x5051;self.data[3]=63;self.data[4]=62;}
                self.data[0]=1;
            }
            1 => {
                self.map.fill(0);
                if !self.indoor {for row in 0..10 {for col in 0..32 {
                    self.map[(row+5)*32+col]=Self::source(col,row,false);
                }}}
                self.data[0]=2;
            }
            2 if self.indoor => {
                if self.data[4]>=32 {self.win1=true;self.sprite=1;self.data[0]=3;}
                else {
                    let mut dest=(self.data[3]>>3)&31;
                    if dest>=self.data[4] {
                        dest=(32-dest)&31;
                        let source=((32-self.data[4])&31) as usize;
                        for row in 0..10 {for off in 0..2 {
                            self.map[(row+5)*32+(dest as usize+off)%32]=Self::source((source+off)%32,row,true);
                        }}
                        self.data[4]+=2;
                    }
                }
                self.animate_bg();
            }
            2 => {
                self.data[5]=self.data[5].wrapping_sub(16);
                let left=((self.data[1] as u16>>8) as i16-16).max(0);
                let top=((self.data[2] as u16>>8) as i16-2).max(40);
                let bottom=((self.data[2]&255)+2).min(120);
                self.data[1]=((left<<8) as u16|self.data[1] as u16&255) as i16;
                self.data[2]=(top<<8)|bottom;
                if left==0&&top==40&&bottom==120 {self.sprite=1;self.data[0]=3;}
            }
            3 => {
                if self.indoor {self.animate_bg();}else{self.data[5]=self.data[5].wrapping_sub(16);}
                if self.done {self.data[0]=4;}
            }
            4 if self.indoor => {
                self.animate_bg();self.data[3]=self.data[1]&7;self.data[4]=0;
                self.win1=false;self.data[0]=5;
            }
            4 => {
                self.data[5]=self.data[5].wrapping_sub(16);
                let top=((self.data[2]>>8)+6).min(80);
                let bottom=((self.data[2]&255)-6).max(81);
                self.data[2]=(top<<8)|bottom;
                if top==80&&bottom==81 {self.data[0]=5;}
            }
            5 if self.indoor => {
                self.animate_bg();
                if self.data[4]>=32 {self.data[0]=6;}
                else if self.data[3]>>3>=self.data[4] {
                    let dest=((self.data[1]>>3)&31) as usize;
                    for row in 0..10 {for off in 0..2 {self.map[(row+5)*32+(dest+off)%32]=0xf000;}}
                    self.data[4]+=2;
                }
            }
            5 => {self.map.fill(0);self.data[1]=0x00f1;self.data[2]=0x00a1;self.data[3]=self.data[11];self.data[4]=self.data[12];self.data[0]=6;}
            _ => {self.map.fill(0);return false;},
        }
        true
    }
    /// TRUE means PlayCry_Normal on this AnimateSprites callback.
    pub(crate) fn sprite(&mut self) -> bool {
        match self.sprite {
            1 => {self.x-=20;if self.x<=120 {self.x=120;self.hold=30;self.sprite=2;return true;}}
            2 => {self.hold-=1;if self.hold==0 {self.sprite=3;}}
            3 => {if self.x< -64 {self.done=true;}else{self.x-=20;}}
            _ => {}
        }
        false
    }
    pub(crate) fn vblank(&mut self) {
        self.visible=(if self.indoor {self.data[1]}else{self.data[5]}, self.x,
            self.data[1] as u16,self.data[2] as u16,self.win1);
    }
    pub(crate) fn draw(&self, fb:&mut FrameBuffer, field_objects:&FrameBuffer,
        flash:&crate::field_flash::FlashScreen, mon:Option<&[u8]>) {
        let art=firered_data::field_art::streaks(self.indoor);
        let (scroll,mon_x,winh,winv,win1)=self.visible;
        for y in 0..160usize {for x in 0..240usize {
            let hole=flash.contains(x,y);
            let band=if self.indoor {(40..120).contains(&y)&&win1}
                else {x>=usize::from(winh>>8)&&x<usize::from(winh&255)&&y>=usize::from(winv>>8)&&y<usize::from(winv&255)};
            let at=(y*240+x)*4;
            // WIN0 (the cave hole) wins over WIN1. Outside both, only backdrop.
            if self.indoor && !hole && band {
                fb.data[at..at+4].copy_from_slice(&[0,0,0,255]);
                if field_objects.data[at+3]!=0 {fb.data[at..at+4].copy_from_slice(&field_objects.data[at..at+4]);}
            }
            let bg_allowed=if self.indoor {hole||band}else{band};
            if bg_allowed && self.data[0]>=2 {
                let sx=(x as i32+i32::from(scroll)).rem_euclid(256) as usize;
                let entry=self.map[(y/8)*32+sx/8];
                let px=if entry&0x400!=0 {7-sx%8}else{sx%8};
                let py=if entry&0x800!=0 {7-y%8}else{y%8};
                if let Some(byte)=art.pixels.get(usize::from(entry&1023)*32+py*4+px/2) {
                    let index=if px%2==0 {byte>>4}else{byte&15};
                    if index!=0 {let c=art.palette[index as usize];fb.data[at..at+4].copy_from_slice(&[c[0],c[1],c[2],255]);}
                }
            }
            // The native sprite's x/y are its CENTER (320,80 on creation).
            let mx=x as i32-i32::from(mon_x)+32;
            let my=y as i32-48;
            if (hole||band) && (0..64).contains(&mx) && (0..64).contains(&my) {
                if let Some(mon)=mon {let source=(my*64+mx) as usize*4;
                    if mon[source+3]!=0 {fb.data[at..at+4].copy_from_slice(&mon[source..source+4]);}
                }
            }
        }}
    }
    pub(crate) fn debug_state(&self)->serde_json::Value {
        serde_json::json!({"mon":self.mon,"indoor":self.indoor,"state":self.data[0],
            "sprite":self.sprite,"x":self.x,"hold":self.hold,"done":self.done,"window1":self.win1})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flash_banner_matches_original_c_tasks_sprites_and_bg_map() {
        let original=include_bytes!("../../../assets/flash_native/show-mon.bin");
        assert_eq!(&original[..8],b"SHOWM001");let mut at=8;
        for indoor in [false,true] {
            let mut show=ShowMon::new(2,indoor);let mut active=true;let mut cries=0;
            for frame in 0..130 {
                show.vblank();
                if active {active=show.task();}
                if active&&show.sprite() {cries+=1;}
                let hash=show.map.iter().flat_map(|v|v.to_le_bytes()).fold(2166136261u32,
                    |h,v|(h^u32::from(v)).wrapping_mul(16777619));
                let mut got:Vec<u32>=show.data[..6].iter().map(|d|*d as i32 as u32).collect();
                got.extend([u32::from(show.sprite),show.x as i32 as u32,show.hold as u32,
                    u32::from(show.done),cries,u32::from(active),hash]);
                let expected:Vec<u32>=original[at..at+52].chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())).collect();
                assert_eq!(got,expected,"indoor={indoor}, frame={frame}");at+=52;
            }
        }
        assert_eq!(at,original.len());
    }
}
