//! Data-driven credits presentation. Map resources are rendered without field
//! scripts or NPC state, so viewing a shot cannot mutate the player's world.
use super::*;
use super::AuthoredCreditsScreen as CreditsScreen;
use serde_json::Value;
use std::sync::OnceLock;

pub(super) fn config()->&'static Value{
    static CFG:OnceLock<Value>=OnceLock::new();
    CFG.get_or_init(||serde_json::from_str(include_str!("../../../../assets/credits_timeline.json")).expect("credits timeline"))
}
fn n(c:&Value,k:&str)->i32{c[k].as_i64().unwrap_or(0)as i32}
fn s<'a>(c:&'a Value,k:&str)->&'a str{c[k].as_str().unwrap_or("")}
fn b(c:&Value,k:&str)->bool{c[k].as_bool().unwrap_or(false)}
fn commands()->&'static [Value]{config()["commands"].as_array().expect("timeline commands")}
struct Shot{map:GameMap,command:usize,elapsed:u32}
pub(super) struct Timeline{
    pub(super) index:usize,
    pub(super) frame:u32,
    pub(super) clock:u32,
    shot:Option<Shot>,
    prior:Option<(usize,u32)>,
    female:bool,
}
impl Timeline{
    pub(super) fn new(female:bool)->Self{let mut t=Self{index:0,frame:0,clock:0,shot:None,prior:None,female};t.enter();t}
    fn enter(&mut self){
        if let Some(c)=commands().get(self.index){
            if s(c,"kind")=="map"{self.shot=GameMap::load(s(c,"map")).map(|map|Shot{map,command:self.index,elapsed:0});}
            if s(c,"kind")=="wait"&&b(c,"clear_text"){self.prior=None;}
        }
    }
    pub(super) fn play_cues(&self,bus:&mut crate::sfx::SfxBus){
        let Some(c)=commands().get(self.index) else{return};
        let species=s(c,"cry_species");
        if s(c,"kind")=="mon" && !species.is_empty() && species!="none" && self.frame==n(c,"cry_frame")as u32 {
            bus.cry_no_duck(species,0);
        }
    }
    pub(super) fn update(&mut self,input:&InputState)->bool{
        let Some(c)=commands().get(self.index) else{return false};
        self.clock=self.clock.wrapping_add(1);
        if matches!(s(c,"kind"),"map"|"staff"|"wait"){if let Some(shot)=&mut self.shot{shot.elapsed=shot.elapsed.saturating_add(1);}}
        self.frame=self.frame.saturating_add(1);
        let a=input.is_just_pressed(GbButton::A);let key=a||input.is_just_pressed(GbButton::B);
        let duration=n(c,"duration")as u32;
        let advance=match s(c,"kind"){
            "wait"=>(b(c,"button")&&key)||(duration>0&&self.frame>=duration),
            "closing"=>key||(!b(c,"wait")&&self.frame>=duration),
            _=>a||self.frame>=duration,
        };
        if advance{
            if s(c,"kind")!="wait"{self.prior=Some((self.index,self.frame.saturating_sub(1)));}
            self.index+=1;self.frame=0;self.enter();
        }
        self.index<commands().len()
    }
    pub(super) fn draw(&self,fb:&mut FrameBuffer){
        for p in fb.data.chunks_exact_mut(4){p.copy_from_slice(&[0,0,0,255]);}
        if let Some(c)=commands().get(self.index){
            if s(c,"kind")=="wait"{
                if !b(c,"clear_text"){if let Some((index,frame))=self.prior{self.visual(fb,&commands()[index],frame);return;}}
                self.map(fb);
            }else{self.visual(fb,c,self.frame);}
        }
    }
    fn visual(&self,fb:&mut FrameBuffer,c:&Value,t:u32){
        match s(c,"kind"){
            "map"=>self.map(fb),
            "staff"=>{
                self.map(fb);
                if let Some(page)=firered_data::credits::page_by_id(s(c,"page")){CreditsScreen::draw_staff_page(fb,page,24,16,120);}
            }
            "mon"=>{
                let ring=interpolate(n(c,"ring_from"),n(c,"ring_to"),t,n(c,"duration")as u32);
                match s(c,"backdrop"){
                    "ring"=>{let(w,h,p)=firered_data::credits::circle();if s(c,"ring_mode")=="affine"{affine(fb,w,h,p,n(c,"x"),n(c,"ring_y"),interpolate(n(c,"ring_affine_from"),n(c,"ring_affine_to"),t,n(c,"duration")as u32));}else{scaled(fb,w,h,p,n(c,"x"),n(c,"ring_y")-((h as i32*ring/100)/2),ring);}}
                    "ball"=>{if let Some((w,h,p))=firered_data::credits::scene_sprite("pokeball"){CreditsScreen::draw_scene_art(fb,w,h,p,120-w as i32/2,80-h as i32/2);}}
                    _=>{}
                }
                let background=if c["layers"].as_array().is_some_and(|v|!v.is_empty()){Some(fb.data.clone())}else{None};
                draw_art(fb,s(c,"sprite"),t,n(c,"frame"),n(c,"x"),n(c,"y"),interpolate(n(c,"scale_from"),n(c,"scale_to"),t,n(c,"duration")as u32),None);
                for layer in c["layers"].as_array().into_iter().flatten(){draw_art(fb,s(layer,"sprite"),t,n(layer,"frame"),n(layer,"x"),n(layer,"y"),n(layer,"scale"),if b(layer,"replace"){background.as_deref()}else{None});}

            }
            "closing"=>CreditsScreen::draw_image_scaled(fb,if s(c,"screen")=="copyright"{"credits_copyright"}else{"credits_the_end"},240,160,1,0),
            "legacy"=>{
                if let Some(page)=firered_data::credits::pages().iter().position(|page|page.id==s(c,"page")){
                    CreditsScreen{timeline:None,female:self.female,page,frame:t,scroll:self.clock}.draw(fb);
                }
            }
            _=>{}
        }
        let mut dark=0;
        let fade_in=n(c,"fade_in");let fade_out=n(c,"fade_out");let duration=n(c,"duration");
        if fade_in>0&&(t as i32)<fade_in{dark=(fade_in-t as i32)*16/fade_in;}
        if fade_out>0&&(t as i32)>=duration-fade_out{dark=dark.max((t as i32+1-(duration-fade_out))*16/fade_out);}
        if dark>0{for p in fb.data.chunks_exact_mut(4){for v in &mut p[..3]{*v=(*v as i32*(16-dark.clamp(0,16))/16)as u8;}}}
    }
    fn map(&self,fb:&mut FrameBuffer){
        let Some(shot)=&self.shot else{return};let c=&commands()[shot.command];let map=&shot.map;
        let elapsed=shot.elapsed.min(n(c,"pan_frames")as u32)as i32;
        let (center_x,center_y,zoom)=camera(c,elapsed as u32);
        for y in 0..160i32{for x in 0..240i32{
            let(wx,wy)=(center_x+((x-120)*100).div_euclid(zoom),center_y+((y-80)*100).div_euclid(zoom));let(mx,my)=(wx.div_euclid(16),wy.div_euclid(16));
            let Some(mt)=map.metatile(map.block_at(mx,my)&1023)else{continue};let(lx,ly)=(wx.rem_euclid(16)as usize,wy.rem_euclid(16)as usize);
            for half in [0,4]{let entry=TileEntry::decode(mt.entries[half+ly/8*2+lx/8]);let Some(tile)=map.tile(entry.tile)else{continue};let(sx,sy)=(if entry.hflip{7-lx%8}else{lx%8},if entry.vflip{7-ly%8}else{ly%8});let ci=tile[sy*8+sx];
                if ci!=0{let color=map.palette(entry.pal)[ci as usize];if color.a!=0{fb.set_pixel(x as u32,y as u32,color);}}
            }
        }}
        let mut x=n(c,"avatar_x");let mut y=n(c,"avatar_y");
        match s(c,"avatar_motion"){
            "enter_right"=>x+=(64-shot.elapsed as i32).max(0),
            "enter_bottom"=>y+=(80-shot.elapsed as i32/2).max(0),
            "exit_left"=>x-=shot.elapsed.min(1000)as i32,
            _=>{}
        }
        let ground=match s(c,"ground"){"city"=>Some(0),"dirt"=>Some(1),"grass"=>Some(2),_=>None};
        if let Some(index)=ground{let g=&firered_data::credits::grounds()[index];let pose=(self.clock as u64*n(c,"ground_speed")as u64/8%8)as usize;let stride=64*32*4;CreditsScreen::draw_scene_art(fb,64,32,&g.pixels[pose*stride..(pose+1)*stride],x-32,y+22);}
        let name=if s(c,"avatar")=="player"{if self.female{"player_female"}else{"player_male"}}else{s(c,"avatar")};
        if let Some((w,_,p))=firered_data::credits::scene_sprite(name){let pose=self.clock as usize/8%6;let stride=w as usize*64*4;CreditsScreen::draw_scene_art(fb,w,64,&p[pose*stride..(pose+1)*stride],x-w as i32/2,y-32);}
    }
}
fn camera(c:&Value,elapsed:u32)->(i32,i32,i32){
 let keys=c["camera"].as_array().filter(|keys|!keys.is_empty());
 let Some(keys)=keys else{return(n(c,"x")*16+8+n(c,"dx")*elapsed as i32,n(c,"y")*16+8+n(c,"dy")*elapsed as i32,100)};
 for pair in keys.windows(2){let start=n(&pair[0],"frame")as u32;let end=n(&pair[1],"frame")as u32;
  if elapsed<=end{let t=elapsed.saturating_sub(start);let duration=end.saturating_sub(start)+1;return(interpolate(n(&pair[0],"cx"),n(&pair[1],"cx"),t,duration),interpolate(n(&pair[0],"cy"),n(&pair[1],"cy"),t,duration),interpolate(n(&pair[0],"zoom"),n(&pair[1],"zoom"),t,duration).max(1));}
 }
 let last=keys.last().unwrap();(n(last,"cx"),n(last,"cy"),n(last,"zoom").max(1))
}

fn interpolate(from:i32,to:i32,t:u32,duration:u32)->i32{if duration<=1{return to}from+((to-from)as i64*t.min(duration-1)as i64/(duration-1)as i64)as i32}
fn scaled(fb:&mut FrameBuffer,w:u32,h:u32,pixels:&[u8],cx:i32,y:i32,scale:i32){
    let(dw,dh)=((w as i32*scale/100).max(1),(h as i32*scale/100).max(1));let x=cx-dw/2;
    for dy in y.max(0)..(y+dh).min(160){for dx in x.max(0)..(x+dw).min(240){
        let sx=((2*(dx-x)+1)*w as i32/(2*dw)).min(w as i32-1)as usize;let sy=((2*(dy-y)+1)*h as i32/(2*dh)).min(h as i32-1)as usize;let i=(sy*w as usize+sx)*4;
        if pixels[i+3]!=0{fb.set_pixel(dx as u32,dy as u32,Rgba::new(pixels[i],pixels[i+1],pixels[i+2],255));}
    }}
}

fn art(name:&str,t:u32,frame:i32)->Option<(u32,u32,&'static [u8])>{
 if name.starts_with("asset:"){return firered_data::studio_pixel_art::frame(name,frame,t);}
 let value=if let Some(species)=name.strip_prefix("species:"){firered_data::IconDb::shared().front(species).or_else(||if species=="UNOWN"{firered_data::IconDb::unown_front(0)}else{None}).map(|p|(64,64,p))}else if name=="white_circle"{Some(firered_data::credits::circle())}else{firered_data::credits::scene_sprite(name)};
 value.map(|(w,h,p)|if matches!(name,"player_male"|"player_female"|"rival"){let stride=w as usize*64*4;let pose=t as usize/8%6;(w,64,&p[pose*stride..(pose+1)*stride])}else{(w,h,p)})
}
fn draw_art(fb:&mut FrameBuffer,name:&str,t:u32,frame:i32,cx:i32,y:i32,scale:i32,background:Option<&[u8]>){
 let Some((w,h,p))=art(name,t,frame) else{return};
 if let Some(background)=background{
  let(dw,dh)=((w as i32*scale/100).max(1),(h as i32*scale/100).max(1));let x=cx-dw/2;
  for dy in y.max(0)..(y+dh).min(160){for dx in x.max(0)..(x+dw).min(240){let i=(dy as usize*240+dx as usize)*4;fb.data[i..i+4].copy_from_slice(&background[i..i+4]);}}
 }
 scaled(fb,w,h,p,cx,y,scale);
}
fn affine(fb:&mut FrameBuffer,w:u32,h:u32,p:&[u8],cx:i32,cy:i32,coefficient:i32){
 for y in 0..160i32{let sy=(h as i32/2*256+(y-cy)*coefficient).div_euclid(256);if sy<0||sy>=h as i32{continue}
  for x in 0..240i32{let sx=(w as i32/2*256+(x-cx)*coefficient).div_euclid(256);if sx<0||sx>=w as i32{continue}let i=(sy as usize*w as usize+sx as usize)*4;if p[i+3]!=0{fb.set_pixel(x as u32,y as u32,Rgba::new(p[i],p[i+1],p[i+2],255));}}
 }
}
