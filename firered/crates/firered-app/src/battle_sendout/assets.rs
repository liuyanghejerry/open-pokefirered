//! Indexed source images. Palettes stay RGB555 and all drawing uses the host's
//! actual OBJ VRAM / faded/published palette owner. No RGBA palette matching.
use std::{collections::BTreeMap,sync::OnceLock};
use serde::Deserialize;
use super::api::{PictureKind,PictureRequest};

const EXTRA:&[u8]=include_bytes!("../../../../assets/battle_sendout_native/graphics.4bpp");
const EXTRA_PALS:&[u8]=include_bytes!("../../../../assets/battle_sendout_native/palettes.u16le");
const FRONTS:&[u8]=include_bytes!("../../../../assets/pokedex_native/fronts.4bpp");
const NORMAL_PALS:&[u8]=include_bytes!("../../../../assets/pokedex_native/mon_palettes.u16le");
const SHINY_PALS:&[u8]=include_bytes!("../../../../assets/pokedex_native/shiny_palettes.u16le");

#[derive(Deserialize)]
struct Chunk {offset:usize,bytes:usize,#[serde(default)]width:usize,#[serde(default)]height:usize}
fn extra()->&'static BTreeMap<String,Chunk> {
    static DATA:OnceLock<BTreeMap<String,Chunk>>=OnceLock::new();
    DATA.get_or_init(||serde_json::from_str(include_str!("../../../../assets/battle_sendout_native/catalog.json")).expect("native sendout catalog"))
}
fn fronts()->&'static BTreeMap<String,Chunk> {
    static DATA:OnceLock<BTreeMap<String,Chunk>>=OnceLock::new();
    DATA.get_or_init(||serde_json::from_str(include_str!("../../../../assets/pokedex_native/front_catalog.json")).expect("native front catalog"))
}
fn palettes(shiny:bool)->&'static BTreeMap<String,Chunk> {
    static NORMAL:OnceLock<BTreeMap<String,Chunk>>=OnceLock::new();
    static SHINY:OnceLock<BTreeMap<String,Chunk>>=OnceLock::new();
    if shiny {SHINY.get_or_init(||serde_json::from_str(include_str!("../../../../assets/pokedex_native/shiny_palette_catalog.json")).unwrap())}
    else {NORMAL.get_or_init(||serde_json::from_str(include_str!("../../../../assets/pokedex_native/mon_palette_catalog.json")).unwrap())}
}
pub fn art(key:&str)->&'static [u8] {let c=&extra()[key];&EXTRA[c.offset..c.offset+c.bytes]}
pub fn dimensions(key:&str)->(usize,usize) {let c=&extra()[key];(c.width,c.height)}
pub fn palette(key:&str)->Vec<u16> {let c=&extra()[&format!("palette/{key}")];words(&EXTRA_PALS[c.offset..c.offset+c.bytes])}
fn words(bytes:&[u8])->Vec<u16> {bytes.chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect()}

fn unown_name(pid:u32)->String {
    let letter=(((pid&0x3000000)>>18)|((pid&0x30000)>>12)|((pid&0x300)>>6)|(pid&3))as usize%28;
    format!("unown/{}",if letter<26 {((b'a'+letter as u8)as char).to_string()}else if letter==26{"exclamation_mark".into()}else{"question_mark".into()})
}
pub struct Picture {pub frames:Vec<Vec<u8>>,pub palette:Vec<u16>}
pub fn mon(request:&PictureRequest)->Picture {
    if request.kind==PictureKind::Ghost {return Picture{frames:vec![art("ghost").to_vec()],palette:palette("ghost")};}
    let species=request.species_name.to_ascii_lowercase();
    let mut name=species.clone();
    if species=="unown" {name=unown_name(request.personality);}
    if species=="castform" {name=format!("castform/{}",["normal","sunny","rainy","snowy"][usize::from(request.form)]);}
    let palname=if species=="unown" {"unown".to_owned()}else if species=="castform" {"castform/normal".to_owned()}else{species.clone()};
    let shiny=((request.ot_id>>16)^(request.ot_id&0xffff)^(request.personality>>16)^(request.personality&0xffff))<8;
    let p=&palettes(shiny)[&palname];let data=if shiny{SHINY_PALS}else{NORMAL_PALS};
    let palette=words(&data[p.offset..p.offset+p.bytes]);
    let bytes=if request.side==0 {art(&format!("back/{name}")).to_vec()}
        else {let c=&fronts()[&name];FRONTS[c.offset..c.offset+c.bytes].to_vec()};
    let mut frames=bytes.chunks_exact(2048).map(<[u8]>::to_vec).collect::<Vec<_>>();
    assert!(!frames.is_empty(),"native Mon64x64 frame missing");
    if species=="spinda"&&request.side!=0 {
        let spots=include_bytes!("../../../../assets/spinda_spots.bin");
        for frame in &mut frames {
            let mut pid=request.personality;
            for (spot,(bx,by)) in [(16,7),(40,8),(22,25),(34,26)].into_iter().enumerate() {
                let ox=bx+(pid&15)as i32-8;let oy=by+((pid>>4)&15)as i32-8;
                for y in 0..16 {let row=spot*32+y*2;let mask=u16::from_le_bytes([spots[row],spots[row+1]]);
                    for x in 0..16 {let(xx,yy)=(ox+x,oy+y as i32);if mask&(1<<x)!=0&&(0..64).contains(&xx)&&(0..64).contains(&yy) {
                        let at=(yy as usize/8*8+xx as usize/8)*32+(yy as usize%8)*4+(xx as usize%8)/2;
                        let shift=(xx as usize&1)*4;let q=(frame[at]>>shift)&15;
                        if (1..=3).contains(&q) {frame[at]=(frame[at]&!(15<<shift))|((q+4)<<shift);}
                    }}
                }pid>>=8;
            }
        }
    }
    Picture{frames,palette}
}
pub const BALL_NAMES:[&str;12]=["poke","great","safari","ultra","master","net","dive","nest","repeat","timer","luxury","premier"];
