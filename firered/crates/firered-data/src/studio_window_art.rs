//! Editable 4bpp window sheets. Native assets remain the fallback.
#[cfg(any(test, not(target_os = "none")))]
use serde_json::Value;
#[cfg(any(test, not(target_os = "none")))]
use std::{collections::HashMap,sync::OnceLock};
struct Frame { pixels:Vec<u8>, palette:[[u8;3];16] }
#[cfg(any(test, not(target_os = "none")))]
fn dimensions(slot:&str)->Option<(usize,usize)>{
 match slot {"standard"=>Some((24,24)),"dialogue"=>Some((48,24)),"signpost"=>Some((40,32)),_=>{
 let n=slot.strip_prefix("user_")?.parse::<usize>().ok()?;
 (1..=10).contains(&n).then_some((24,24))}}
}
#[cfg(any(test, not(target_os = "none")))]
fn decode(bundle:&Value,slot:&str,key:&str)->Option<Frame>{
 let (w,h)=dimensions(slot)?;
 let sprite=bundle["sprites"].as_array()?.iter().find(|s|s["id"].as_str()==Some(key))?;
 if sprite["width"].as_u64()!=Some(w as u64)||sprite["height"].as_u64()!=Some(h as u64){return None}
 let frames=sprite["frames"].as_array()?;if frames.len()!=1{return None}
 let indexed=frames[0].as_array()?;if indexed.len()!=w*h{return None}
 let mut pixels=Vec::with_capacity(w*h/2);
 for pair in indexed.chunks_exact(2){let a=pair[0].as_u64()?;let b=pair[1].as_u64()?;if a>15||b>15{return None} pixels.push(((a<<4)|b) as u8);}
 let colors=bundle["palette"].as_array()?;if colors.len()!=16{return None}
 let mut palette=[[0;3];16];
 for (i,c) in colors.iter().enumerate(){let hex=c.as_str()?.strip_prefix('#')?;if hex.len()!=6||!hex.is_ascii(){return None}
 for j in 0..3{palette[i][j]=u8::from_str_radix(&hex[j*2..j*2+2],16).ok()?;}}
 Some(Frame{pixels,palette})
}
fn custom(slot:&str)->Option<&'static Frame>{
 #[cfg(target_os = "none")]
 {
  let _ = slot;
  return None;
 }
 #[cfg(not(target_os = "none"))]
 {
 static ART:OnceLock<HashMap<String,Frame>>=OnceLock::new();
 ART.get_or_init(||{
 let raw = crate::studio_preview_resources::pixel_library();
 if raw.trim() == r#"{"version":1,"tilesets":[]}"# {
  return HashMap::new();
 }
 let doc:Value=serde_json::from_str(raw).expect("Studio pixel library");
 let mut out=HashMap::new();
 for b in doc["tilesets"].as_array().into_iter().flatten(){for (slot,key) in b["window_frames"].as_object().into_iter().flatten(){
 if let Some(frame)=key.as_str().and_then(|key|decode(b,slot,key)){out.insert(slot.clone(),frame);}}}out
 }).get(slot)
 }
}
pub fn field(signpost:bool)->(&'static [u8],usize,&'static [[u8;3];16]){
 let slot=if signpost{"signpost"}else{"dialogue"};let width=if signpost{40}else{48};
 if let Some(f)=custom(slot){return (&f.pixels,width,&f.palette)}
 if signpost{(crate::text_window_gen::SIGNPOST_TILES,width,&crate::text_codes::SIGNPOST_PALETTE)}
 else{(crate::text_window_gen::MENU_MESSAGE_TILES,width,&crate::text_codes::WINDOW_PALETTE)}
}
/// Standard border shared by the map banner and save statistics window.
pub fn standard()->(&'static [u8],&'static [[u8;3];16]){
 const PALETTE:[[u8;3];16]={let mut p=[[0;3];16];p[1]=[255,255,255];p[11]=[206,214,214];p[13]=[99,115,123];p};
 if let Some(f)=custom("standard"){return (&f.pixels,&f.palette)}
 (crate::text_window_gen::STD_TILES,&PALETTE)
}
pub fn user(index:usize)->(&'static [u8],&'static [[u8;3];16]){
 let index=index%10;
 #[cfg(not(target_os = "none"))]
 if let Some(f)=custom(&format!("user_{}",index+1)){return (&f.pixels,&f.palette)}
 (&crate::text_window_gen::USER_FRAME_TILES[index*288..][..288],&crate::text_window_gen::USER_FRAME_PALETTES[index])
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn packed_indices_and_palette_are_preserved(){
 for slot in ["standard","dialogue","signpost","user_1","user_10"]{let (w,h)=dimensions(slot).unwrap();
 let b=serde_json::json!({"palette":vec!["#123456";16],"sprites":[{"id":"art","width":w,"height":h,"frames":[(0..w*h).map(|i|i%16).collect::<Vec<_>>()]}]});
 let f=decode(&b,slot,"art").unwrap();assert_eq!(f.pixels.len(),w*h/2);assert_eq!(f.pixels[0],0x01);assert_eq!(f.pixels[7],0xef);assert_eq!(f.palette[15],[0x12,0x34,0x56]);
 let mut invalid=b;invalid["sprites"][0]["frames"][0][0]=serde_json::json!(16);assert!(decode(&invalid,slot,"art").is_none());
 }
 assert!(dimensions("user_11").is_none());
 }
}
