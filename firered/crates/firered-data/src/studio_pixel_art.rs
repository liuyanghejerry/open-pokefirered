//! Generic saved pixel-editor sprite frames, independent of gameplay identities.
#[cfg(any(test, not(target_os = "none")))]
use serde_json::Value;
#[cfg(any(test, not(target_os = "none")))]
use std::collections::HashMap;
#[cfg(not(target_os = "none"))]
use std::sync::OnceLock;
#[cfg(any(test, not(target_os = "none")))]
struct Sprite{width:u32,height:u32,fps:u32,frames:Vec<Vec<u8>>}
#[cfg(any(test, not(target_os = "none")))]
fn decode(doc:&Value)->HashMap<String,Sprite>{
 let mut out=HashMap::new();
 for b in doc["tilesets"].as_array().into_iter().flatten(){
  let Some(id)=b["id"].as_str() else{continue};
  let colors:Option<Vec<[u8;4]>>=b["palette"].as_array().filter(|p|p.len()==16).and_then(|p|p.iter().enumerate().map(|(i,c)|{
   let h=c.as_str()?.strip_prefix('#')?;if h.len()!=6||!h.is_ascii(){return None}
   Some([u8::from_str_radix(&h[..2],16).ok()?,u8::from_str_radix(&h[2..4],16).ok()?,u8::from_str_radix(&h[4..],16).ok()?,if i==0{0}else{255}])
  }).collect());let Some(colors)=colors else{continue};
  for s in b["sprites"].as_array().into_iter().flatten(){
   let Some(name)=s["id"].as_str() else{continue};let(w,h,fps)=(s["width"].as_u64().unwrap_or(0),s["height"].as_u64().unwrap_or(0),s["fps"].as_u64().unwrap_or(6));
   let Some(frames)=s["frames"].as_array() else{continue};
   if !(8..=128).contains(&w)||!(8..=128).contains(&h)||!(1..=30).contains(&fps)||!(1..=64).contains(&frames.len())||w*h*frames.len()as u64>262144{continue}
   let frames:Option<Vec<Vec<u8>>>=frames.iter().map(|f|{let p=f.as_array().filter(|p|p.len()==(w*h)as usize)?;let rgba:Option<Vec<_>>=p.iter().map(|i|colors.get(i.as_u64().filter(|i|*i<16)? as usize).copied()).collect();Some(rgba?.into_iter().flatten().collect())}).collect();
   if let Some(frames)=frames{out.insert(format!("asset:{id}/{name}"),Sprite{width:w as u32,height:h as u32,fps:fps as u32,frames});}
  }
 }
 out
}
#[cfg(any(test, not(target_os = "none")))]
fn selected(sprite:&Sprite,frame:i32,clock:u32)->Option<&[u8]>{
 let index=if frame==-1{clock as u64*sprite.fps as u64/60%sprite.frames.len()as u64}else{usize::try_from(frame).ok()? as u64};sprite.frames.get(index as usize).map(Vec::as_slice)
}
pub fn frame(source:&str,frame:i32,clock:u32)->Option<(u32,u32,&'static [u8])>{
 #[cfg(target_os = "none")]
 {
  let _ = (source, frame, clock);
  return None;
 }
 #[cfg(not(target_os = "none"))]
 {
 static ART:OnceLock<HashMap<String,Sprite>>=OnceLock::new();let sprite=ART.get_or_init(||{
  let raw = crate::studio_preview_resources::pixel_library();
  if raw.trim() == r#"{"version":1,"tilesets":[]}"# { return HashMap::new(); }
  decode(&serde_json::from_str(raw).expect("Studio pixel library"))
 }).get(source)?;
 Some((sprite.width,sprite.height,selected(sprite,frame,clock)?))
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn arbitrary_rectangular_frames_preserve_palette_transparency_and_animation_clock(){
  let doc=serde_json::json!({"tilesets":[{"id":"Pack-A","palette":["#000000","#12abcd","#fedcba","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000"],"sprites":[{"id":"wide","width":17,"height":9,"fps":6,"frames":[vec![0;153],vec![1;153],vec![2;153]]}]}]});
  let map=decode(&doc);let s=&map["asset:Pack-A/wide"];assert_eq!((s.width,s.height),(17,9));assert_eq!(&selected(s,0,0).unwrap()[..4],&[0,0,0,0]);assert_eq!(&selected(s,1,0).unwrap()[..4],&[18,171,205,255]);assert_eq!(&selected(s,-1,20).unwrap()[..4],&[254,220,186,255]);assert_eq!(selected(s,-1,30),selected(s,0,0));assert!(selected(s,3,0).is_none());assert!(selected(s,-2,0).is_none());
 }
}
