//! Pure native Hall of Fame PC composition. Controller owns clocks and records.
use dotzuki_engine::render::{FrameBuffer,Rgba};
use firered_data::hall_of_fame::{HallOfFameMon,HallOfFameTeam};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum TopBar {Team {number:u16,oldest:bool},Corrupted}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) struct CrtVisual {
    /// Source WIN0 bounds: left,right,top,bottom; None disables the window.
    pub window:Option<[u16;4]>,
    pub lighten:u8,
    pub all_black:bool,
}
#[derive(Clone,Copy,Debug)]
pub(crate) struct VisualState<'a> {
    pub bg_visible:bool,
    /// BG1 is black, EVA16. EVB is0 before PC init state5, then7.
    pub border_evb:u8,
    pub team:Option<&'a HallOfFameTeam>,
    /// None is the one DrawSprites callback: every member tinted12/priority1.
    pub selected:Option<usize>,
    pub top_bar:Option<TopBar>,
    /// Independent committed record: a new team keeps the old info one callback.
    pub mon_info:Option<&'a HallOfFameMon>,
    pub corrupt_dialog:bool,
    pub crt:CrtVisual,
}

const BG_TILES:&[u8]=include_bytes!("../../../assets/hall_of_fame/bg_tiles.bin");
const BG_PAL:&[u8]=include_bytes!("../../../assets/hall_of_fame/bg_palette.bin");
const DIALOG:&[u8]=include_bytes!("../../../assets/hall_of_fame/dialog_tiles.bin");
const DIALOG_PAL:&[u8]=include_bytes!("../../../assets/hall_of_fame/dialog_palette.bin");
const EGG:&[u8]=include_bytes!("../../../assets/hall_of_fame/egg_front.bin");
const DEOXYS:&[u8]=include_bytes!("../../../assets/hall_of_fame/deoxys_front.bin");
const TOP_PAL:&[u8]=include_bytes!("../../../assets/hall_of_fame_pc/topbar.gbapal");
const KEYPAD:&[u8]=include_bytes!("../../../assets/hall_of_fame_pc/keypad.4bpp");
const FULL:[(i32,i32);6]=[(120,40),(56,40),(184,40),(120,88),(200,88),(40,88)];
const HALF:[(i32,i32);3]=[(120,64),(56,64),(184,64)];
fn rgb555(w:u16)->Rgba {
    let c=|s:u32|{let n=((w>>s)&31u16)as u8;(n<<3)|(n>>2)};
    Rgba::new(c(0),c(5),c(10),255)
}
fn rgba_palette(p:&[u8],n:usize)->Rgba {let p=&p[n*4..];Rgba::new(p[0],p[1],p[2],p[3])}
fn top_palette(n:usize)->Rgba {rgb555(u16::from_le_bytes([TOP_PAL[n*2],TOP_PAL[n*2+1]]))}
fn normalize(c:Rgba)->Rgba {
    let n=|v:u8|{let q=v>>3;(q<<3)|(q>>2)};Rgba::new(n(c.r),n(c.g),n(c.b),c.a)
}
fn put(fb:&mut FrameBuffer,x:i32,y:i32,c:Rgba) {if (0..240).contains(&x)&&(0..160).contains(&y)&&c.a!=0 {fb.set_pixel(x as u32,y as u32,c);}}
fn width(s:&str,small:bool)->i32 {
    s.chars().filter_map(firered_data::font::LatinFont::code_char).map(|c|if small {firered_data::font::SmallFont::width(c)}else{firered_data::font::LatinFont::width(c)}as i32).sum()
}
fn text(fb:&mut FrameBuffer,s:&str,x:i32,y:i32,small:bool,palette:fn(usize)->Rgba,fg:usize,shadow:usize,clip:[i32;4]) {
    use firered_data::font::{LatinFont,SmallFont};
    let mut pen=x;
    for ch in s.chars() {
        let Some(code)=LatinFont::code_char(ch)else{continue;};
        let w=if small {SmallFont::width(code)}else{LatinFont::width(code)};
        let h=if small {12}else{14};
        for yy in 0..h {for xx in 0..w {
            let(dx,dy)=(pen+xx as i32,y+yy as i32);
            if dx<clip[0]||dx>=clip[2]||dy<clip[1]||dy>=clip[3]{continue;}
            let shade=if small {SmallFont::shade(code,xx,yy)}else{LatinFont::shade(code,xx,yy)};
            let n=match shade {1=>fg,2=>shadow,_=>continue};put(fb,dx,dy,palette(n));
        }}pen+=w as i32;
    }
}
fn info_palette(n:usize)->Rgba {rgba_palette(DIALOG_PAL,n)}
/// Native SPECIES order is deliberately different from national order in Hoenn.
fn national_no(species:u16)->Option<u16> {
    firered_data::pokedex::species_numbers::native_to_national(species)
}
fn mon_info(fb:&mut FrameBuffer,m:&HallOfFameMon) {
    let dex=firered_data::Pokedex::shared();let egg=m.species==412;let name=m.nickname_text();let clip=[16,120,224,152];
    if !egg {
        let no=national_no(m.species).map(|n|format!("{n:03}")).unwrap_or_else(||"???".into());
        text(fb,&format!("No. {no}"),32,121,false,info_palette,1,2,clip);
    }
    text(fb,&name,144-width(&name,false)/if egg {2}else{1},121,false,info_palette,1,2,clip);
    if egg{return;}
    let species=m.species_name(dex).unwrap_or_default();let display=firered_data::pokedex::species_display_name(&species);
    let suffix=if matches!(species.as_str(),"NIDORAN_M"|"NIDORAN_F"){' '}else{
        match firered_data::pokedex::gender_of(&species,m.personality){firered_data::pokedex::Gender::Male=>'♂',firered_data::pokedex::Gender::Female=>'♀',_=>' '}
    };
    text(fb,&format!("/{display}{suffix}"),144,121,false,info_palette,1,2,clip);
    text(fb,&format!("Lv. {}",m.level),48,137,false,info_palette,1,2,clip);
    text(fb,&format!("IDNo.{:05}",m.ot_id as u16),112,137,false,info_palette,1,2,clip);
}
fn keypad_width(id:usize)->i32 {i32::from(firered_data::font::KEYPAD_ICON_SIZES[id].1)}
fn keypad(fb:&mut FrameBuffer,id:usize,x:i32,y:i32) {
    let(tile,w,h)=firered_data::font::KEYPAD_ICON_SIZES[id];
    // Original DrawKeypadIcon treats native tiles as a128pixel-wide bitmap
    // starting at tileOffset*32, rather than using a raster-atlas icon crop.
    for yy in 0..usize::from(h) {for xx in 0..usize::from(w) {
        let b=KEYPAD[tile*32+yy*64+xx/2];let n=usize::from((b>>((xx%2)*4))&15);
        if n!=0&&(y+yy as i32)<16 {put(fb,x+xx as i32,y+yy as i32,top_palette(n));}
    }}
}
fn top_bar(fb:&mut FrameBuffer,bar:TopBar) {
    for y in 0..16 {for x in 0..240 {put(fb,x,y,top_palette(15));}}
    let hint:Vec<Option<&str>>=match bar {
        TopBar::Corrupted=>vec![None,Some("EXIT")],
        TopBar::Team{oldest:true,..}=>vec![None,Some("PICK "),None,None,Some("CANCEL")],
        TopBar::Team{oldest:false,..}=>vec![None,Some("PICK "),None,Some("NEXT "),None,Some("CANCEL")],
    };
    let ids:Vec<usize>=match bar {TopBar::Corrupted=>vec![0],_=>vec![10,0,1]};
    let mut icon=0;let hint_width=hint.iter().map(|token|if let Some(s)=token {width(s,true)}else{let w=keypad_width(ids[icon]);icon+=1;w}).sum::<i32>();
    // Native AddTextPrinterParameterized3 x is u8: -20-width wraps to236-width.
    let mut x=(236-hint_width).rem_euclid(256);icon=0;
    for token in hint {
        if let Some(s)=token {text(fb,s,x,1,true,top_palette,1,2,[0,0,240,16]);x+=width(s,true);}
        else {let id=ids[icon];keypad(fb,id,x,1);x+=keypad_width(id);icon+=1;}
    }
    if let TopBar::Team{number,..}=bar {text(fb,&format!("HALL OF FAME No. {number}"),4,1,false,top_palette,1,2,[0,0,240,16]);}
}
fn portrait(m:&HallOfFameMon)->Option<Vec<u8>> {
    let species=m.species_name(firered_data::Pokedex::shared())?;
    let image=if m.species==412 {std::borrow::Cow::Borrowed(EGG)}else if species=="DEOXYS" {std::borrow::Cow::Borrowed(DEOXYS)}else{firered_data::IconDb::shared().front_for(&species,m.personality)?};
    Some(if m.species!=412&&m.is_shiny(){firered_data::battle_bg::tint_shiny(&species,&image).unwrap_or_else(||image.to_vec())}else{image.to_vec()})
}
fn draw_mon(fb:&mut FrameBuffer,m:&HallOfFameMon,pos:(i32,i32),tint:bool) {
    use std::collections::BTreeMap;
    use std::sync::{Mutex,OnceLock};
    type Key=(u16,u32,bool);
    static CACHE:OnceLock<Mutex<BTreeMap<Key,Option<Vec<u8>>>>>=OnceLock::new();
    let key=(m.species,m.personality,m.is_shiny());let mut cache=CACHE.get_or_init(||Mutex::new(BTreeMap::new())).lock().unwrap();
    let Some(image)=cache.entry(key).or_insert_with(||portrait(m))else{return;};
    for y in 0..64usize {for x in 0..64usize {let p=(y*64+x)*4;if image[p+3]!=0 {
        let c=normalize(Rgba::new(image[p],image[p+1],image[p+2],255));
        let c=if tint {crate::fade::blend_rgb_target(c,[22,24,29],12)}else{c};
        put(fb,pos.0-32+x as i32,pos.1-32+y as i32,c);
    }}}
}
fn corrupt_dialog(fb:&mut FrameBuffer) {
    for y in 120..152 {for x in 16..224 {put(fb,x,y,info_palette(1));}}
    for row in 0..6 {for col in 0..30 {
        let(tile,flip)=match(row,col) {
            (0,0)=>(0,false),(0,1)=>(1,false),(0,28)=>(3,false),(0,29)=>(4,false),(0,_)=>(2,false),
            (5,0)=>(0,true),(5,1)=>(1,true),(5,28)=>(3,true),(5,29)=>(4,true),(5,_)=>(2,true),
            (1,0)=>(5,false),(1,1)=>(6,false),(1,28)=>(8,false),(1,29)=>(9,false),
            (2,0)=>(10,false),(2,1)=>(11,false),(2,28)=>(12,false),(2,29)=>(13,false),
            (3,0)=>(10,true),(3,1)=>(11,true),(3,28)=>(12,true),(3,29)=>(13,true),
            (4,0)=>(5,true),(4,1)=>(6,true),(4,28)=>(8,true),(4,29)=>(9,true),_=>continue,
        };
        for yy in 0..8 {for xx in 0..8 {let p=(tile*64+(if flip {7-yy}else{yy})*8+xx)*4;
            put(fb,col as i32*8+xx as i32,112+row as i32*8+yy as i32,Rgba::new(DIALOG[p],DIALOG[p+1],DIALOG[p+2],DIALOG[p+3]));
        }}
    }}
    for(i,s)in ["The HALL OF FAME data is","corrupted."].iter().enumerate(){text(fb,s,16,121+i as i32*15,false,info_palette,2,3,[16,120,224,152]);}
}
fn whiten(c:Rgba,k:u8)->Rgba {
    let k=u16::from(k.min(16));let ch=|v:u8|{let q=u16::from(v>>3);let n=q+((31-q)*k>>4);((n<<3)|(n>>2))as u8};
    Rgba::new(ch(c.r),ch(c.g),ch(c.b),255)
}
fn in_range(v:u16,lo:u16,hi:u16)->bool {if lo<=hi {v>=lo&&v<hi}else{v>=lo||v<hi}}
/// Whole logical240x160 display. No state mutation or own animation clocks.
pub(crate) fn draw(fb:&mut FrameBuffer,state:&VisualState<'_>) {
    fb.clear(Rgba::BLACK);
    if state.bg_visible&&!state.crt.all_black {
        for y in 0..160usize {for x in 0..240usize {let n=usize::from(BG_TILES[128+(y%8)*8+x%8]);fb.set_pixel(x as u32,y as u32,rgba_palette(BG_PAL,n));}}
        let count=state.team.map_or(0,|t|t.mons.iter().filter(|m|!m.is_empty()).count());
        let position=|i:usize|if count>3 {FULL.get(i).copied()}else{HALF.get(i).copied()};
        if let Some(team)=state.team {for i in (0..6).rev() {if Some(i)!=state.selected&&!team.mons[i].is_empty(){if let Some(pos)=position(i){draw_mon(fb,&team.mons[i],pos,true);}}}}
        for y in (0..16usize).chain(112..160) {for x in 0..240usize {let p=(y*240+x)*4;
            let q=|v:u8|{let n=(u16::from(v>>3)*u16::from(state.border_evb.min(16)))>>4;((n<<3)|(n>>2))as u8};
            fb.set_pixel(x as u32,y as u32,Rgba::new(q(fb.data[p]),q(fb.data[p+1]),q(fb.data[p+2]),255));
        }}
        if let Some(m)=state.mon_info {mon_info(fb,m);}
        if state.corrupt_dialog {corrupt_dialog(fb);}
        if let Some(bar)=state.top_bar {top_bar(fb,bar);}
        // OBJ priority0 wins equal-priority BG0, including the top bar.
        if let(Some(team),Some(i))=(state.team,state.selected){if let(Some(m),Some(pos))=(team.mons.get(i),position(i)){if !m.is_empty(){draw_mon(fb,m,pos,false);}}}
    }
    for y in 0..160u16 {for x in 0..240u16 {
        if let Some([left,right,top,bottom])=state.crt.window {
            if !in_range(x,left,right)||!in_range(y,top,bottom) {fb.set_pixel(u32::from(x),u32::from(y),Rgba::BLACK);continue;}
        }
        if state.crt.lighten!=0 {let p=(usize::from(y)*240+usize::from(x))*4;let c=Rgba::new(fb.data[p],fb.data[p+1],fb.data[p+2],255);fb.set_pixel(u32::from(x),u32::from(y),whiten(c,state.crt.lighten));}
    }}
}

#[cfg(test)]
#[path="hall_of_fame_pc_render_tests.rs"]
mod tests;
