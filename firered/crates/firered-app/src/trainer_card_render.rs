//! Original local FRLG Trainer Card layers. All clocks and commits belong to caller.
use dotzuki_engine::render::{FrameBuffer,Rgba};
use crate::trainer_card_data::CardData;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Side { Front, Back }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Bg3Content {
    Empty,
    Front { portrait:bool, stars_badges:bool },
    Back,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct TextVisual {
    pub side:Side,
    /// The committed PrintTimeOnCard values, independently live-refreshed by caller.
    pub hours:u16,
    pub minutes:u16,
    pub colon_visible:bool,
}
#[derive(Clone,Copy,Debug)]
pub(crate) struct VisualState<'a> {
    pub card:&'a CardData,
    pub bg_visible:[bool;4],
    /// BG0's committed tilemap; can change one callback before onBack/text.
    pub body:Option<Side>,
    /// BG2's committed screen-background tilemap.
    pub background:bool,
    pub bg3:Bg3Content,
    /// Window1 VRAM commit. CPU text-printer substates remain private to controller.
    pub text:Option<TextVisual>,
    /// VBlank-displayed BG0VOFS values (not the uncommitted working buffer).
    pub scanline_offsets:&'a[u16;160],
    /// WIN0V top,bottom; WIN0H is the original fixed0..240.
    pub win0_v:[u16;2],
    /// Hardware brightness decrease applies to BG0 only, within WIN0.
    pub bldy:u8,
    /// Original RGB555 palette fade applies before BG0's hardware BLDY.
    pub palette_fade:u8,
}

const TILES:&[u8]=include_bytes!("../../../assets/trainer_card_original/tiles.4bpp");
const BADGES:&[u8]=include_bytes!("../../../assets/trainer_card_original/badges.4bpp");
const STICKERS:&[u8]=include_bytes!("../../../assets/trainer_card_original/stickers.4bpp");
const FRONT:&[u8]=include_bytes!("../../../assets/trainer_card_original/front.bin");
const BACK:&[u8]=include_bytes!("../../../assets/trainer_card_original/back.bin");
const BACKGROUND:&[u8]=include_bytes!("../../../assets/trainer_card_original/bg.bin");
const CARD_PALS:[&[u8];5]=[
    include_bytes!("../../../assets/trainer_card_original/blue.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/green.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/bronze.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/silver.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/gold.gbapal"),
];
const FEMALE_PAL:&[u8]=include_bytes!("../../../assets/trainer_card_original/female_bg.gbapal");
const BADGE_PAL:&[u8]=include_bytes!("../../../assets/trainer_card_original/badges.gbapal");
const STAR_PAL:&[u8]=include_bytes!("../../../assets/trainer_card_original/star.gbapal");
const TEXT_PAL:&[u8]=include_bytes!("../../../assets/trainer_card_original/text.gbapal");
const STICKER_PALS:[&[u8];4]=[
    include_bytes!("../../../assets/trainer_card_original/stickers1.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/stickers2.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/stickers3.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/stickers4.gbapal"),
];
const PORTRAITS:[&[u8];2]=[
    include_bytes!("../../../assets/trainer_card_original/red.4bpp"),
    include_bytes!("../../../assets/trainer_card_original/leaf.4bpp"),
];
const PORTRAIT_PALS:[&[u8];2]=[
    include_bytes!("../../../assets/trainer_card_original/red.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/leaf.gbapal"),
];
const ICON_PALS:[&[u8];3]=[
    include_bytes!("../../../assets/trainer_card_original/icons0.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/icons1.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/icons2.gbapal"),
];
const ICONS:&[u8]=include_bytes!("../../../assets/trainer_card_original/mon_icons.4bpp");
const ICON_OFFSETS:&[u8]=include_bytes!("../../../assets/trainer_card_original/mon_icon_offsets.u32");
const ICON_PALETTES:&[u8]=include_bytes!("../../../assets/trainer_card_original/mon_icon_palettes.u8");
fn word(bytes:&[u8],n:usize)->u16 {u16::from_le_bytes([bytes[n*2],bytes[n*2+1]])}
fn channels(c:u16)->[u16;3] {[c&31,(c>>5)&31,(c>>10)&31]}
fn pack(c:[u16;3])->u16 {c[0]|(c[1]<<5)|(c[2]<<10)}
fn expand(c:u16)->Rgba {let p=channels(c).map(|v|((v<<3)|(v>>2))as u8);Rgba::new(p[0],p[1],p[2],255)}
fn fade(c:u16,k:u8)->u16 {pack(channels(c).map(|v|(i32::from(v)+((-i32::from(v)*i32::from(k.min(16)))>>4))as u16))}
fn darken(c:u16,k:u8)->u16 {pack(channels(c).map(|v|v-((v*u16::from(k.min(16)))>>4)))}
fn tint(c:u16,which:u8)->u16 {
    if which==0||which>3{return c;}
    let [r,g,b]=channels(c);let gray=(u32::from(r)*76+u32::from(g)*151+u32::from(b)*29)>>8;
    let tones=match which {1=>[0u32;3],2=>[500,330,310],_=>[307,256,240]};
    pack(tones.map(|t|((t*gray)>>8).min(31)as u16))
}
fn palettes(card:&CardData,k:u8)->[u16;256] {
    let mut p=[0u16;256];let mut copy=|base:usize,bytes:&[u8]|{for i in 0..bytes.len()/2 {p[base+i]=word(bytes,i);}};
    copy(0,CARD_PALS[usize::from(card.stars.min(4))]);
    if card.female {copy(16,FEMALE_PAL);}
    copy(48,BADGE_PAL);copy(64,STAR_PAL);
    for(i,pal)in ICON_PALS.iter().enumerate(){copy((5+i)*16,pal);}
    copy(8*16,PORTRAIT_PALS[usize::from(card.female)]);
    for(i,pal)in STICKER_PALS.iter().enumerate(){copy((11+i)*16,pal);}
    copy(15*16,TEXT_PAL);
    for c in &mut p[5*16..8*16] {*c=tint(*c,card.mon_icon_tint);}
    for c in &mut p {*c=fade(*c,k);}
    p
}
fn tile(tiles:&[u8],id:usize,x:usize,y:usize)->u8 {let n=id*32+y*4+x/2;tiles.get(n).copied().map_or(0,|v|(v>>(4*(x%2)))&15)}
fn map_pixel(map:&[u8],x:usize,y:usize)->u8 {
    // Original BG0 is32x64; rows20+ were zero-filled. All nonzero source cells
    // are copied from the30x20 map, with original ptr[0] padding at x30/31.
    let e=if y/8<20 {let col=(x/8).min(30);word(map,if col<30 {(y/8)*30+col}else{0})}else{0};
    let xx=if e&0x400!=0 {7-x%8}else{x%8};let yy=if e&0x800!=0 {7-y%8}else{y%8};
    let n=tile(TILES,usize::from(e&1023),xx,yy);if n==0 {0}else{((e>>12)as u8)*16+n}
}
fn layer_tile(layer:&mut[u8],tiles:&[u8],id:usize,bank:u8,x:i32,y:i32) {
    for yy in 0..8 {for xx in 0..8 {let(dx,dy)=(x+xx as i32,y+yy as i32);if !(0..240).contains(&dx)||!(0..160).contains(&dy){continue;}
        let n=tile(tiles,id,xx,yy);if n!=0 {layer[dy as usize*240+dx as usize]=bank*16+n;}
    }}
}
fn bg3(card:&CardData,content:Bg3Content)->Vec<u8> {
    let mut layer=vec![0;240*160];
    match content {
        Bg3Content::Empty=>{},
        Bg3Content::Front{portrait,stars_badges}=>{
            if portrait {
                // Window2 is72x80 at(152,40), local portrait at13,4. Preserve
                // native window clipping rather than treating the pic asOBJ.
                let art=PORTRAITS[usize::from(card.female)];
                for y in 0..64 {for x in 0..59 {let n=tile(art,(y/8)*8+x/8,x%8,y%8);if n!=0 {layer[(44+y)*240+165+x]=128+n;}}}
            }
            if stars_badges {
                for i in 0..usize::from(card.stars.min(4)) {layer_tile(&mut layer,TILES,143,4,120+i as i32*8,56);}
                for(i,won)in card.badges.iter().enumerate(){if *won {for(dy,row)in[0,16].iter().enumerate(){for dx in 0..2 {layer_tile(&mut layer,BADGES,2*i+*row+dx,3,32+i as i32*24+dx as i32*8,128+dy as i32*8);}}}}
            }
        },
        Bg3Content::Back=>{
            // Source LoadBgTiles BG3 base192: badges192, icons224, stickers320;
            // decorations141/157 and star143 still address shared card tiles.
            for(i,&sp)in card.mon_species.iter().enumerate(){if sp==0 {continue;}
                let sp=usize::from(sp);let p=if sp<ICON_PALETTES.len(){sp}else{0};let offset=ICON_OFFSETS.get(p*4..p*4+4).map(|b|u32::from_le_bytes(b.try_into().unwrap())as usize).unwrap_or(0);
                let art=&ICONS[offset..offset+512];let bank=5+ICON_PALETTES[p];
                for y in 0..4 {for x in 0..4 {layer_tile(&mut layer,art,y*4+x,bank,24+i as i32*32+x as i32*8,120+y as i32*8);}}
            }
            if card.should_draw_stickers {for(i,&sticker)in card.stickers.iter().enumerate(){if (1..=4).contains(&sticker){for y in 0..2 {for x in 0..2 {layer_tile(&mut layer,STICKERS,i*4+y*2+x,10+sticker,16+i as i32*24+x as i32*8,16+y as i32*8);}}}}}
            for(show,x,y)in[(card.has_trades(),26,9),(card.berry_crush_points!=0,21,13),(card.union_room_num!=0,27,11)] {if show {layer_tile(&mut layer,TILES,141,1,x*8,y*8);layer_tile(&mut layer,TILES,157,1,x*8,(y+1)*8);}}
        },
    }
    layer
}
#[derive(Clone,Copy)]enum Decimal {Left,Right,Zeros}
fn decimal(mut value:u32,digits:usize,mode:Decimal)->String {
    let mut power=10u32.pow((digits-1)as u32);let mut started=matches!(mode,Decimal::Zeros);let mut s=String::new();
    while power!=0 {let d=value/power;value-=power*d;if started||d!=0||power==1 {started=true;s.push(if d<=9 {(b'0'+d as u8)as char}else{'?'});}else if matches!(mode,Decimal::Right){s.push(' ');}power/=10;}s
}
fn print(layer:&mut[u8],s:&str,x:i32,y:i32,fg:u8) {
    use firered_data::font::LatinFont;let mut pen=x;
    for ch in s.chars() {let Some(code)=LatinFont::code_char(ch)else{continue;};let w=LatinFont::width(code);
        for yy in 0..14 {for xx in 0..w {let(dx,dy)=(8+pen+xx as i32,8+y+yy as i32);if !(8..224).contains(&dx)||!(8..152).contains(&dy){continue;}
            let n=match LatinFont::shade(code,xx,yy){1=>fg,2=>if fg==4 {5}else{3},_=>continue};layer[dy as usize*240+dx as usize]=240+n;
        }}pen+=w as i32;
    }
}
fn text(card:&CardData,view:Option<TextVisual>)->Vec<u8> {
    let mut layer=vec![0;240*160];let Some(v)=view else{return layer;};
    match v.side {
        Side::Front=>{
            print(&mut layer,&format!("NAME: {}",card.player_name),20,29,2);
            print(&mut layer,&format!("IDNo.{}",decimal(u32::from(card.trainer_id),5,Decimal::Zeros)),142,10,2);
            let m=format!("¥{}",decimal(card.money,6,Decimal::Left));let x=(-122-6*m.chars().count()as i32)&255;print(&mut layer,"MONEY",20,56,2);print(&mut layer,&m,x,56,2);
            if card.has_pokedex {let m=decimal(u32::from(card.caught_mons),3,Decimal::Left);let x=(-120-6*m.chars().count()as i32)&255;print(&mut layer,"POKéDEX",20,72,2);print(&mut layer,&m,x,72,2);}
            print(&mut layer,"TIME",20,88,2);print(&mut layer,&decimal(u32::from(v.hours.min(999)),3,Decimal::Right),101,88,2);
            if v.colon_visible {print(&mut layer,":",119,88,2);}
            print(&mut layer,&decimal(u32::from(v.minutes.min(59)),2,Decimal::Zeros),124,88,2);
            // Local isLink=false intentionally omits the easy-chat profile.
        },
        Side::Back=>{
            print(&mut layer,&card.player_name,138,11,2);
            if card.has_hof_result() {print(&mut layer,"HALL OF FAME DEBUT  ",10,35,2);let t=&card.hof_debut;let t=format!("{}:{}:{}",decimal(u32::from(t.hours),3,Decimal::Right),decimal(u32::from(t.minutes),2,Decimal::Zeros),decimal(u32::from(t.seconds),2,Decimal::Zeros));print(&mut layer,&t,164,35,4);}
            if card.has_link_results() {print(&mut layer,"LINK BATTLES",10,51,2);print(&mut layer,"W:",130,51,2);print(&mut layer,"L:",178,51,2);print(&mut layer,&decimal(u32::from(card.link_battle_wins),4,Decimal::Right),144,51,4);print(&mut layer,&decimal(u32::from(card.link_battle_losses),4,Decimal::Right),192,51,4);}
            if card.has_trades() {print(&mut layer,"POKéMON TRADES",10,67,2);print(&mut layer,&decimal(u32::from(card.pokemon_trades),5,Decimal::Right),186,67,4);}
            if card.berry_crush_points!=0 {print(&mut layer,"BERRY CRUSH",10,99,2);print(&mut layer,&decimal(card.berry_crush_points,5,Decimal::Right),186,99,4);}
            if card.union_room_num!=0 {print(&mut layer,"UNION TRADES & BATTLES",10,83,2);print(&mut layer,&decimal(card.union_room_num,5,Decimal::Right),186,83,4);}
        },
    }
    layer
}
fn inside(v:u16,lo:u16,hi:u16)->bool {if lo<=hi {v>=lo&&v<hi}else{v>=lo||v<hi}}
/// Pure native layer composition, including BG0-only per-scanline flip distortion.
pub(crate) fn draw(fb:&mut FrameBuffer,state:&VisualState<'_>) {
    let pal=palettes(state.card,state.palette_fade);let objects=bg3(state.card,state.bg3);let words=text(state.card,state.text);
    for y in 0..160usize {for x in 0..240usize {let mut c=pal[0];
        if state.background&&state.bg_visible[2] {let n=map_pixel(BACKGROUND,x,y);if n!=0 {c=pal[usize::from(n)];}}
        if state.bg_visible[0]&&inside(y as u16,state.win0_v[0],state.win0_v[1]) {if let Some(side)=state.body {
            // HBlank at line y writes VOFS for line y+1; line0 starts at0.
            let offset=if y==0 {0}else{state.scanline_offsets[y-1]};
            let sy=(y+usize::from(offset))&511;let n=map_pixel(if side==Side::Front {FRONT}else{BACK},x,sy);if n!=0 {c=darken(pal[usize::from(n)],state.bldy);}
        }}
        let p=y*240+x;if state.bg_visible[3]&&objects[p]!=0 {c=pal[usize::from(objects[p])];}
        if state.bg_visible[1]&&words[p]!=0 {c=pal[usize::from(words[p])];}
        fb.set_pixel(x as u32,y as u32,expand(c));
    }}
}

#[cfg(test)]
#[path="trainer_card_render_tests.rs"]
mod tests;
