//! Teachy demonstrations extend the native bag surfaces with the original
//! context windows, registered marker and individual palette-bank fades.
use super::*;
use crate::teachy_demo::Menu;
use firered_data::{LatinFont,TextWindow};

macro_rules! tvasset {($name:literal)=>{include_bytes!(concat!("../../../assets/teachy_tv_native/",$name))};}
pub(super) const STD_FRAME:&[u8]=tvasset!("standard_frame.4bpp");
pub(super) const STD_FRAME_PAL:&[u8]=tvasset!("standard_frame.gbapal");
pub(super) const USER_FRAMES:[&[u8];10]=[tvasset!("userframe_0.4bpp"),tvasset!("userframe_1.4bpp"),tvasset!("userframe_2.4bpp"),tvasset!("userframe_3.4bpp"),tvasset!("userframe_4.4bpp"),tvasset!("userframe_5.4bpp"),tvasset!("userframe_6.4bpp"),tvasset!("userframe_7.4bpp"),tvasset!("userframe_8.4bpp"),tvasset!("userframe_9.4bpp")];
pub(super) const USER_PALS:[&[u8];10]=[tvasset!("userframe_0.gbapal"),tvasset!("userframe_1.gbapal"),tvasset!("userframe_2.gbapal"),tvasset!("userframe_3.gbapal"),tvasset!("userframe_4.gbapal"),tvasset!("userframe_5.gbapal"),tvasset!("userframe_6.gbapal"),tvasset!("userframe_7.gbapal"),tvasset!("userframe_8.gbapal"),tvasset!("userframe_9.gbapal")];
const MALE:&[u8]=tvasset!("male.shades");
const MALE_WIDTHS:&[u8]=tvasset!("male.widths");
const DOWN_ARROW:&[u8]=tvasset!("down_arrows.shades");

pub(crate) struct VoiceView<'a> {
    pub lines:&'a [String],pub reveal:usize,pub scroll_pixels:u8,
    /// Window-relative x/y, before any arrow animation's native bitmap offset.
    pub arrow:Option<(i32,i32)>,pub phase:usize,
}
pub(crate) struct TeachyBagOverlay<'a> {
    pub context:Option<(Menu,u8)>,pub registered_item:u16,pub desc_shade:bool,
    pub palette_coefficients:[u8;32],pub window_frame:u8,pub text:Option<VoiceView<'a>>,
}

pub(crate) fn draw(fb:&mut FrameBuffer,view:&BagView<'_>,sprites:&BagSprites,_items:&firered_data::ItemDb,overlay:&TeachyBagOverlay<'_>) {
    let fades=&overlay.palette_coefficients;
    let shade=overlay.desc_shade;
    match view.screen {
        BagScreen::Main=>draw_bg_with_fades(fb,view,BAG_TILES,BAG_MAP,false,Some(fades),Some(shade)),
        BagScreen::TmCase=>draw_bg_with_fades(fb,view,TM_TILES,TM_BACK_MAP,false,Some(fades),Some(shade)),
        BagScreen::BerryPouch=>draw_bg_with_fades(fb,view,POUCH_TILES,POUCH_MAP,false,Some(fades),None),
    }
    match view.screen {
        BagScreen::Main=>draw_obj(fb,if view.female{BAG_FEMALE}else{BAG_MALE},BAG_OBJ_PAL,64,
            sprites.bag_frame as usize*2048,(40,68+i32::from(sprites.bag_y2)),sprites.wobble.matrix(),fades[16]),
        BagScreen::BerryPouch=>draw_obj(fb,POUCH_OBJ,POUCH_OBJ_PAL,64,0,(40,76),sprites.wobble.matrix(),fades[16]),
        BagScreen::TmCase=>{
            let ty=tm_info(sprites.disc_item).map_or(0,|t|t.2);
            const OFFSETS:[usize;18]=[0,9,8,12,6,5,11,10,14,0,1,2,3,4,13,7,16,15];let offset=OFFSETS[ty as usize];
            let pal=if offset==16{DISC_PAL2}else{&DISC_PAL1[offset*32..offset*32+32]};
            draw_obj(fb,DISC_TILES,pal,32,if sprites.disc_item>=339{512}else{0},
                (i32::from(sprites.disc_x),i32::from(sprites.disc_y+sprites.disc_y2)),(256,0,0,256),fades[16]);
            draw_bg_with_fades(fb,view,TM_TILES,TM_CASE_MAP,true,Some(fades),None);
        }
    }
    if sprites.item_visible&&view.screen!=BagScreen::TmCase {draw_item(fb,sprites.item,if view.screen==BagScreen::Main{140}else{147},fades[18]);}
    if view.pocket_switch_revealed_rows.is_none(){draw_windows_with_fades(fb,view,Some(fades),overlay.registered_item);}
    // Both native Teachy fade programs select all sixteen OBJ banks. Their
    // coefficients stay equal even while BG10 alone is restored in TM state10.
    draw_arrows(fb,view,sprites);
    if let Some((menu,cursor))=overlay.context {context(fb,view,menu,cursor,overlay.window_frame,fades);}
    if let Some(voice)=&overlay.text {voice_box(fb,voice,fades[11]);}
    if view.screen==BagScreen::Main {
        let top=i32::from(view.win0_v>>8);let end=i32::from(view.win0_v&255);
        for y in 0..160 {if if top<=end{y>=top&&y<end}else{y>=top||y<end}{for x in 0..240{put(fb,x,y,Rgba::BLACK);}}}
    }
}
fn native(text:&str)->Vec<u8> {let mut b:Vec<u8>=text.chars().filter_map(|c|LatinFont::code_char(c).map(|c|c as u8)).collect();b.push(255);b}
pub(super) fn box_frame(fb:&mut FrameBuffer,bounds:(i32,i32,i32,i32),tiles:&[u8],palette:&[u8],fade:u8) {
    let(l,t,w,h)=bounds;
    for ty in -1..=h/8 {for tx in -1..=w/8 {
        if ty>=0&&ty<h/8&&tx>=0&&tx<w/8{continue;}
        let tile=match(ty,tx){(-1,-1)=>0,(-1,x)if x==w/8=>2,(-1,_)=>1,(y,-1)if y==h/8=>6,(y,x)if y==h/8&&x==w/8=>8,(y,_)if y==h/8=>7,(_,-1)=>3,_=>5};
        for y in 0..8 {for x in 0..8 {let n=tile_pixel(tiles,tile*32,1,x,y);if n!=0{put(fb,l+tx*8+x as i32,t+ty*8+y as i32,font_rgb(word(palette,n as usize),fade));}}}
    }}
}
fn paint(w:&mut TextWindow,text:&[u8],x:i32,y:i32,colors:[u8;3]) {
    let(mut px,mut py)=(x,y);
    for &b in text {match b {255=>break,254=>{px=x;py+=14;},_=>{
        let c=u16::from(b);let width=LatinFont::width(c);
        for gy in 0..14 {for gx in 0..width {
            let n=match LatinFont::shade(c,gx,gy){1=>colors[1],2=>colors[2],_=>colors[0]};
            // Original GLYPH_COPY explicitly skips zero nibbles. A transparent
            // printer background retains the window's existing white fill.
            if n!=0 {w.set(px+gx as i32,py+gy as i32,n);}
        }}
        px+=width as i32;
    }}}
}
fn context(fb:&mut FrameBuffer,view:&BagView<'_>,menu:Menu,cursor:u8,user_frame:u8,fades:&[u8;32]) {
    let labels:&[&str]=match menu{Menu::UseCancel=>&["USE","CANCEL"],Menu::OpenCancel=>&["OPEN","CANCEL"],Menu::Register=>&["USE","REGISTER","CANCEL"]};
    let top=152-labels.len()as i32*16;let bounds=(176,top,56,labels.len()as i32*16);
    let mut w=TextWindow::new(56,labels.len()*16,1);
    for(i,label)in labels.iter().enumerate(){paint(&mut w,&native(label),10,2+i as i32*16,[1,2,3]);}
    paint(&mut w,&[239,255],0,2+i32::from(cursor.min(labels.len()as u8-1))*16,[1,2,3]);
    let f=usize::from(user_frame.min(9));box_frame(fb,bounds,USER_FRAMES[f],USER_PALS[f],fades[14]);
    for y in 0..w.height(){for x in 0..w.width(){let n=w.at(x,y);if n!=0{put(fb,176+x as i32,top+y as i32,font_rgb(word(BAG_TEXT_PAL,n as usize),fades[15]));}}}
    let mut selected=Vec::new();append(&mut selected,name(view.selected_item));append(&mut selected,&native(" is"));selected.push(254);append(&mut selected,&native("selected."));selected.push(255);
    let mut s=TextWindow::new(112,32,1);paint(&mut s,&selected,0,2,[0,2,3]);
    box_frame(fb,(48,120,112,32),STD_FRAME,STD_FRAME_PAL,fades[12]);
    for y in 0..32 {for x in 0..112 {
        let n=s.at(x,y);
        if n!=0 {put(fb,48+x as i32,120+y as i32,font_rgb(word(STD_FRAME_PAL,n as usize),fades[12]));}
        else {let sx=48+x;let sy=120+y;let e=word(BAG_MAP,sy/8*32+sx/8);let px=if e&1024!=0{7-sx%8}else{sx%8};let py=if e&2048!=0{7-sy%8}else{sy%8};let index=tile_pixel(BAG_TILES,(e&1023)as usize*32,1,px,py);
            put(fb,sx as i32,sy as i32,rgb(word(bg_palette(BagScreen::Main,view.female,2),index as usize),fades[2]));}
    }}
}
fn voice_box(fb:&mut FrameBuffer,voice:&VoiceView<'_>,fade:u8) {
    let mut window=TextWindow::new(208,32,1);let mut remain=voice.reveal;
    for(i,line)in voice.lines.iter().enumerate(){let mut x=0;let y=1+i as i32*15-i32::from(voice.scroll_pixels);
        for ch in line.chars().take(remain){if let Some(c)=LatinFont::code_char(ch){let w=MALE_WIDTHS.get(c as usize).copied().unwrap_or(6)as usize;
            window.put_glyph(x,y,w,14,2,1,3,|gx,gy|MALE.get(c as usize*256+gy*16+gx).copied().unwrap_or(0));x+=w as i32;}}
        remain=remain.saturating_sub(line.chars().count());
    }
    if let Some((x,y))=voice.arrow {for py in 0..12 {for px in 0..10 {
        let n=DOWN_ARROW[py*128+[0,16,32,16][voice.phase&3]+px];
        if n!=0 {window.set(x+px as i32,y+py as i32,n);}
    }}}
    for y in 0..32 {for x in 0..208 {put(fb,16+x as i32,120+y as i32,font_rgb(word(MESSAGE_PAL,window.at(x,y)as usize),fade));}}
    for col in -2..28 {let tile=match col{-2=>0,-1=>1,26=>3,27=>4,_=>2};draw_border_tile(fb,tile,16+col*8,112,false,fade);draw_border_tile(fb,tile,16+col*8,152,true,fade);}
    for(row,tiles,flip)in[(0,[5,6,8,9],false),(1,[10,11,12,13],false),(2,[10,11,12,13],true),(3,[5,6,8,9],true)] {
        for(col,tile)in[-2,-1,26,27].into_iter().zip(tiles){draw_border_tile(fb,tile,16+col*8,120+row*8,flip,fade);}
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-teachy-tv/tests/bag_graphics.rs"]
mod tests;
