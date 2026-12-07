//! Optional composited title layers from the pixel library.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
fn decode(doc:&Value)->HashMap<String,Vec<u8>>{
 let mut out=HashMap::new();
 for b in doc["tilesets"].as_array().into_iter().flatten(){
  for (slot,ids) in b["title_layers"].as_object().into_iter().flatten(){
   if !["box","logo","field","copyright"].contains(&slot.as_str()){continue}
   let Some(ids)=ids.as_array().filter(|ids|!ids.is_empty()&&ids.len()<=13) else{continue};
   let layers:Option<Vec<_>>=ids.iter().map(|id|crate::studio_battle_art::render_prefab(b,id.as_str()?,256,160)).collect();
   let Some(layers)=layers else{continue};let mut pixels=vec![0;256*160*4];
   for layer in layers{for (dst,src) in pixels.chunks_exact_mut(4).zip(layer.chunks_exact(4)){if src[3]!=0{dst.copy_from_slice(src);}}}
   out.insert(slot.clone(),pixels);
  }
 }out
}
pub fn layer(slot:&str)->Option<&'static [u8]>{
 #[cfg(target_os = "none")]
 { let _ = slot; return None; }
 #[cfg(not(target_os = "none"))]
 {
  static ART:OnceLock<HashMap<String,Vec<u8>>>=OnceLock::new();
  ART.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library"))).get(slot).map(Vec::as_slice)
 }
}

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn transparent_layers_compose_in_order_and_bad_binding_is_ignored(){
  let mut base=vec![1;64];base[0]=0;
  let mut top=vec![0;64];top[0]=2;
  let b=serde_json::json!({"palette":["#000000","#123456","#abcdef"],
   "tiles":[{"id":"base","pixels":base},{"id":"top","pixels":top}],
   "metatiles":[{"id":"a","tiles":[{"tile":"base"},null,null,null,null,null,null,null]},{"id":"b","tiles":[{"tile":"top"},null,null,null,null,null,null,null]}],
   "prefabs":[{"id":"a","width":16,"height":10,"cells":vec!["a";160]},{"id":"b","width":16,"height":10,"cells":vec!["b";160]}],
   "title_layers":{"box":["a","b"],"logo":["missing"]}});
  let result=decode(&serde_json::json!({"tilesets":[b]}));let pixels=&result["box"];
  assert_eq!(&pixels[..4],&[0xab,0xcd,0xef,255]);assert_eq!(&pixels[4..8],&[0x12,0x34,0x56,255]);
  assert_eq!(&pixels[8*4..9*4],&[0,0,0,0]);assert!(!result.contains_key("logo"));
 }
}
