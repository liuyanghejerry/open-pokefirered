//! Native field font decompression. Arrays are original bytes verified in ROM.
use crate::mailbox_render::{FontError,NormalGlyph};
macro_rules! asset {($f:literal)=>{include_bytes!(concat!("../../../assets/field_message_native/fonts/",$f))};}
const SMALL:&[u8]=asset!("latin_small.hwlatfont");const SMALL_WIDTH:&[u8]=asset!("latin_small.widths");
const MALE:&[u8]=asset!("latin_male.fwlatfont");const MALE_WIDTH:&[u8]=asset!("latin_male.widths");
const FEMALE:&[u8]=asset!("latin_female.fwlatfont");const FEMALE_WIDTH:&[u8]=asset!("latin_female.widths");
const JP_SMALL:&[u8]=asset!("japanese_small.fwjpnfont");const JP_TALL:&[u8]=asset!("japanese_tall.fwjpnfont");
const JP_MALE:&[u8]=asset!("japanese_male.fwjpnfont");const JP_MALE_WIDTH:&[u8]=asset!("japanese_male.widths");
const JP_FEMALE:&[u8]=asset!("japanese_female.fwjpnfont");const JP_FEMALE_WIDTH:&[u8]=asset!("japanese_female.widths");
pub(crate) fn check_glyph(font: u8, code: u16, japanese: bool) -> Result<(), FontError> {
    if font == 2 || (font == 1 && !japanese) || font == 3 {
        return crate::mailbox_render::check_normal_glyph(code, japanese);
    }
    let c = usize::from(code);
    let (source, max_end): (&[u8], usize) = match (font, japanese) {
        (0, false) => {
            if c >= SMALL_WIDTH.len() {
                return Err(FontError::GlyphOutOfRange(code, false));
            }
            (SMALL, c * 32 + 32)
        }
        (0, true) => (JP_SMALL, 2 * (0x100 * (c >> 4) + 8 * (c & 15)) + 272),
        (1, true) => (JP_TALL, 2 * (0x100 * (c >> 4) + 8 * (c & 15)) + 272),
        (4, false) => {
            if c >= MALE_WIDTH.len() {
                return Err(FontError::GlyphOutOfRange(code, false));
            }
            if c == 0 {
                return Ok(());
            }
            (MALE, c * 64 + 64)
        }
        (5, false) => {
            if c >= FEMALE_WIDTH.len() {
                return Err(FontError::GlyphOutOfRange(code, false));
            }
            if c == 0 {
                return Ok(());
            }
            (FEMALE, c * 64 + 64)
        }
        (4, true) => {
            if c != 0 && c >= JP_MALE_WIDTH.len() {
                return Err(FontError::GlyphOutOfRange(code, true));
            }
            if c == 0 {
                return Ok(());
            }
            (JP_MALE, 2 * (0x100 * (c >> 3) + 16 * (c & 7)) + 288)
        }
        (5, true) => {
            if c != 0 && c >= JP_FEMALE_WIDTH.len() {
                return Err(FontError::GlyphOutOfRange(code, true));
            }
            if c == 0 {
                return Ok(());
            }
            (JP_FEMALE, 2 * (0x100 * (c >> 3) + 16 * (c & 7)) + 288)
        }
        _ => return Err(FontError::UnsupportedFont(font)),
    };
    if max_end <= source.len() {
        Ok(())
    } else {
        Err(FontError::GlyphOutOfRange(code, japanese))
    }
}

pub(crate) fn glyph(font:u8,code:u16,japanese:bool,colors:[u8;3])->Result<NormalGlyph,FontError> {
    if font==2 || (font==1&&!japanese) || font==3 {
        let mut glyph=crate::mailbox_render::normal_glyph(code,japanese,colors)?;
        if font==3&&japanese {glyph.width=10;}return Ok(glyph);
    }
    let code=usize::from(code);
    let (source,width,height,base,offsets):(&[u8],u8,u8,usize,&[usize])=match (font,japanese) {
        (0,false)=>(SMALL,*SMALL_WIDTH.get(code).ok_or(FontError::GlyphOutOfRange(code as u16,false))?,13,code*32,&[0,usize::MAX,16,usize::MAX]),
        (0,true)=>(JP_SMALL,8,12,2*(0x100*(code>>4)+8*(code&15)),&[0,usize::MAX,256,usize::MAX]),
        (1,true)=>(JP_TALL,8,16,2*(0x100*(code>>4)+8*(code&15)),&[0,usize::MAX,256,usize::MAX]),
        (4,false)=>(MALE,*MALE_WIDTH.get(code).ok_or(FontError::GlyphOutOfRange(code as u16,false))?,14,code*64,&[0,16,32,48]),
        (5,false)=>(FEMALE,*FEMALE_WIDTH.get(code).ok_or(FontError::GlyphOutOfRange(code as u16,false))?,14,code*64,&[0,16,32,48]),
        (4,true)=>(JP_MALE,if code==0 {10}else {*JP_MALE_WIDTH.get(code).ok_or(FontError::GlyphOutOfRange(code as u16,true))?},12,2*(0x100*(code>>3)+16*(code&7)),&[0,16,256,272]),
        (5,true)=>(JP_FEMALE,if code==0 {10}else {*JP_FEMALE_WIDTH.get(code).ok_or(FontError::GlyphOutOfRange(code as u16,true))?},12,2*(0x100*(code>>3)+16*(code&7)),&[0,16,256,272]),
        _=>return Err(FontError::UnsupportedFont(font)),
    };
    let mut out=NormalGlyph{pixels:[0;128],width,height};
    if code==0&&matches!(font,4|5) {out.pixels.fill((colors[0]&15)*17);return Ok(out);}
    for (tile,&offset) in offsets.iter().enumerate() {
        if offset==usize::MAX {continue;}
        let raw=source.get(base+offset..base+offset+16).ok_or(FontError::GlyphOutOfRange(code as u16,japanese))?;
        for y in 0..8 {for x in 0..8 {
            let packed=raw[y*2+if x<4 {1}else {0}];let shade=(packed>>((3-x%4)*2))&3;
            let color=colors[if shade==3 {0}else {usize::from(shade)}]&15;
            out.pixels[tile*32+y*4+x/2]|=color<<((x&1)*4);
        }}
    }
    Ok(out)
}

#[cfg(test)]
#[path="native_field_text_tests.rs"]
mod original_c_glyph_tests;
