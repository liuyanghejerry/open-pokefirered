//! Player sheets supplied by the pixel editor, retaining native frame order.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
fn count(slot:&str)->Option<usize>{match slot{"walk"|"walk_female"=>Some(9),"surf"|"surf_female"=>Some(3),"field_move"|"field_move_female"=>Some(5),_=>None}}
fn render(bundle:&Value,key:&str,n:usize)->Option<Vec<u8>>{
 let s=bundle["sprites"].as_array()?.iter().find(|s|s["id"].as_str()==Some(key))?;
 if s["width"].as_u64()!=Some(16)||s["height"].as_u64()!=Some(32){return None}
 let frames=s["frames"].as_array()?;if frames.len()!=n{return None}
 let colors:Option<Vec<[u8;4]>>=bundle["palette"].as_array()?.iter().enumerate().map(|(i,c)|{
  let h=c.as_str()?.strip_prefix('#')?;if h.len()!=6||!h.is_ascii(){return None}
  Some([u8::from_str_radix(&h[..2],16).ok()?,u8::from_str_radix(&h[2..4],16).ok()?,u8::from_str_radix(&h[4..],16).ok()?,if i==0{0}else{255}])
 }).collect();let colors=colors?;let mut out=vec![0;n*16*32*4];
 for (f,frame) in frames.iter().enumerate(){let pixels=frame.as_array()?;if pixels.len()!=512{return None}
  for y in 0..32{for x in 0..16{let c=colors.get(pixels[y*16+x].as_u64()? as usize)?;let dst=(y*n*16+f*16+x)*4;out[dst..dst+4].copy_from_slice(c);}}
 }Some(out)
}
fn decode(doc:&Value)->HashMap<String,Vec<u8>>{
 let mut out=HashMap::new();for b in doc["tilesets"].as_array().into_iter().flatten(){
  for (slot,key) in b["player_sheets"].as_object().into_iter().flatten(){
   if let Some(raw)=count(slot).and_then(|n|key.as_str().and_then(|k|render(b,k,n))){out.insert(slot.clone(),raw);}
  }
 }out
}
pub(crate) fn sheet(slot:&str)->Option<&'static [u8]>{
 #[cfg(target_os = "none")]
 { let _ = slot; return None; }
 #[cfg(not(target_os = "none"))]
 {
  static ART:OnceLock<HashMap<String,Vec<u8>>>=OnceLock::new();
  ART.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library"))).get(slot).map(Vec::as_slice)
 }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn all_player_slots_preserve_frame_order_and_transparency(){
  for slot in ["walk","surf","field_move","walk_female","surf_female","field_move_female"]{let n=count(slot).unwrap();let frames=(0..n).map(|i|{let mut f=vec![i%2+1;512];f[i]=0;f}).collect::<Vec<_>>();
   let b=serde_json::json!({"palette":["#000000","#123456","#abcdef"],"sprites":[{"id":"hero","width":16,"height":32,"frames":frames}],"player_sheets":{slot:"hero"}});
   let doc=serde_json::json!({"tilesets":[b.clone()]});let decoded=decode(&doc);let raw=&decoded[slot];assert_eq!(raw.len(),n*512*4);
   let sheet=crate::maps::SpriteSheet::from_rgba(raw,n*16,32,16,32);
   for f in 0..n{assert_eq!(sheet.pixel(f,f,0).a,0);assert_eq!(sheet.pixel(f,15,31).r,if f%2==0{0x12}else{0xab});}
   let mut invalid=b;invalid["sprites"][0]["width"]=serde_json::json!(17);assert!(decode(&serde_json::json!({"tilesets":[invalid]})).is_empty());
  }
 }
}
