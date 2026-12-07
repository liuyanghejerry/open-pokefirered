//! Editable new-game introduction portraits.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
fn decode(doc:&Value)->HashMap<String,Vec<u8>>{
 let mut out=HashMap::new();
 for b in doc["tilesets"].as_array().into_iter().flatten(){
  for (slot,ids) in b["intro_portraits"].as_object().into_iter().flatten(){
   if !["oak","red","leaf"].contains(&slot.as_str()){continue}
   let Some(ids)=ids.as_array().filter(|ids|!ids.is_empty()&&ids.len()<=13) else{continue};
   let layers:Option<Vec<_>>=ids.iter().map(|id|crate::studio_battle_art::render_prefab(b,id.as_str()?,64,96)).collect();
   let Some(layers)=layers else{continue};let mut pixels=vec![0;64*96*4];
   for layer in layers{for (dst,src) in pixels.chunks_exact_mut(4).zip(layer.chunks_exact(4)){if src[3]!=0{dst.copy_from_slice(src);}}}
   out.insert(slot.clone(),pixels);
  }
 }out
}
fn custom(slot:&str)->Option<&'static [u8]>{
 #[cfg(target_os = "none")]
 {
  let _ = slot;
  return None;
 }
 #[cfg(not(target_os = "none"))]
 {
 static ART:OnceLock<HashMap<String,Vec<u8>>>=OnceLock::new();
 ART.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library"))).get(slot).map(Vec::as_slice)
 }
}

pub fn portrait(slot:&str)->&'static [u8]{
 if let Some(pixels)=custom(slot){return pixels}
 match slot {"oak"=>crate::intro_gen::OAK_PIC,"red"=>crate::intro_gen::RED_PIC,"leaf"=>crate::intro_gen::LEAF_PIC,_=>&[]}
}
