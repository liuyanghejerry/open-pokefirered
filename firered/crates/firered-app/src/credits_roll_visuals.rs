//! Native credits.c composition. This module never advances task/animation
//! clocks: the controller supplies the committed VRAM and palette state.
use dotzuki_engine::render::{FrameBuffer,Rgba};

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) struct PaletteState {pub bg:[u8;16],pub obj:[u8;16]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum TextVisual {Empty,TitleStaff,Entry(usize)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct WindowVisual {
    pub top:u8,pub bottom:u8,
    /// GBA six enable bits: BG0..3,OBJ,effects. WIN1 is empty in credits.
    pub inside:u8,pub outside:u8,
}
impl WindowVisual {
    pub(crate) fn credits(top:u8,bottom:u8)->Self {Self {top,bottom,inside:0x3f,outside:0x0e}}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct MonVisual {
    /// Native credit enum: Charizard0,Venusaur1,Blastoise2,Pikachu3.
    pub which:u8,pub bg0:bool,pub bg1:bool,pub bg2:bool,
    /// Committed PutWindowTilemap count. Larger window replaces smaller tiles.
    pub windows:u8,pub scale_q8:i16,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum SceneVisual {Map,Mon(MonVisual),Black}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum CharacterKind {Red,Leaf,Rival}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum GroundKind {Grass,Dirt,City}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct CharacterVisual {
    pub kind:CharacterKind,pub x:i16,pub y:i16,pub frame:u8,
    pub ground:GroundKind,pub ground_frame:u8,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct VisualState {
    pub scene:SceneVisual,pub window:Option<WindowVisual>,
    /// Hardware darken target is BG1/2/3 only; reset_gpu disables it.
    pub bldy:u8,pub text:TextVisual,pub character:Option<CharacterVisual>,
    pub palettes:PaletteState,
}
impl Default for VisualState {
    fn default()->Self {Self {scene:SceneVisual::Map,window:None,bldy:0,
        text:TextVisual::Empty,character:None,palettes:PaletteState::default()}}
}

/// Root's original map projection before window/brightness/palette effects.
/// Credits map loader spawns no field objects; native credit OBJ is separate.
pub(crate) struct MapFrame<'a> {
    pub framebuffer:&'a FrameBuffer,
    /// One source BG palette bank per240x160pixel. None requires uniform map
    /// bank coefficients (normal body source selects BG0..12 together).
    pub palette_banks:Option<&'a[u8]>,
}

macro_rules! asset {($name:literal)=>{include_bytes!(concat!("../../../assets/credits_roll/",$name))as &[u8]};}
const CHARACTER_TILES:[&[u8];3]=[asset!("player_male.tiles"),asset!("player_female.tiles"),asset!("rival.tiles")];
const CHARACTER_PALS:[&[u8];3]=[asset!("player_male.pal"),asset!("player_female.pal"),asset!("rival.pal")];
const GROUND_TILES:[&[u8];3]=[asset!("ground_grass.tiles"),asset!("ground_dirt.tiles"),asset!("ground_city.tiles")];
const GROUND_PALS:[&[u8];3]=[asset!("ground_grass.pal"),asset!("ground_dirt.pal"),asset!("ground_city.pal")];
const MON_FRONT:[&[u8];4]=[asset!("charizard_front.tiles"),asset!("venusaur_front.tiles"),asset!("blastoise_front.tiles"),asset!("pikachu_front.tiles")];
const MON_ONE:[&[u8];4]=[asset!("charizard_1.tiles"),asset!("venusaur_1.tiles"),asset!("blastoise_1.tiles"),asset!("pikachu_1.tiles")];
const MON_TWO:[&[u8];4]=[asset!("charizard_2.tiles"),asset!("venusaur_2.tiles"),asset!("blastoise_2.tiles"),asset!("pikachu_2.tiles")];
const MON_PALS:[&[u8];4]=[asset!("charizard.pal"),asset!("venusaur.pal"),asset!("blastoise.pal"),asset!("pikachu.pal")];
const BALL_PALS:[&[u8];4]=[asset!("pokeball_charizard.pal"),asset!("pokeball_venusaur.pal"),asset!("pokeball_blastoise.pal"),asset!("pokeball_pikachu.pal")];
const MON_LAYOUTS:&[u8]=asset!("mon_layouts.bin");
const BALL_TILES:&[u8]=asset!("pokeball.tiles");
const BALL_MAP:&[u8]=asset!("pokeball.map");
const CIRCLE_TILES:&[u8]=asset!("white_circle.tiles");
const CIRCLE_MAP:&[u8]=asset!("white_circle.map");
const CIRCLE_PAL:&[u8]=asset!("white_circle.pal");
const TEXT_PAL:&[u8]=asset!("std_menu.pal");
const STAFF_TITLE:&str=include_str!("../../../assets/credits_roll/staff_title.txt");

fn rgb555(word:u16)->Rgba {
    let channel=|shift:u32|{let q=((word>>shift)&31u16)as u8;(q<<3)|(q>>2)};
    Rgba::new(channel(0),channel(5),channel(10),255)
}
fn palette(pal:&[u8],index:usize)->Rgba {rgb555(u16::from_le_bytes([pal[index*2],pal[index*2+1]]))}
fn normalize(c:Rgba)->Rgba {
    let ch=|v:u8|{let q=v>>3;(q<<3)|(q>>2)};Rgba::new(ch(c.r),ch(c.g),ch(c.b),c.a)
}
fn fade(c:Rgba,coefficient:u8)->Rgba {crate::fade::blend_rgb(c,crate::fade::FadeColor::Black,coefficient)}

/// BLDY's unsigned subtract-product hardware operation, distinct from software
/// BlendPalette's signed interpolate/arithmetic shift. Work in original5bits.
fn darken(c:Rgba,coefficient:u8)->Rgba {
    let evy=u16::from(coefficient.min(16));
    let ch=|v:u8|{let q=u16::from(v>>3);let n=q-(q*evy>>4);((n<<3)|(n>>2))as u8};
    Rgba::new(ch(c.r),ch(c.g),ch(c.b),c.a)
}
fn mask(state:&VisualState,y:i32)->u8 {
    let Some(w)=state.window else{return 0x3f;};
    let y=y as u8;
    let inside=if w.top<=w.bottom {y>=w.top&&y<w.bottom}else{y>=w.top||y<w.bottom};
    if inside {w.inside}else{w.outside}
}
fn tile4(tiles:&[u8],tiles_w:usize,x:usize,y:usize)->u8 {
    let offset=((y/8)*tiles_w+x/8)*32+(y%8)*4+(x%8)/2;
    (tiles[offset]>>((x%2)*4))&15
}
fn map4(tiles:&[u8],map:&[u8],x:usize,y:usize)->(u8,usize) {
    let offset=((y/8)*32+x/8)*2;let entry=u16::from_le_bytes([map[offset],map[offset+1]]);
    let mut xx=x%8;let mut yy=y%8;
    if entry&0x400!=0 {xx=7-xx;}if entry&0x800!=0 {yy=7-yy;}
    let byte=tiles[usize::from(entry&0x3ff)*32+yy*4+xx/2];
    ((byte>>((xx%2)*4))&15,usize::from(entry>>12))
}
fn circle(x:usize,y:usize,scale:i16)->u8 {
    // SetBgAffine angle0: texcenter128,128; displaycenter120,80. GBA affine
    // screenSize1 is256x256, wrap disabled. Zero scale samples center everywhere.
    let xx=(0x8000+(x as i32-120)*i32::from(scale))>>8;
    let yy=(0x8000+(y as i32-80)*i32::from(scale))>>8;
    if !(0..256).contains(&xx)||!(0..256).contains(&yy) {return 0;}
    let(xx,yy)=(xx as usize,yy as usize);let tile=usize::from(CIRCLE_MAP[(yy/8)*32+xx/8]);
    CIRCLE_TILES[tile*64+(yy%8)*8+xx%8]
}
fn draw_mon(fb:&mut FrameBuffer,state:&VisualState,m:MonVisual) {
    let which=usize::from(m.which);let ball_pal=BALL_PALS[which];
    for y in 0..160usize {for x in 0..240usize {
        let enabled=mask(state,y as i32);let mut c=fade(palette(ball_pal,0),state.palettes.bg[0]);
        if m.bg2&&enabled&4!=0 {
            let index=circle(x,y,m.scale_q8);
            if index!=0 {c=fade(palette(CIRCLE_PAL,usize::from(index)-240),state.palettes.bg[15]);}
        }
        if m.bg1&&enabled&2!=0 {
            let(index,bank)=map4(BALL_TILES,BALL_MAP,x,y);
            if index!=0 {c=fade(palette(ball_pal,usize::from(index)),state.palettes.bg[bank]);}
        }
        if m.bg0&&m.windows!=0&&enabled&1!=0 {
            let window=usize::from(m.windows-1).min(2);let p=(which*3+window)*4;
            let(l,t,w,h)=(usize::from(MON_LAYOUTS[p]),usize::from(MON_LAYOUTS[p+1]),usize::from(MON_LAYOUTS[p+2]),usize::from(MON_LAYOUTS[p+3]));
            if x>=l&&x<l+w&&y>=t&&y<t+h {
                let tiles=match window {0=>MON_FRONT[which],1=>MON_ONE[which],_=>MON_TWO[which]};
                let index=tile4(tiles,w/8,x-l,y-t);
                // A larger window overwrites the previous tilemap rectangle.
                // Transparent0 reveals other BGs, never the previous small mon.
                if index!=0 {c=fade(palette(MON_PALS[which],usize::from(index)),state.palettes.bg[10]);}
            }
        }
        fb.set_pixel(x as u32,y as u32,c);
    }}
}

fn write_text(target:&mut[u8],s:&str,origin:(i32,i32),line_height:i32,fg:u8) {
    use firered_data::font::LatinFont;
    let(mut offset,mut x,mut y)=(0usize,origin.0,origin.1);
    while offset<s.len() {
        let rest=&s[offset..];
        if let Some(control)=rest.strip_prefix("{CLEAR_TO ") {
            let end=control.find('}').expect("native credits CLEAR_TO");
            let value=control[..end].trim().trim_start_matches("0x");
            let to=origin.0+i32::from(u16::from_str_radix(value,16).expect("native CLEAR_TO operand"));
            x=x.max(to);offset+=10+end+1;continue;
        }
        let ch=rest.chars().next().unwrap();offset+=ch.len_utf8();
        if ch=='\n' {x=origin.0;y+=line_height;continue;}
        let Some(code)=LatinFont::code_char(ch)else{continue;};let width=LatinFont::width(code);
        // Original CopyGlyphToWindow clips the native advance-width x14px
        // glyph and only copies nonzero mapped pixels (GLYPH_COPY macro).
        for yy in 0..14usize {for xx in 0..width.min(16) {
            let(px,py)=(x+xx as i32,y+yy as i32);
            if !(0..240).contains(&px)||!(0..96).contains(&py) {continue;}
            let color=match LatinFont::shade(code,xx,yy) {1=>fg,2=>2,_=>continue};
            target[py as usize*240+px as usize]=color;
        }}
        // English RenderText ignores printer.letterSpacing.
        x+=width as i32;
    }
}
fn text_image(text:TextVisual)->Option<&'static[u8]> {
    use std::sync::OnceLock;
    static TITLE:OnceLock<Vec<u8>>=OnceLock::new();
    static ENTRIES:OnceLock<Vec<Vec<u8>>>=OnceLock::new();
    match text {
        TextVisual::Empty=>None,
        TextVisual::TitleStaff=>Some(TITLE.get_or_init(||{let mut p=vec![0;240*96];write_text(&mut p,STAFF_TITLE,(8,41),16,5);p})),
        TextVisual::Entry(index)=>{
            let pages=ENTRIES.get_or_init(||firered_data::credits::pages().iter().map(|entry|{
                let mut p=vec![0;240*96];write_text(&mut p,&entry.title,(2,6),14,5);write_text(&mut p,&entry.names,(8,6),14,1);p
            }).collect());
            // Source entry42 is gString_Dummy/EOS; the existing table omits it.
            pages.get(index).map(Vec::as_slice)
        }
    }
}
fn draw_text(fb:&mut FrameBuffer,state:&VisualState) {
    let Some(text)=text_image(state.text)else{return;};
    for y in 32..128usize {
        if mask(state,y as i32)&1==0 {continue;}
        for x in 0..240usize {let index=text[(y-32)*240+x];if index!=0 {
            fb.set_pixel(x as u32,y as u32,fade(palette(TEXT_PAL,usize::from(index)),state.palettes.bg[15]));
        }}
    }
}
fn draw_object(fb:&mut FrameBuffer,state:&VisualState,tiles:&[u8],pal:&[u8],origin:(i32,i32),height:usize,frame:usize,bank:usize) {
    for yy in 0..height {for xx in 0..64usize {
        let(x,y)=(origin.0+xx as i32,origin.1+yy as i32);
        if !(0..240).contains(&x)||!(0..160).contains(&y)||mask(state,y)&0x10==0 {continue;}
        let index=tile4(tiles,8,xx,yy+frame*height);
        if index!=0 {fb.set_pixel(x as u32,y as u32,fade(palette(pal,usize::from(index)),state.palettes.obj[bank]));}
    }}
}

/// Pure hardware composition; no frame counters, sprite clocks or I/O.
pub(crate) fn draw(fb:&mut FrameBuffer,state:&VisualState,map:Option<MapFrame<'_>>) {
    fb.clear(Rgba::BLACK);
    match state.scene {
        SceneVisual::Black=>{},
        SceneVisual::Mon(m)=>draw_mon(fb,state,m),
        SceneVisual::Map=>{
            if let Some(map)=map {
                if let Some(banks)=map.palette_banks {assert_eq!(banks.len(),240*160);}
                for y in 0..160usize {for x in 0..240usize {
                    let mask=mask(state,y as i32);if mask&0x0e==0 {continue;}
                    let p=(y*240+x)*4;let source=&map.framebuffer.data[p..p+4];
                    let bank=map.palette_banks.map(|banks|usize::from(banks[y*240+x])).unwrap_or(0);
                    let c=fade(normalize(Rgba::new(source[0],source[1],source[2],source[3])),state.palettes.bg[bank]);
                    let c=if mask&0x20!=0 {darken(c,state.bldy)}else{c};
                    fb.set_pixel(x as u32,y as u32,c);
                }}
            }
            draw_text(fb,state);
        }
    }
    if let Some(s)=state.character {
        let kind=match s.kind {CharacterKind::Red=>0,CharacterKind::Leaf=>1,CharacterKind::Rival=>2};
        let ground=match s.ground {GroundKind::Grass=>0,GroundKind::Dirt=>1,GroundKind::City=>2};
        // Both priority0, character subpriority0/OAM earlier wins over ground1
        // and equal-priority BG0. Neither is a BLDCNT brightness target.
        draw_object(fb,state,GROUND_TILES[ground],GROUND_PALS[ground],(i32::from(s.x)-32,i32::from(s.y)+38-16),32,usize::from(s.ground_frame),14);
        draw_object(fb,state,CHARACTER_TILES[kind],CHARACTER_PALS[kind],(i32::from(s.x)-32,i32::from(s.y)-32),64,usize::from(s.frame),15);
    }
}
#[cfg(test)]
#[path="credits_roll_visuals_tests.rs"]
mod tests;
