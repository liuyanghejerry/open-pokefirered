//! Native Teachy TV BG/OAM compositor (`teachy_tv.c`).
//!
//! Draw is read-only: task writes, scheduled map DMA and each VBlank transfer
//! have distinct owners. Indices remain indices until the final RGB555 write,
//! so WIN0 darkening and per-plane palette fades follow GBA priority selection.
use crate::teachy_tv::GraphicsOp;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{LatinFont, TextWindow};
use std::{collections::BTreeMap, sync::OnceLock};

const TILES: &[u8] = include_bytes!("../../../assets/teachy_tv_native/tiles.4bpp");
const SCREEN: &[u8] = include_bytes!("../../../assets/teachy_tv_native/screen.bin");
const TITLE: &[u8] = include_bytes!("../../../assets/teachy_tv_native/title.bin");
const MAP_TILES: &[u8] = include_bytes!("../../../assets/teachy_tv_native/route_bg.4bpp");
const MAP: &[u8] = include_bytes!("../../../assets/teachy_tv_native/route_bg.bin");
const PALETTE: &[u8] = include_bytes!("../../../assets/teachy_tv_native/bg.gbapal");
const HOST: &[u8] = include_bytes!("../../../assets/teachy_tv_native/host.4bpp");
const HOST_PAL: &[u8] = include_bytes!("../../../assets/teachy_tv_native/host.gbapal");
const GRASS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/grass.4bpp");
const GRASS_PAL: &[u8] = include_bytes!("../../../assets/teachy_tv_native/grass.gbapal");
const ARROWS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/scroll_arrow.4bpp");
const ARROWS_PAL: &[u8] = include_bytes!("../../../assets/teachy_tv_native/scroll_arrow.gbapal");
pub(crate) static DOWN_ARROWS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/down_arrows.shades");
const SINE: &[u8] = include_bytes!("../../../assets/teachy_tv_native/sine.bin");
pub(crate) static MALE: &[u8] = include_bytes!("../../../assets/teachy_tv_native/male.shades");
pub(crate) static MALE_WIDTHS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/male.widths");
const END: [u16; 16] = [0xd1,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,
                       0xe1,0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8];
const LABELS: [&str; 7] = ["gTeachyTvString_TeachBattle", "gTeachyTvString_StatusProblems",
    "gTeachyTvString_TypeMatchups", "gTeachyTvString_CatchPkmn", "gTeachyTvString_AboutTMs",
    "gTeachyTvString_RegisterItem", "gTeachyTvString_Cancel"];

#[derive(serde::Deserialize)]
struct NativeText { bytes: Vec<u8>, text: String }
fn texts() -> &'static BTreeMap<String, NativeText> {
    static DATA: OnceLock<BTreeMap<String, NativeText>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../../assets/teachy_tv_native/text.json"))
        .expect("retail Teachy TV text"))
}
pub(crate) fn text_bytes(symbol: &str) -> Option<&'static [u8]> {
    texts().get(symbol).map(|s| s.bytes.as_slice())
}
pub(crate) fn text_string(symbol: &str) -> Option<&'static str> {
    texts().get(symbol).map(|s| s.text.as_str())
}
pub(crate) fn male_text_width(text: &str) -> i32 {
    LatinFont::expand_codes(text).into_iter().map(|c| male_width(c) as i32).sum()
}
fn male_width(c: u16) -> usize { MALE_WIDTHS.get(c as usize).copied().unwrap_or(6) as usize }
fn word(bytes: &[u8], index: usize) -> u16 {
    bytes.get(index*2..index*2+2).map(|p|u16::from_le_bytes([p[0],p[1]])).unwrap_or(0)
}
fn tile_pixel(bytes: &[u8], tile: usize, x: usize, y: usize) -> u8 {
    let b = bytes.get(tile*32+y*4+x/2).copied().unwrap_or(0);
    (b >> ((x&1)*4)) & 15
}

#[derive(Clone, Debug)]
struct Host { x:i16, y:i16, anim:u8, age:u32, visible:bool, frame:u8, flip:bool }
impl Default for Host {
    fn default()->Self {Self{x:0,y:0,anim:0,age:0,visible:false,frame:0,flip:false}}
}
#[derive(Clone, Debug)]
struct Grass { x:i16,y:i16,age:u16,mode:bool,split:bool,frame:u8,ended:bool }
#[derive(Clone, Default)]
struct Sprites {
    host:Host, grass:Vec<Option<Grass>>, arrows:bool, scroll:u16, arrow_age:u16, arrow_y:i16,
}
struct Bg {
    maps:Box<[[u16;1024];4]>, text:TextWindow, menu:TextWindow,
    text_shown:bool, menu_shown:bool,
}
impl Clone for Bg {
    fn clone(&self) -> Self {
        let mut m = Self::alloc_maps();
        *m = *self.maps;
        Self {
            maps: m,
            text: self.text.clone(),
            menu: self.menu.clone(),
            text_shown: self.text_shown,
            menu_shown: self.menu_shown,
        }
    }
}
impl Bg {
    fn alloc_maps() -> Box<[[u16;1024];4]> {
        vec![[0u16;1024];4].into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!())
    }
    fn new()->Self {Self{maps:Self::alloc_maps(),text:TextWindow::new(208,32,12),
        menu:TextWindow::new(176,96,0),text_shown:false,menu_shown:false}}
}
pub(crate) struct TeachyTvGraphics {
    cpu:Bg, queued:Bg, visible:Bg, scheduled:[bool;4],
    sprites:Sprites, built:Sprites, oam:Sprites, images:Sprites,
    map_x:i16,map_y:i16,window:bool,grass_dx:i16,grass_dy:i16,grass_disabled:bool,
    loaded:bool,visible_palette:bool,
    arrow_phase:usize,
}
impl TeachyTvGraphics {
    pub(crate) fn new()->Self {Self{cpu:Bg::new(),queued:Bg::new(),visible:Bg::new(),
        scheduled:[false;4],sprites:Sprites::default(),built:Sprites::default(),
        oam:Sprites::default(),images:Sprites::default(),map_x:-16,map_y:40,window:false,
        grass_dx:0,grass_dy:0,grass_disabled:false,loaded:false,visible_palette:false,arrow_phase:0}}
    pub(crate) fn set_arrow_phase(&mut self,phase:usize) {self.arrow_phase=phase&3;}

    pub(crate) fn apply(&mut self, op:GraphicsOp) {
        match op {
            GraphicsOp::ResetResources => *self=Self::new(),
            GraphicsOp::LoadAssets => {
                self.loaded=true;
                for i in 0..1024 {self.cpu.maps[1][i]=word(SCREEN,i);self.cpu.maps[3][i]=word(MAP,i);}
            }
            GraphicsOp::SetupWindows => {
                self.cpu.text.fill(12);self.cpu.text_shown=true;self.cpu.menu_shown=true;
                self.queued.text=self.cpu.text.clone();
            }
            GraphicsOp::Menu{has_tm_case,scroll,row} => self.menu(has_tm_case,scroll,row),
            GraphicsOp::HideMenu => {self.cpu.menu_shown=false;self.sprites.arrows=false;},
            GraphicsOp::WindowRegs{menu} => self.window=menu,
            GraphicsOp::StaticNoise => {}, // service supplies 312 shared-RNG words via static_noise
            GraphicsOp::ShowTitle => {for i in 0..1024 {self.cpu.maps[2][i]=word(TITLE,i);}self.scheduled[2]=true;},
            GraphicsOp::ClearTitle => {for y in 1..13 {for x in 2..28 {self.cpu.maps[2][y*32+x]=0;}}self.scheduled[2]=true;},
            GraphicsOp::Host{x,y,anim,visible,restart_anim} => {
                let h=&mut self.sprites.host;h.x=x;h.y=y;h.visible=visible;
                if restart_anim {h.anim=anim;h.age=0;}
            }
            GraphicsOp::MapScroll{x,y} => {self.map_x=x;self.map_y=y;},
            GraphicsOp::ClearText => {self.cpu.text.fill(12);self.queued.text=self.cpu.text.clone();},
            GraphicsOp::EndGraphic{shown} => {
                for y in 0..2 {for x in 0..8 {self.cpu.maps[1][(y+10)*32+x+20]=if shown {END[y*8+x]}else{0};}}
                self.scheduled[1]=true;
            }
            GraphicsOp::SpawnGrass{x,y,mode} => {
                let g=Some(Grass{x,y,age:if mode{40}else{0},mode,split:false,frame:if mode{0}else{1},ended:false});
                if let Some(slot)=self.sprites.grass.iter_mut().find(|s|s.is_none()){*slot=g;}
                else {self.sprites.grass.push(g);}
            }
            GraphicsOp::GrassMotion{dx,dy,disabled} => {self.grass_dx=dx;self.grass_dy=dy;self.grass_disabled=disabled;},
            GraphicsOp::ScheduleBgCopy(bg) => {if let Some(s)=self.scheduled.get_mut(bg as usize){*s=true;}},
            GraphicsOp::AnimateSprites => self.animate(),
            GraphicsOp::BuildOamBuffer => self.built=self.sprites.clone(),
            GraphicsOp::ScheduledBgCopies => self.scheduled_copy(),
            GraphicsOp::VBlankLoadOam => self.oam=self.built.clone(),
            GraphicsOp::VBlankSpriteCopies => self.images=self.built.clone(),
            GraphicsOp::VBlankTransferPalette => {self.visible=self.queued.clone();self.visible_palette=true;},
            GraphicsOp::FreeResources => {}, // VRAM/OAM persist through the outgoing transition
        }
    }
    /// `TeachyTvBg2AnimController`: callers consume the shared Random service;
    /// this method deliberately neither invents a PRNG nor advances a clock.
    pub(crate) fn static_noise(&mut self, random_words:&[u16]) {
        assert_eq!(random_words.len(),312);
        for (i,&r) in random_words.iter().enumerate() {
            self.cpu.maps[2][(i/26+1)*32+i%26+2]=0x301f+((r&3)<<10);
        }
        self.scheduled[2]=true;
    }
    fn menu(&mut self,has_tm_case:bool,scroll:u16,row:u16) {
        self.cpu.menu.fill(0);self.cpu.menu_shown=true;
        let count=if has_tm_case{6}else{5};let y0=if has_tm_case{6}else{14};
        for i in 0..count {
            let item=if !has_tm_case&&i==4 {6}else{(scroll as usize+i).min(6)};
            if let Some(bytes)=text_bytes(LABELS[item]) {print_normal(&mut self.cpu.menu,bytes,8,y0+i as i32*14,1,0,2);}
        }
        print_normal(&mut self.cpu.menu,&[0xef,0xff],0,y0+row as i32*14,1,0,2);
        self.queued.menu=self.cpu.menu.clone();
        if has_tm_case&&!self.sprites.arrows {self.sprites.arrow_age=0;self.sprites.arrow_y=0;}
        self.sprites.arrows=has_tm_case;self.sprites.scroll=scroll;
        self.scheduled[0]=true;
    }
    /// Paint the existing native printer's current visible buffer, without
    /// advancing that printer or replacing its page/scroll/acknowledgement owner.
    pub(crate) fn set_text_lines(&mut self,lines:&[String],reveal:usize,scroll_pixels:u8,arrow:Option<(i32,i32)>) {
        self.cpu.text.fill(12);let mut remain=reveal;
        for (i,line) in lines.iter().enumerate() {
            let mut x=0;let y=1+i as i32*15-i32::from(scroll_pixels);
            for ch in line.chars().take(remain) {
                if let Some(c)=LatinFont::code_char(ch) {
                    let w=male_width(c);let base=c as usize*256;
                    self.cpu.text.put_glyph(x,y,w,14,1,12,3,|gx,gy|MALE.get(base+gy*16+gx).copied().unwrap_or(0));x+=w as i32;
                }
            }
            remain=remain.saturating_sub(line.chars().count());
        }
        if let Some((x,y))=arrow {for gy in 0..12 {for gx in 0..10 {
            let n=DOWN_ARROWS.get(gy*128+[0,16,32,16][self.arrow_phase]+gx).copied().unwrap_or(0);
            // BlitBitmapRectToWindow uses source color-key0 after clearing
            // the arrow rectangle to this printer's background (12).
            if n!=0 {self.cpu.text.set(x+gx as i32,y+gy as i32,n);}
        }}}
        self.queued.text=self.cpu.text.clone();
    }
    fn scheduled_copy(&mut self) {
        for bg in 0..4 {if self.scheduled[bg] {self.queued.maps[bg]=self.cpu.maps[bg];self.scheduled[bg]=false;}}
        self.queued.text_shown=self.cpu.text_shown;self.queued.menu_shown=self.cpu.menu_shown;
    }
    fn animate(&mut self) {
        let h=&mut self.sprites.host;
        let (frame,flip)=match h.anim {
            0=>(0,false),1=>(1,false),2=>(2,false),3=>(2,true),
            a@4..=7=>{let phase=(h.age/8)%4;let v=match(a-4,phase){(0,0)=>3,(0,2)=>4,(1,0)=>5,(1,2)=>6,(2|3,0)=>7,(2|3,2)=>8,(0,_)=>0,(1,_)=>1,_=>2};(v,a==7)},
            _=>(0,false),
        };
        h.frame=frame;h.flip=flip;h.age=h.age.wrapping_add(1);
        let (hx,hy)=(h.x,h.y);
        for slot in &mut self.sprites.grass {
            let Some(g)=slot else{continue;};
            if self.grass_disabled {*slot=None;continue;}
            // Sprite callback precedes AnimateSprite: animCmdIndex is from the
            // previous callback, including its first-frame subsprite split.
            g.split=!g.mode&&g.age<=10;
            g.x=g.x.wrapping_add(self.grass_dx);g.y=g.y.wrapping_add(self.grass_dy);
            if g.ended {let dx=g.x-hx;let dy=g.y-hy;if dx<=-16||dx>=16||dy<=-16||dy>=24 {*slot=None;continue;}}
            let frame=[1,2,3,4,0][usize::from((g.age/10).min(4))];
            g.frame=frame;g.ended=g.age>=50;g.age=g.age.saturating_add(1);
        }
        if self.sprites.arrows {
            let age=self.sprites.arrow_age;
            if age!=0 {self.sprites.arrow_y=word(SINE,((age-1)*8&255)as usize)as i16*2/256;}
            self.sprites.arrow_age=age.wrapping_add(1);
        }
    }
    fn bg_at(&self,bg:usize,x:usize,y:usize)->Option<u16> {
        if bg==0&&self.visible.menu_shown&&(32..208).contains(&x)&&(8..104).contains(&y) {
            let n=self.visible.menu.at(x-32,y-8);return(n!=0).then_some(48+u16::from(n));
        }
        if bg==1&&self.visible.text_shown&&(16..224).contains(&x)&&(120..152).contains(&y) {
            let n=self.visible.text.at(x-16,y-120);return(n!=0).then_some(48+u16::from(n));
        }
        let (sx,sy)=if bg==3 {((x as i32+i32::from(self.map_x)).rem_euclid(256)as usize,
            (y as i32+i32::from(self.map_y)).rem_euclid(256)as usize)}else{(x,y)};
        let entry=self.visible.maps[bg][sy/8*32+sx/8];let tile=usize::from(entry&1023);
        let xx=if entry&1024!=0{7-sx%8}else{sx%8};let yy=if entry&2048!=0{7-sy%8}else{sy%8};
        let n=tile_pixel(if bg==3{MAP_TILES}else{TILES},tile,xx,yy);
        (n!=0).then_some((entry>>12)*16+u16::from(n))
    }
    /// Read-only composition of the last completed scheduled/VBlank transfers.
    pub(crate) fn draw(&self,fb:&mut FrameBuffer,bg_fade:u8,obj_fade:u8) {
        self.draw_with_bg_scroll(fb,bg_fade,obj_fade,None);
    }
    /// Slice-transition HBlank changes BG1/2/3 HOFS while OBJ and BG0 retain
    /// their own positions. WIN0 transition masks are composed by its owner.
    pub(crate) fn draw_with_bg_scroll(&self,fb:&mut FrameBuffer,bg_fade:u8,obj_fade:u8,bg_hofs:Option<&[i16;160]>) {
        if !self.loaded||!self.visible_palette {fb.clear(Rgba::BLACK);return;}
        // Native OAM sort: grass subpriority0, host8; arrows priority0. OBJ wins
        // a same-priority BG tie. First nontransparent OBJ pixel wins OAM ties.
        let mut objects=vec![None::<(u16,u8)>;240*160];
        if self.oam.arrows {
            if self.oam.scroll!=0 {self.obj(&mut objects,ARROWS,ARROWS_PAL,4,16,16,112,4+self.oam.arrow_y,false,false,0);}
            if self.oam.scroll!=1 {self.obj(&mut objects,ARROWS,ARROWS_PAL,4,16,16,112,92-self.oam.arrow_y,false,true,0);}
        }
        let mut grass_order:Vec<usize>=(0..self.oam.grass.len()).collect();
        grass_order.sort_by_key(|&i|std::cmp::Reverse(self.oam.grass[i].as_ref().map(|g|g.y).unwrap_or(i16::MIN)));
        for i in grass_order {
            let slot=&self.oam.grass[i];
            let Some(g)=slot else{continue;};let img=self.images.grass.get(i).and_then(|s|s.as_ref()).unwrap_or(g);
            for yy in 0..16 {let priority=if g.split&&yy<8{3}else{2};
                self.obj_row(&mut objects,GRASS,GRASS_PAL,img.frame as usize*4,16,g.x-8,g.y-8,yy,false,false,priority);}
        }
        if self.oam.host.visible {
            let h=&self.oam.host;let img=&self.images.host;
            self.obj(&mut objects,HOST,HOST_PAL,img.frame as usize*8,16,32,h.x-8,h.y-16,img.flip,false,2);
        }
        for y in 0..160 {for x in 0..240 {
            let mut raw=word(PALETTE,0);let mut priority=4;let mut plane=4;
            for bg in [3,2,0,1] {let p=[1,0,2,3][bg];let sample_x=if bg!=0{(x as i32+bg_hofs.map_or(0,|a|i32::from(a[y])-if bg==3{i32::from(self.map_x)}else{0})).rem_euclid(256)as usize}else{x};
                if p<=priority {if let Some(index)=self.bg_at(bg,sample_x,y){raw=word(PALETTE,index as usize);priority=p;plane=bg;}}}
            let mut coeff=bg_fade;
            if let Some((c,p))=objects[y*240+x] {if p<=priority {raw=c;plane=4;coeff=obj_fade;}}
            raw=blend_black(raw,coeff.min(16));
            if self.window&&(28..212).contains(&x)&&(12..100).contains(&y)&&matches!(plane,2|3) {raw=darken(raw,5);}
            let expand=|q:u16|((q<<3)|(q>>2))as u8;
            fb.set_pixel(x as u32,y as u32,Rgba::rgb(expand(raw&31),expand(raw>>5&31),expand(raw>>10&31)));
        }}
    }
    #[allow(clippy::too_many_arguments)]
    fn obj(&self,out:&mut[Option<(u16,u8)>],tiles:&[u8],pal:&[u8],first:usize,w:usize,h:usize,x:i16,y:i16,hf:bool,vf:bool,p:u8) {
        for yy in 0..h {self.obj_row(out,tiles,pal,first,w,x,y,yy,hf,vf,p);}
    }
    #[allow(clippy::too_many_arguments)]
    fn obj_row(&self,out:&mut[Option<(u16,u8)>],tiles:&[u8],pal:&[u8],first:usize,w:usize,x:i16,y:i16,yy:usize,hf:bool,vf:bool,p:u8) {
        let py=i32::from(y)+yy as i32;if !(0..160).contains(&py){return;}
        for xx in 0..w {
            let px=i32::from(x)+xx as i32;if !(0..240).contains(&px){continue;}
            let sx=if hf{w-1-xx}else{xx};let sy=if vf{15-yy}else{yy};
            let n=tile_pixel(tiles,first+sy/8*(w/8)+sx/8,sx%8,sy%8);if n==0{continue;}
            let dest=&mut out[py as usize*240+px as usize];
            if dest.is_none_or(|(_,old)|p<old){*dest=Some((word(pal,n as usize),p));}
        }
    }
    pub(crate) fn debug_snapshot(&self)->serde_json::Value {
        serde_json::json!({"loaded":self.loaded,"palette_transferred":self.visible_palette,
            "window":self.window,"map_x":self.map_x,"map_y":self.map_y,
            "menu_visible":self.visible.menu_shown,"text_visible":self.visible.text_shown,
            "host_frame":self.images.host.frame,"host_age":self.sprites.host.age,
            "host_xy":[self.oam.host.x,self.oam.host.y],"host_visible":self.oam.host.visible,
            "grass_count":self.oam.grass.iter().filter(|s|s.is_some()).count(),"scheduled":self.scheduled})
    }
}
fn darken(color:u16,coefficient:u8)->u16 {
    let c=u16::from(coefficient.min(16));
    (0..3).fold(0,|out,k|{let v=color>>(k*5)&31;out|((v-v*c/16)<<(k*5))})
}
fn blend_black(color:u16,coefficient:u8)->u16 {
    let scale=16-u16::from(coefficient.min(16));
    (0..3).fold(0,|out,k|{let v=color>>(k*5)&31;out|((v*scale/16)<<(k*5))})
}
fn print_normal(window:&mut TextWindow,bytes:&[u8],mut x:i32,y:i32,fg:u8,bg:u8,shadow:u8) {
    for &b in bytes {if b==255{break;}let c=u16::from(b);let w=LatinFont::width(c);
        window.put_glyph(x,y,w,14,fg,bg,shadow,|gx,gy|LatinFont::shade(c,gx,gy));x+=w as i32;}
}

#[cfg(test)]
#[path = "tests/teachy_tv_render_tests.rs"]
mod tests;
