//! Original source encoded field strings, checked against complete ROM payloads.
use std::{collections::BTreeMap,sync::OnceLock};
#[derive(serde::Deserialize)]
struct Tables {templates:BTreeMap<String,Vec<u8>>,charmap:BTreeMap<String,Vec<u8>>}
fn tables()->&'static Tables {static DATA:OnceLock<Tables>=OnceLock::new();DATA.get_or_init(||
    serde_json::from_str(include_str!("../../../assets/field_message_native/templates.json")).expect("qualified original field strings"))}
pub struct Context {pub player:Vec<u8>,pub rival:Vec<u8>,pub strings:[Vec<u8>;3],pub female:bool}
/// Names/buffer values are encoded as literal characters, never reparsed as
/// source macros. Unknown characters fail; no invented question-mark glyph.
pub fn literal(value:&str)->Result<Vec<u8>,String> {
    let mut out=Vec::new();for ch in value.chars() {
        out.extend_from_slice(tables().charmap.get(&ch.to_string())
            .ok_or_else(||format!("unencoded native field literal {ch:?}"))?);
    }out.push(255);Ok(out)
}
pub fn source(label:&str)->Result<&'static [u8],String> {
    tables().templates.get(label).map(Vec::as_slice).ok_or_else(||format!("unqualified original field text {label}"))
}
fn placeholder(id:u8,ctx:&Context)->Result<&[u8],String> {
    Ok(match id {
        0=>return Err("unconnected gUnknownStringVar native buffer".into()),
        1=>&ctx.player,2..=4=>&ctx.strings[usize::from(id-2)],
        6 if ctx.rival.first()!=Some(&255)=>&ctx.rival,
        5=>source(if ctx.female {"gExpandedPlaceholder_Chan"}else {"gExpandedPlaceholder_Kun"})?,
        6=>source(if ctx.female {"gExpandedPlaceholder_Red"}else {"gExpandedPlaceholder_Green"})?,
        7=>source("gExpandedPlaceholder_Ruby")?,8=>source("gExpandedPlaceholder_Magma")?,
        9=>source("gExpandedPlaceholder_Aqua")?,10=>source("gExpandedPlaceholder_Maxie")?,
        11=>source("gExpandedPlaceholder_Archie")?,12=>source("gExpandedPlaceholder_Groudon")?,
        13=>source("gExpandedPlaceholder_Kyogre")?,_=>source("gExpandedPlaceholder_Empty")?,
    })
}
/// StringExpandPlaceholders' own FC parameter skipping is intentionally used;
/// it differs from RenderText's argument sizes. Recursive vars stay encoded.
pub fn expand(raw:&[u8],ctx:&Context)->Result<Vec<u8>,String> {
    fn append(raw:&[u8],ctx:&Context,out:&mut Vec<u8>,depth:usize)->Result<(),String> {
        if depth>1024 {return Err("recursive native field placeholder domain".into());}
        let mut i=0;loop {
            let byte=*raw.get(i).ok_or("unterminated native field source")?;i+=1;
            match byte {
                255=>return Ok(()),
                253=>{let id=*raw.get(i).ok_or("truncated native placeholder")?;i+=1;append(placeholder(id,ctx)?,ctx,out,depth+1)?;},
                252=>{
                    let code=*raw.get(i).ok_or("truncated native control")?;i+=1;out.extend([252,code]);
                    let n=match code {7|9|15|21|22|23|24=>0,4=>3,11=>2,_=>1};
                    out.extend_from_slice(raw.get(i..i+n).ok_or("truncated native control parameters")?);i+=n;
                },
                _=>out.push(byte),
            }
        }
    }
    let mut out=Vec::new();append(raw,ctx,&mut out,0)?;out.push(255);Ok(out)
}
pub fn line(label:&str,ctx:&Context)->Result<Vec<u8>,String> {expand(source(label)?,ctx)}
