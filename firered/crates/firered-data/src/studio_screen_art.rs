//! Optional composited screen artwork from the pixel library.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
fn decode(doc:&Value)->HashMap<String,Vec<u8>>{
 let mut out=HashMap::new();
 for b in doc["tilesets"].as_array().into_iter().flatten(){
  for (slot,ids) in b["screen_layers"].as_object().into_iter().flatten(){
   let (w,h)=match slot.as_str(){"credits_circle"=>(160,160),"credits_the_end"=>(240,160),"credits_copyright"=>(240,160),"credits_ground_city"=>(64,256),"credits_ground_dirt"=>(64,256),"credits_ground_grass"=>(64,256),"credits_scene_white_circle"=>(64,128),"credits_scene_pokeball"=>(128,128),"credits_scene_charizard_1"=>(80,80),"credits_scene_charizard_2"=>(96,112),"credits_scene_blastoise_1"=>(80,80),"credits_scene_blastoise_2"=>(80,96),"credits_scene_venusaur_1"=>(80,80),"credits_scene_venusaur_2"=>(96,80),"credits_scene_pikachu_1"=>(80,80),"credits_scene_pikachu_2"=>(96,96),"credits_scene_player_male"=>(64,384),"credits_scene_player_female"=>(64,384),"credits_scene_rival"=>(64,384),s if s.strip_prefix("move_bg_").and_then(|n|n.parse::<u8>().ok()).is_some_and(|n|n<27 && s==format!("move_bg_{n}"))=>(240,112),"battle_textbox"|"evolution_bg"|"berry_pouch_bg"|"bag_bg"|"item_pc_bg"|"storage_bg"=>(240,160),s if crate::mail::ART_SLOTS.contains(&s)=>(240,160),s if s.strip_prefix("storage_wallpaper_").is_some_and(|name|crate::wallpapers::NAMES.contains(&name))=>(160,144),"storage_pattern"=>(32,32),"storage_panel"=>(64,16),"berry_pouch_sprite"|"bag_sprite"=>(64,64),_=>continue};
   let Some(ids)=ids.as_array().filter(|ids|!ids.is_empty()&&ids.len()<=13) else{continue};
   let layers:Option<Vec<_>>=ids.iter().map(|id|crate::studio_battle_art::render_prefab(b,id.as_str()?,w,h)).collect();
   let Some(layers)=layers else{continue};let mut pixels=vec![0;w*h*4];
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

