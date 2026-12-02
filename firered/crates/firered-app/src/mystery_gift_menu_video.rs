//! BPRE Mystery Gift video ownership. CPU windows/maps are distinct from VRAM,
//! palette buffers from PLTT, and built sprites from OAM. Only VBlank commits
//! queued work. Rendering reads the committed hardware channels.
use super::{render,Phase};
use dotzuki_engine::render::{FrameBuffer,Rgba};
use firered_data::{mystery_gift_native::MysteryGiftSave876,field_text_native::literal};
use std::collections::VecDeque;
use std::sync::{Arc,RwLock};
use crate::native_palette as palette;
macro_rules! asset {($n:literal)=>{include_bytes!(concat!("../../../assets/recreation-mystery-gift/native/ui/",$n)).as_slice()};}
const CHAR:[usize;4]=[0x8000,0,0,0];
const MAP:[usize;4]=[0x7800,0x7000,0x6800,0x6000];
#[derive(Clone,Copy)]
struct Template {bg:usize,x:usize,y:usize,w:usize,h:usize,pal:u16,base:usize}
impl Template {fn new(bg:usize,x:usize,y:usize,w:usize,h:usize,pal:u16,base:usize)->Self{Self{bg,x,y,w,h,pal,base}}}
struct Window {t:Template,pixels:Arc<RwLock<Vec<u8>>>}
impl Window {
    fn new(t:Template)->Self{Self{t,pixels:Arc::new(RwLock::new(vec![0;t.w*t.h*32]))}}
    fn pixel(&mut self,x:i32,y:i32,q:u8) {
        if x<0||y<0||x>=self.t.w as i32*8||y>=self.t.h as i32*8{return;}
        let (x,y)=(x as usize,y as usize);let p=((y/8)*self.t.w+x/8)*32+(y%8)*4+x%8/2;
        let shift=(x&1)*4;let mut pixels=self.pixels.write().unwrap();pixels[p]=(pixels[p]&!(15<<shift))|((q&15)<<shift);
    }
    fn fill(&mut self,value:u8) {self.pixels.write().unwrap().fill(value);}
    fn text(&mut self,source:&[u8],x:i32,y:i32,font:u8,colors:[u8;3]) {
        crate::native_menu_text::walk_text(source,font,colors,|xx,yy,q|self.pixel(x+xx,y+yy,q)).expect("admitted original menu text");
    }
}
enum Source {Map(usize),Window(Arc<RwLock<Vec<u8>>>),Bytes(Vec<u8>)}
struct Dma {source:Source,dest:usize,size:usize}
#[derive(Clone)]
struct Sprite {x:i32,y:i32,w:usize,h:usize,pixels:Vec<u8>,pal:usize,priority:u8}
pub(super) struct Video {
    maps:Box<[[u16;1024];4]>,vram:Box<[u8;65536]>,windows:Vec<Option<Window>>,dma:VecDeque<Dma>,
    pub pal:palette::Palette,
    pub bg:[bool;4],display_bg:[bool;4],bg_y:[u16;4],display_y:[u16;4],
    pub vblank_enabled:bool,pub hold_dma:bool,
    pub gift_state:u8,pub gift_loaded:bool,pub exiting:bool,pub news:bool,
    sprites:Vec<Sprite>,oam:Vec<Sprite>,
    win0:bool,display_win0:bool,
    pub scroll_offset:u16,pub scroll_pixels:u16,pub scrolling:bool,scroll_down:bool,scroll_end:u16,
    ui_ids:Vec<usize>,ui_message:bool,news_arrows:bool,
}
impl Video {
    pub fn new()->Self {
        let maps: Box<[[u16; 1024]; 4]> = vec![[0u16; 1024]; 4].into_boxed_slice().try_into().unwrap();
        let vram: Box<[u8; 65536]> = vec![0u8; 65536].into_boxed_slice().try_into().unwrap();
        Self {maps,vram,windows:(0..32).map(|_|None).collect(),dma:VecDeque::new(),pal:palette::Palette::new(),bg:[false;4],display_bg:[false;4],bg_y:[0;4],display_y:[0;4],vblank_enabled:false,hold_dma:false,gift_state:0,gift_loaded:false,exiting:false,news:false,sprites:Vec::new(),oam:Vec::new(),win0:false,display_win0:false,scroll_offset:0,scroll_pixels:0,scrolling:false,scroll_down:false,scroll_end:0,ui_ids:Vec::new(),ui_message:false,news_arrows:false}
    }
    fn add(&mut self,id:usize,t:Template){assert!(self.windows[id].is_none());self.windows[id]=Some(Window::new(t));}
    fn win(&mut self,id:usize)->&mut Window {self.windows[id].as_mut().expect("native window exists")}
    fn queue(&mut self,source:Source,dest:usize,size:usize) {assert!(self.dma.len()<128,"native DMA queue exhausted");assert!(dest+size<=65536);self.dma.push_back(Dma{source,dest,size});}
    fn tiles(&mut self,bg:usize,tile:usize,raw:&[u8]) {self.queue(Source::Bytes(raw.to_vec()),CHAR[bg]+tile*32,raw.len());}
    fn map_copy(&mut self,bg:usize) {self.queue(Source::Map(bg),MAP[bg],2048);}
    fn copy_window(&mut self,id:usize,full:bool) {
        let w=self.windows[id].as_ref().unwrap();let dest=CHAR[w.t.bg]+w.t.base*32;let size=w.pixels.read().unwrap().len();let bg=w.t.bg;let source=Arc::clone(&w.pixels);
        self.queue(Source::Window(source),dest,size);if full {self.map_copy(bg);}
    }
    fn put_window(&mut self,id:usize) {
        let t=self.windows[id].as_ref().unwrap().t;
        for y in 0..t.h {for x in 0..t.w {self.maps[t.bg][(t.y+y)*32+t.x+x]=((t.base+y*t.w+x) as u16)|(t.pal<<12);}}
    }
    fn fill_map(&mut self,bg:usize,x:usize,y:usize,w:usize,h:usize,value:u16) {for yy in y..y+h {for xx in x..x+w {self.maps[bg][yy*32+xx]=value;}}}
    fn border(&mut self,id:usize,clear:bool,user:bool) {
        let t=self.windows[id].as_ref().unwrap().t;let tile=if user{10}else{1};let pal=if user{14}else{15};
        for yy in 0..t.h+2 {for xx in 0..t.w+2 {
            if yy>0&&yy<=t.h&&xx>0&&xx<=t.w {continue;}
            let row=if yy==0{0}else if yy==t.h+1{2}else{1};let col=if xx==0{0}else if xx==t.w+1{2}else{1};
            self.maps[t.bg][(t.y+yy-1)*32+t.x+xx-1]=if clear{0}else{(tile+row*3+col) as u16|(pal<<12)};
        }}
    }
    fn clear_window_map(&mut self,id:usize) {let t=self.windows[id].as_ref().unwrap().t;self.fill_map(t.bg,t.x,t.y,t.w,t.h,0);}
    pub fn setup(&mut self,state:u8,style:usize) {
        match state {
            0=>{
                self.add(0,Template::new(0,0,0,30,2,15,0x13));self.add(1,Template::new(0,1,15,28,4,15,0x4f));self.add(2,Template::new(0,0,15,30,5,13,0x4f));
                self.tiles(3,0,asset!("menu-background.4bpp"));self.tiles(0,1,asset!("standard.4bpp"));
                self.pal.load(240,asset!("standard.gbapal"));
                let (sheet,pal)=firered_data::studio_window_art::user(style);let mut raw=vec![0u8;288];
                for y in 0..24 {for x in 0..24 {let q=(sheet[y*12+x/2]>>if x&1==0{4}else{0})&15;let p=((y/8)*3+x/8)*32+(y%8)*4+x%8/2;raw[p]|=q<<((x&1)*4);}}
                self.tiles(0,10,&raw);let mut raw=vec![];for c in pal {let v=(u16::from(c[0])>>3)|((u16::from(c[1])>>3)<<5)|((u16::from(c[2])>>3)<<10);raw.extend(v.to_le_bytes());}self.pal.load(224,&raw);
            }
            1=>{self.pal.load(0,asset!("menu-background.gbapal"));self.pal.load(208,asset!("standard.gbapal"));self.checker();self.top(false);}
            2=>{for bg in [3,2,1,0] {self.map_copy(bg);}}
            3=>{self.bg[0]=true;self.bg[3]=true;self.vblank_enabled=true;}
            _=>unreachable!(),
        }
    }
    pub fn vblank(&mut self) {
        // This boundary precedes the next CB2; draw never runs it implicitly.
        if self.vblank_enabled {self.oam=self.sprites.clone();self.pal.transfer();}
        self.display_bg=self.bg;self.display_y=self.bg_y;self.display_win0=self.win0;
        if self.hold_dma{return;}
        let mut transferred=0;
        while let Some(job)=self.dma.front() {
            if transferred+job.size>40*1024 {break;}let job=self.dma.pop_front().unwrap();transferred+=job.size;
            let bytes=match job.source {
                Source::Map(bg)=>self.maps[bg].iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>(),
                Source::Window(source)=>source.read().unwrap().clone(),
                Source::Bytes(bytes)=>bytes,
            };
            self.vram[job.dest..job.dest+job.size].copy_from_slice(&bytes[..job.size]);
        }
    }
    pub fn busy(&self)->bool {!self.dma.is_empty()}
    pub fn checker(&mut self) {for y in 0..20 {for x in 0..32 {self.maps[3][y*32+x]=if y<2{3}else if (y&1)!=(x&1){1}else{2};}}}
    pub fn top(&mut self,cancel:bool) {
        let hint=render::raw(if cancel{"gText_PickOKExit"}else{"gText_PickOKCancel"});let x=222-render::width(hint,0).unwrap();
        let w=self.win(0);w.fill(0);w.text(render::raw("gText_MysteryGift2"),2,2,2,[0,1,2]);w.text(hint,x,2,0,[0,1,2]);self.copy_window(0,false);self.put_window(0);
    }
    pub fn clear_ui(&mut self) {
        for id in std::mem::take(&mut self.ui_ids) {if self.windows[id].is_some(){self.border(id,true,true);self.clear_window_map(id);self.windows[id]=None;}}
        if self.ui_message {self.border(1,true,false);self.clear_window_map(1);self.ui_message=false;}
        self.map_copy(0);
    }
    pub fn message(&mut self,text:&[u8],width:usize,special:bool) {
        let id=if special {7}else{1};
        if special {if self.windows[id].is_none(){self.add(id,Template::new(0,1,15,width/8,4,15,0xe5));self.ui_ids.push(id);}}
        else {self.ui_message=true;}
        let w=self.win(id);w.fill(0x11);w.text(text,0,2,2,[1,2,3]);self.border(id,false,false);self.put_window(id);self.copy_window(id,true);
    }
    pub fn list(&mut self,labels:&[&str],cursor:usize,options:bool,yesno:Option<bool>) {
        let id=6;let encoded:Vec<_>=labels.iter().map(|s|literal(s).unwrap()).collect();
        let t=if let Some(discard)=yesno {Template::new(0,23,if discard{15}else{9},6,4,14,0x155)}
        else if options {let (y,h)=match labels.len(){4=>(12,7),3=>(14,5),_=>(15,4)};Template::new(0,22,y,7,h,14,0x155)}
        else {let width=encoded.iter().map(|s|render::width(s,2).unwrap()).max().unwrap_or(0);let tiles=((((width+9)/8)+2)&!1) as usize;Template::new(0,(30-tiles)/2,5,tiles,5,14,0x155)};
        if self.windows[id].is_none(){self.add(id,t);self.ui_ids.push(id);}
        let spacing=if yesno.is_some()||options&&labels.len()==2{16}else{14};
        let w=self.win(id);w.fill(0x11);
        for (i,s) in encoded.iter().enumerate(){w.text(s,8,(i*spacing) as i32,2,[1,2,3]);}
        w.text(asset!("gText_SelectorArrow2.bin"),0,(cursor*spacing) as i32,2,[1,2,3]);
        self.border(id,false,true);self.put_window(id);self.copy_window(id,true);
    }
    pub fn hide_list(&mut self) {if self.windows[6].is_some(){self.border(6,true,true);self.clear_window_map(6);self.map_copy(0);}}
    pub fn refresh(&mut self,phase:Phase,cursor:usize,news:bool,labels:&[&str],notice:&str,peer:&str,source_is_friend:bool,elapsed:u16) {
        match phase {
            Phase::Top=>self.list(&["WONDER CARDS","WONDER NEWS","EXIT"],cursor,false,None),
            Phase::Source=>{self.message(render::raw(if news{"gText_WhereShouldNewsBeAccessed"}else{"gText_WhereShouldCardBeAccessed"}),224,false);self.list(&["WIRELESS COMMUNICATION","FRIEND","CANCEL"],cursor,false,None);}
            Phase::Carrier=>{self.message(&literal("Select a WONDER CARD.").unwrap(),224,false);self.list(&["AURORATICKET","MYSTICTICKET","CANCEL"],cursor,false,None);}
            Phase::NoGift=>self.message(&render::notice_bytes(notice,peer),224,false),
            Phase::WirelessReceiveWait=>self.message(&render::notice_bytes("gText_Communicating",""),224,false),
            Phase::Sending=>self.message(&render::notice_bytes(if news{"gText_SendingWonderNews"}else{"gText_SendingWonderCard"},""),224,false),
            Phase::SendSuccess=>self.message(&render::notice_bytes(if news{"gText_WonderNewsSentTo"}else{"gText_WonderCardSentTo"},peer),224,false),
            Phase::CardOptions=>{self.message(render::raw(if news{"gText_WhatToDoWithNews"}else{"gText_WhatToDoWithCards"}),152,true);self.list(labels,cursor,true,None);}
            Phase::ReplaceConfirm|Phase::UnreceivedReplaceConfirm|Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm=>{
                let symbol=match phase{Phase::ReplaceConfirm=>"gText_ThrowAwayWonderCard",Phase::UnreceivedReplaceConfirm=>"gText_HaventReceivedCardsGift",Phase::DiscardConfirm=>"gText_IfThrowAwayCardEventWontHappen",_=>"gText_HaventReceivedGiftOkayToDiscard"};
                let discard=matches!(phase,Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm);self.message(render::raw(symbol),if discard{160}else{224},true);self.list(&["YES","NO"],cursor,false,Some(discard));
            }
            Phase::ReceiveSuccess=>{
                if elapsed<=120 {let text=literal("Communication completed.").unwrap();self.message(&text,224,false);}
                else if news {self.message(&render::notice_bytes(if source_is_friend{"gText_WonderNewsReceivedFrom"}else{"gText_WonderNewsReceived"},peer),224,false);}
                else if source_is_friend {self.message(&render::notice_bytes("gText_WonderCardReceivedFrom",peer),224,false);}
                else {self.message(render::raw("gText_WonderCardReceived"),224,false);}
            },
            Phase::Saving=>self.message(render::raw("gText_DataWillBeSaved"),224,false),
            Phase::SaveResult=>self.message(render::raw("gText_SaveCompletedPressA"),224,false),
            Phase::Error=>self.message(render::raw("gText_CommunicationError"),224,false),
            _=>(),
        }
    }
    pub fn init_gift(&mut self,news:bool) {self.gift_loaded=true;self.gift_state=0;self.news=news;self.exiting=false;self.scroll_offset=0;self.scroll_pixels=0;self.scrolling=false;self.scroll_end=0;}
    pub fn enter(&mut self,gift:&MysteryGiftSave876)->bool {
        let state=self.gift_state;
        if self.news {return self.enter_news(gift);}
        match state {
            0=>self.pal.begin(0,16),
            1=>if self.pal.update()!=0{return false;},
            2=>{for bg in 0..3 {self.fill_map(bg,0,0,30,20,0);self.map_copy(bg);}let (tiles,_,_)=render::graphics(gift.card().background() as usize,false);self.tiles(2,8,tiles);
                self.add(3,Template::new(1,1,1,25,4,15,0x29c));self.add(4,Template::new(1,1,6,28,8,15,0x1bc));self.add(5,Template::new(1,1,14,28,5,15,0x130));}
            3=>{if self.busy(){return false;}self.pal.disabled=true;let (_,map,pal)=render::graphics(gift.card().background() as usize,false);self.pal.load(16,pal);self.asset_map(2,map,0,20);self.map_copy(2);}
            4=>(), // BufferCardText owns a copy; immutable received bank supplies it.
            5=>self.draw_card(gift),
            6=>self.load_icon_palettes(),
            7=>{self.bg[1]=true;self.bg[2]=true;self.pal.disabled=false;self.create_card_sprites(gift);self.pal.begin(16,0);self.pal.update();}
            _=>{if self.pal.update()!=0{return false;}self.gift_state=0;return true;}
        }
        self.gift_state+=1;false
    }
    fn asset_map(&mut self,bg:usize,map:&[u8],start:usize,height:usize) {
        for y in start..start+height {for x in 0..30 {let i=(y*30+x)*2;let v=map.get(i..i+2).map(|r|u16::from_le_bytes([r[0],r[1]])).unwrap_or(0);self.maps[bg][y*32+x]=((v&1023)+8)|(v&0xc00)|0x1000;}}
    }
    fn draw_card(&mut self,gift:&MysteryGiftSave876) {
        let card=gift.card();for id in [3,4,5] {self.put_window(id);self.win(id).fill(0);}
        let title=render::field(card.title());let subtitle=render::field(card.subtitle());let x=(160-render::width(&subtitle,3).unwrap()).max(0);
        let w=self.win(3);w.text(&title,0,1,3,[0,1,2]);w.text(&subtitle,x,17,3,[0,1,2]);
        if card.id_number()!=0 {w.text(&literal(&card.id_number().min(999999).to_string()).unwrap(),166,17,2,[0,1,2]);}
        for line in 0..4 {self.win(4).text(&render::field(card.body(line).unwrap()),0,2+16*line as i32,3,[0,2,3]);}
        let offset=if card.card_type()==1{4}else{7};self.win(5).text(&render::field(card.footer(0).unwrap()),0,offset,3,[0,2,3]);
        if card.card_type()==0 {self.win(5).text(&render::field(card.footer(1).unwrap()),0,offset+16,3,[0,2,3]);}
        else if card.card_type()==2 {self.stat_footer(gift,offset+16);}
        for id in [3,4,5] {self.copy_window(id,true);}self.map_copy(1);
    }
    fn stat_footer(&mut self,gift:&MysteryGiftSave876,y:i32) {
        let raw=gift.card().footer(1).unwrap();let mut at=0;let mut x=0;
        while at<40&&raw[at]!=255 {let start=at;while at<40&&raw[at]!=0xf7&&raw[at]!=255 {at+=1;}let text=render::field(&raw[start..at]);self.win(5).text(&text,x,y,3,[0,2,3]);
            if at<40&&raw[at]==0xf7 {if raw.len()-at<3{return;}let id=raw[at+1] as usize;let advance=raw[at+2];at+=3;if id<3 {x+=render::width(&text,3).unwrap();let v=u16::from_le_bytes(gift.0[0x314+2*id..0x316+2*id].try_into().unwrap()).min(999);let text=literal(&format!("{v:03}")).unwrap();self.win(5).text(&text,x,y,2,[0,2,3]);x+=render::width(&text,3).unwrap()+i32::from(advance);}}
        }
    }
    fn load_icon_palettes(&mut self) {self.pal.load(256,asset!("icon-palette-0.gbapal"));}
    fn icon(&mut self,species:u16,x:i32,y:i32) {
        if species==0{return;}
        let dex=firered_data::Pokedex::shared();let pixels=dex.native_species_name(species).and_then(|name|firered_data::IconDb::shared().icon_frame_for(name,0,0,false));
        let mut indices=vec![0u8;1024];let mut colors=vec![0u16];
        if let Some(raw)=pixels {
            for i in 0..1024 {let p=&raw[i*4..i*4+4];if p[3]!=0 {let c=(u16::from(p[0])>>3)|((u16::from(p[1])>>3)<<5)|((u16::from(p[2])>>3)<<10);let q=colors.iter().position(|v|*v==c).unwrap_or_else(||{colors.push(c);colors.len()-1});indices[i]=q as u8;}}
        } else {let raw=asset!("question-mark.4bpp");for y in 0..32 {for x in 0..32 {let p=((y/8)*4+x/8)*32+(y%8)*4+x%8/2;indices[y*32+x]=(raw[p]>>((x&1)*4))&15;}}colors=asset!("icon-palette-0.gbapal").chunks_exact(2).map(|c|u16::from_le_bytes([c[0],c[1]])).collect();}
        let slot=16+self.sprites.len();assert!(slot<32&&colors.len()<=16);let raw:Vec<_>=colors.iter().flat_map(|c|c.to_le_bytes()).collect();self.pal.load(slot*16,&raw);self.sprites.push(Sprite{x,y,w:32,h:32,pixels:indices,pal:slot,priority:2});
    }
    fn create_card_sprites(&mut self,gift:&MysteryGiftSave876) {
        let species=u16::from_le_bytes(gift.0[0x31a..0x31c].try_into().unwrap());
        self.icon(species,204,4);
        let card=gift.card();
        if card.card_type()==1&&card.max_stamps()>0 {
            for i in 0..usize::from(card.max_stamps()).min(7) {
                if let Some((sp,_))=gift.stamp_slot(i) {self.icon(sp,200-32*i as i32,120);}
            }
        }
    }
    fn enter_news(&mut self,gift:&MysteryGiftSave876)->bool {
        let source=&gift.0[4..0x1c0];let bg=if source[3]<8{source[3] as usize}else{0};
        match self.gift_state {
            0=>self.pal.begin(0,16),
            1=>{if self.pal.update()!=0{return false;}self.bg_y=[0;4];self.win0=true;}
            2=>{for bg in 0..4 {self.fill_map(bg,0,0,30,20,0);self.map_copy(bg);}let (tiles,_,_)=render::graphics(bg,true);self.tiles(3,8,tiles);self.add(3,Template::new(0,1,0,28,3,15,0));self.add(4,Template::new(2,1,3,28,20,15,0));}
            3=>{if self.busy(){return false;}self.pal.disabled=true;let (_,map,pal)=render::graphics(bg,true);self.pal.load(16,pal);self.asset_map(1,map,0,3);self.asset_map(3,map,3,23);self.map_copy(1);self.map_copy(3);}
            4=>{self.scroll_end=(8..10).filter(|i|source[44+i*40]!=255).count() as u16;}
            5=>{for id in [3,4] {self.put_window(id);self.win(id).fill(0);}let title=render::field(&source[4..44]);let x=(224-render::width(&title,3).unwrap()).max(0)/2;self.win(3).text(&title,x,6,3,[0,1,2]);for i in 0..10 {self.win(4).text(&render::field(&source[44+i*40..84+i*40]),0,2+i as i32*16,3,[0,2,3]);}for id in [3,4] {self.copy_window(id,true);}self.map_copy(0);self.map_copy(2);}
            6=>{self.bg[1]=true;self.bg[2]=true;self.bg[3]=true;self.pal.disabled=false;self.news_arrows=true;self.pal.begin(16,0);self.pal.update();}
            _=>{if self.pal.update()!=0{return false;}self.gift_state=0;return true;}
        }
        self.gift_state+=1;false
    }
    pub fn exit(&mut self,cancel:bool)->bool {
        match self.gift_state {
            0=>self.pal.begin(0,16),
            1=>{if self.pal.update()!=0{return false;}if self.news{self.bg_y[2]=0;self.win0=false;}}
            2=>{for bg in 0..if self.news{4}else{3} {self.fill_map(bg,0,0,30,if self.news&&bg>1{24}else{20},0);self.map_copy(bg);}}
            3=>{self.bg[1]=false;self.bg[2]=false;for id in if self.news{vec![4,3]}else{vec![5,4,3]} {self.windows[id]=None;}}
            4=>{self.sprites.clear();self.news_arrows=false;if self.news {self.bg_y[2]=0;self.bg_y[3]=0;}}
            5=>self.top(cancel),
            6=>{self.map_copy(0);if self.news{self.checker();self.map_copy(3);}self.pal.begin(16,0);}
            _=>{if self.pal.update()!=0{return false;}self.gift_state=0;self.gift_loaded=false;self.exiting=false;return true;}
        }
        self.gift_state+=1;false
    }
    pub fn scroll(&mut self,up:bool,down:bool)->bool {
        if self.scrolling {self.scroll_pixels=if self.scroll_down{self.scroll_pixels+2}else{self.scroll_pixels-2};self.bg_y[2]=self.scroll_pixels;self.bg_y[3]=self.scroll_pixels;
            if self.scroll_pixels%16==0 {if self.scroll_down{self.scroll_offset+=1;}else{self.scroll_offset-=1;}self.scrolling=false;}return true;
        }
        if down&&self.scroll_offset<self.scroll_end {self.scrolling=true;self.scroll_down=true;return true;}
        if up&&self.scroll_offset>0 {self.scrolling=true;self.scroll_down=false;return true;}
        false
    }
    pub fn card_window_count(&self)->usize {if !self.gift_loaded{0}else{[3,4,5].iter().filter(|&&id|self.windows[id].is_some()).count()}}
    pub fn card_sprite_count(&self)->usize {self.sprites.len()}
    pub fn window_hashes(&self)->(u64,u64) {
        let mut cpu=0xcbf29ce484222325u64;let mut vram=cpu;
        if self.gift_loaded {for id in [3,4,5] {if let Some(w)=&self.windows[id] {let dest=CHAR[w.t.bg]+w.t.base*32;let pixels=w.pixels.read().unwrap();for (&a,&b) in pixels.iter().zip(&self.vram[dest..dest+pixels.len()]) {cpu=(cpu^u64::from(a)).wrapping_mul(0x100000001b3);vram=(vram^u64::from(b)).wrapping_mul(0x100000001b3);}}}}
        (cpu,vram)
    }
    fn bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<usize> {
        if !self.display_bg[bg]||self.display_win0&&bg==2&&!(26..152).contains(&y){return None;}
        let yy=(y+usize::from(self.display_y[bg]))&255;let index=(yy/8)*32+x/8;let at=MAP[bg]+index*2;let entry=u16::from_le_bytes([self.vram[at],self.vram[at+1]]);
        let sx=if entry&0x400!=0{7-(x&7)}else{x&7};let sy=if entry&0x800!=0{7-(yy&7)}else{yy&7};let at=CHAR[bg]+usize::from(entry&1023)*32+sy*4+sx/2;
        let q=(self.vram[at]>>((sx&1)*4))&15;if q==0{None}else{Some(usize::from(entry>>12)*16+usize::from(q))}
    }
    fn sprite_pixel(&self,x:usize,y:usize,priority:u8)->Option<usize> {
        for s in &self.oam {if s.priority==priority&&x as i32>=s.x&&y as i32>=s.y {let xx=(x as i32-s.x) as usize;let yy=(y as i32-s.y) as usize;if xx<s.w&&yy<s.h {let q=s.pixels[yy*s.w+xx];if q!=0 {return Some(s.pal*16+usize::from(q));}}}}
        None
    }
    pub fn draw(&self,fb:&mut FrameBuffer) {
        let rgba=|v:u16|{let c=|s:u8|{let q=((v>>s)&31u16) as u8;(q<<3)|(q>>2)};Rgba::new(c(0),c(5),c(10),255)};
        for y in 0..160 {for x in 0..240 {let mut color=0;for bg in [3,2,1,0] {if let Some(c)=self.bg_pixel(bg,x,y){color=c;}if let Some(c)=self.sprite_pixel(x,y,bg as u8){color=c;}}fb.set_pixel(x as u32,y as u32,rgba(self.pal.hardware[color]));}}
    }
    pub fn cleanup(&mut self) {self.windows.iter_mut().for_each(|w|*w=None);self.dma.clear();self.sprites.clear();self.oam.clear();self.bg=[false;4];self.display_bg=[false;4];self.vblank_enabled=false;}
}

#[cfg(test)]
mod dma_allocation_tests {
    use super::*;
    #[test]
    fn queued_window_copy_reads_same_allocation_at_transfer_after_cpu_edits() {
        let mut video=Video::new();video.add(6,Template::new(0,1,1,1,1,15,0x155));
        video.win(6).fill(0x11);video.copy_window(6,false);
        video.win(6).fill(0x22); // RequestDma3Copy stores a source pointer.
        video.vblank();assert_eq!(&video.vram[0xaaa0..0xaac0],&[0x22;32]);
    }
    #[test]
    fn queued_source_keeps_allocation_when_window_id_is_removed_and_reused() {
        let mut video=Video::new();video.add(6,Template::new(0,1,1,1,1,15,0x155));
        video.win(6).fill(0x33);video.copy_window(6,false);
        video.windows[6]=None;video.add(6,Template::new(0,1,1,1,1,15,0x155));video.win(6).fill(0x44);
        video.vblank();assert_eq!(&video.vram[0xaaa0..0xaac0],&[0x33;32]);
    }
}
