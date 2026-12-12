//! Indexed source images. Palettes stay RGB555 and all drawing uses the host's
//! actual OBJ VRAM / faded/published palette owner. No RGBA palette matching.
use super::api::{PictureKind,PictureRequest};
use firered_data::static_catalogs::{pokedex_front_chunk, pokedex_mon_pal_chunk, sendout_chunk};

const EXTRA:&[u8]=include_bytes!("../../../../assets/battle_sendout_native/graphics.4bpp");
const EXTRA_PALS:&[u8]=include_bytes!("../../../../assets/battle_sendout_native/palettes.u16le");
use crate::pokedex_screen_render::{
    FRONTS, MON_PALS as NORMAL_PALS, SHINY_PALS,
};

pub fn art(key:&str)->&'static [u8] {
    let c = sendout_chunk(key).unwrap_or_else(|| panic!("missing sendout chunk: {key}"));
    &EXTRA[c.offset..c.offset+c.bytes]
}
pub fn dimensions(key:&str)->(usize,usize) {
    let c = sendout_chunk(key).unwrap_or_else(|| panic!("missing sendout chunk: {key}"));
    (c.width,c.height)
}
pub fn palette(key:&str)->Vec<u16> {
    let pkey = format!("palette/{key}");
    let c = sendout_chunk(&pkey).unwrap_or_else(|| panic!("missing sendout palette: {pkey}"));
    words(&EXTRA_PALS[c.offset..c.offset+c.bytes])
}
fn words(bytes:&[u8])->Vec<u16> {bytes.chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect()}

/// Read the same 4bpp indices as the picture in OBJ VRAM. A recoloured
/// clone can use different colours for two entries with identical RGB.
pub(crate) fn picture_tiles(species: &str, back: bool, pid: u32, form: u8) -> Option<&'static [u8]> {
    let name = match species {
        "UNOWN" => unown_name(pid),
        "CASTFORM" => format!("castform/{}", ["normal", "sunny", "rainy", "snowy"][usize::from(form)]),
        _ => species.to_ascii_lowercase(),
    };
    let (data, chunk) = if back {
        (EXTRA, sendout_chunk(&format!("back/{name}"))?)
    } else {
        (FRONTS, pokedex_front_chunk(&name)?)
    };
    data.get(chunk.offset..chunk.offset + chunk.bytes)?.get(..2048)
}

pub(crate) fn healthbar_palette() -> [u16; 16] {
    palette("interface/healthbar").try_into().expect("healthbar OBJ palette")
}

fn unown_name(pid:u32)->String {
    let letter=(((pid&0x3000000)>>18)|((pid&0x30000)>>12)|((pid&0x300)>>6)|(pid&3))as usize%28;
    format!("unown/{}",if letter<26 {((b'a'+letter as u8)as char).to_string()}else if letter==26{"exclamation_mark".into()}else{"question_mark".into()})
}
pub struct Picture {pub frames:Vec<Vec<u8>>,pub palette:Vec<u16>}
/// Authored pixels enter the same OBJ VRAM and RGB555 palette owners as the
/// original sheets. Unedited native pictures retain their exact source bytes.
pub fn mon_with_icons(request:&PictureRequest,icons:&firered_data::IconDb)->Picture {
    if request.kind!=PictureKind::Ghost {
        if let Some(image)=icons.battle_override(&request.species_name,request.side==0){return indexed_picture(image);}
    }
    let mut source=request.clone();source.species_name=icons.graphics_source(&request.species_name).to_owned();mon(&source)
}
pub(super) fn indexed_picture(rgba:&[u8])->Picture {
    assert_eq!(rgba.len(),64*64*4,"battle replacement dimensions");
    let mut palette=vec![0u16];let mut tiles=vec![0u8;2048];
    for (pixel,color) in rgba.chunks_exact(4).enumerate(){
        let index=if color[3]==0 {0} else {
            let word=u16::from(color[0]>>3)|(u16::from(color[1]>>3)<<5)|(u16::from(color[2]>>3)<<10);
            match palette[1..].iter().position(|&value|value==word){Some(i)=>i+1,None=>{assert!(palette.len()<16,"battle replacement palette");palette.push(word);palette.len()-1}}
        };
        let(x,y)=(pixel%64,pixel/64);let at=(y/8*8+x/8)*32+(y%8)*4+(x%8)/2;
        tiles[at]|=(index as u8)<<((x%2)*4);
    }
    palette.resize(16,0);Picture{frames:vec![tiles],palette}
}
pub(crate) fn picture_palette(species: &str, form: u8, shiny: bool) -> Option<[u16; 16]> {
    let name = if species.eq_ignore_ascii_case("CASTFORM") {
        format!("castform/{}", ["normal", "sunny", "rainy", "snowy"].get(usize::from(form))?)
    } else {
        species.to_ascii_lowercase()
    };
    let p = pokedex_mon_pal_chunk(shiny, &name)?;
    let data = if shiny { SHINY_PALS } else { NORMAL_PALS };
    let bytes = data.get(p.offset..p.offset + p.bytes)?.get(..32)?;
    Some(std::array::from_fn(|i| u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]])))
}

pub fn mon(request:&PictureRequest)->Picture {
    if request.kind==PictureKind::Ghost {return Picture{frames:vec![art("ghost").to_vec()],palette:palette("ghost")};}
    let species=request.species_name.to_ascii_lowercase();
    let mut name=species.clone();
    if species=="unown" {name=unown_name(request.personality);}
    if species=="castform" {name=format!("castform/{}",["normal","sunny","rainy","snowy"][usize::from(request.form)]);}
    let shiny=((request.ot_id>>16)^(request.ot_id&0xffff)^(request.personality>>16)^(request.personality&0xffff))<8;
    let palette = picture_palette(&species, request.form, shiny)
        .unwrap_or_else(|| panic!("missing mon palette for {species}")).to_vec();
    if species=="castform" {
        // The original decompressor loads all four forms into one image bank;
        // the active form chooses both an image index and its palette.
        let frames=["normal","sunny","rainy","snowy"].map(|form| {
            if request.side==0 {art(&format!("back/castform/{form}")).to_vec()}
            else {
                let c = pokedex_front_chunk(&format!("castform/{form}")).expect("castform front");
                FRONTS[c.offset..c.offset+c.bytes].to_vec()
            }
        }).into_iter().collect();
        return Picture{frames,palette};
    }
    let bytes=if request.side==0 {art(&format!("back/{name}")).to_vec()}
        else {
            let c = pokedex_front_chunk(&name)
                .unwrap_or_else(|| panic!("missing front chunk: {name}"));
            FRONTS[c.offset..c.offset+c.bytes].to_vec()
        };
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

#[cfg(test)]mod owned_picture_tests {
    use super::*;
    fn request(name:&str,side:u8)->PictureRequest{PictureRequest{species:25,species_name:name.into(),kind:PictureKind::RealMon,ot_id:100,personality:50,form:0,side}}
    #[test]fn original_indexed_sheets_and_palettes_are_unchanged(){
        for side in [0,1]{let request=request("PIKACHU",side);let native=mon(&request);let owned=mon_with_icons(&request,firered_data::IconDb::shared());assert_eq!(native.frames,owned.frames);assert_eq!(native.palette,owned.palette);}
    }
    #[test]fn castform_forms_select_original_image_slots_and_their_own_palette(){
        for side in [0,1] {
            for (form,name) in ["normal","sunny","rainy","snowy"].into_iter().enumerate() {
                let mut r=request("CASTFORM",side);r.form=form as u8;
                let picture=mon(&r);assert_eq!(picture.frames.len(),4);
                let expected=if side==0 {art(&format!("back/castform/{name}"))}
                    else {let c=pokedex_front_chunk(&format!("castform/{name}")).unwrap();&FRONTS[c.offset..c.offset+c.bytes]};
                assert_eq!(picture.frames[form],expected);
                let p=pokedex_mon_pal_chunk(false,&format!("castform/{name}")).unwrap();
                assert_eq!(picture.palette,words(&NORMAL_PALS[p.offset..p.offset+p.bytes]));
            }
        }
    }
    #[test]fn owned_front_and_back_use_native_obj_tiles_and_palette_without_global_registration(){
        let dex=firered_data::Pokedex::load();
        let sprites=std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&serde_json::json!({"tilesets":[{"id":"sendout-owned","palette":["#000000","#FF0000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000"],"sprites":[{"id":"front","width":64,"height":64,"resource":{"kind":"battle_front","target":"STUDIO_SENDOUT"},"frames":[vec![1;4096]]},{"id":"back","width":64,"height":64,"resource":{"kind":"battle_back","target":"STUDIO_SENDOUT"},"frames":[vec![1;4096]]}]}]}).to_string()).unwrap());
        let icons=firered_data::IconDb::with_preview(&dex,[("STUDIO_SENDOUT".into(),"PIKACHU".into())].into_iter().collect(),sprites);
        for side in [0,1]{let mut request=request("STUDIO_SENDOUT",side);request.species=0x8000;let picture=mon_with_icons(&request,&icons);assert_eq!(picture.frames,vec![vec![0x11;2048]]);assert_eq!(picture.palette[1],31);}
        assert!(firered_data::studio_graphics::image("battle_front","STUDIO_SENDOUT",0).is_none());
        let alias=mon_with_icons(&request("STUDIO_ALIAS",1),&firered_data::IconDb::with_preview(&dex,[("STUDIO_ALIAS".into(),"PIKACHU".into())].into_iter().collect(),std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json("{\"tilesets\":[]}").unwrap())));
        assert_eq!(alias.frames,mon(&request("PIKACHU",1)).frames);
    }
}
