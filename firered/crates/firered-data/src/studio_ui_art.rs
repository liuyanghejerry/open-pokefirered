//! Editable UI icons in native sequential frame order.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
fn dimensions(slot:&str)->Option<(usize,usize,usize)>{
 match slot{"ferry_boat"=>Some((64,40,1)),"ferry_wake"=>Some((32,32,4)),"hatch_egg"=>Some((32,32,4)),"hatch_shards"=>Some((8,8,4)),"field_grass"=>Some((16,16,5)),"field_dust"=>Some((16,8,3)),"field_heal_ball"=>Some((8,8,1)),"field_heal_monitor"=>Some((32,16,4)),"field_hof_monitor"=>Some((16,16,4)),"field_streaks_outdoors"=>Some((8,8,16)),"field_streaks_indoors"=>Some((8,8,4)),"field_emotes"=>Some((16,16,15)),"battle_ball_poke"|"battle_ball_great"|"battle_ball_ultra"|"battle_ball_master"|"battle_ball_safari"|"battle_ball_net"|"battle_ball_dive"|"battle_ball_nest"|"battle_ball_repeat"|"battle_ball_timer"|"battle_ball_luxury"|"battle_ball_premier"=>Some((16,16,3)),"battle_ball_particles"=>Some((8,8,8)),"hp_bar_hp_text"=>Some((8,8,2)),"hp_bar_green"=>Some((8,8,9)),"exp_bar"=>Some((8,8,9)),"status_psn"=>Some((8,8,3)),"status_par"=>Some((8,8,3)),"status_slp"=>Some((8,8,3)),"status_frz"=>Some((8,8,3)),"status_brn"=>Some((8,8,3)),"hp_bar_yellow"=>Some((8,8,9)),"hp_bar_red"=>Some((8,8,9)),"hp_bar_left_border"=>Some((8,8,1)),"ball_party_summary"=>Some((8,8,4)),"ball_caught"=>Some((8,8,1)),"battle_back_red"=>Some((64,64,5)),"battle_back_leaf"=>Some((64,64,5)),"healthbox_opponent"=>Some((128,32,1)),"healthbox_player"=>Some((128,64,1)),"healthbox_doubles_player"=>Some((128,32,1)),"healthbox_doubles_opponent"=>Some((128,32,1)),"healthbox_safari"=>Some((128,64,1)),"party_summary_bar"=>Some((128,8,1)),"bag_swap"=>Some((16,16,2)),"red_arrow"=>Some((16,16,1)),"scroll_arrow"=>Some((16,16,4)),"enemy_mon_shadow"=>Some((32,8,1)),"storage_waveform"=>Some((16,8,7)),"storage_markings"=>Some((32,8,16)),"storage_cursor"=>Some((32,32,4)),"storage_shadow"=>Some((16,16,1)),"party_ball"=>Some((32,32,2)),"held_item"=>Some((8,8,2)),"status"=>Some((32,8,8)),
 "types"=>Some((32,12,18)),"caught"=>Some((12,12,1)),"keypad"=>Some((8,12,6)),_=>None}
}
fn render(bundle:&Value,key:&str,w:usize,h:usize,n:usize,cols:usize)->Option<Vec<u8>>{
 let s=bundle["sprites"].as_array()?.iter().find(|s|s["id"].as_str()==Some(key))?;
 if s["width"].as_u64()!=Some(w as u64)||s["height"].as_u64()!=Some(h as u64){return None}
 let frames=s["frames"].as_array()?;if frames.len()!=n{return None}
 let colors:Option<Vec<[u8;4]>>=bundle["palette"].as_array()?.iter().enumerate().map(|(i,c)|{
  let h=c.as_str()?.strip_prefix('#')?;if h.len()!=6||!h.is_ascii(){return None}
  Some([u8::from_str_radix(&h[..2],16).ok()?,u8::from_str_radix(&h[2..4],16).ok()?,u8::from_str_radix(&h[4..],16).ok()?,if i==0{0}else{255}])
 }).collect();let colors=colors?;let mut out=vec![0;n*w*h*4];
 for (f,frame) in frames.iter().enumerate(){let pixels=frame.as_array()?;if pixels.len()!=w*h{return None}
  for y in 0..h{for x in 0..w{let c=colors.get(pixels[y*w+x].as_u64()? as usize)?;let dst=((f/cols*h+y)*w*cols+f%cols*w+x)*4;out[dst..dst+4].copy_from_slice(c);}}
 }Some(out)
}
fn decode(doc:&Value)->HashMap<String,Vec<u8>>{
 let mut out=HashMap::new();for b in doc["tilesets"].as_array().into_iter().flatten(){
  for (slot,key) in b["ui_icons"].as_object().into_iter().flatten(){
   if let Some(raw)=dimensions(slot).and_then(|(w,h,n)|key.as_str().and_then(|k|render(b,k,w,h,n,1))){out.insert(slot.clone(),raw);}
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

// Preserve the palette index, even when two native entries have identical RGB.
// Healing pulses select indices, so rendering RGBA and re-quantizing loses logic.
fn decode_indexed(bundle:&Value,key:&str,slot:&str)->Option<(Vec<u8>,[[u8;3];16])>{
 let (w,h,n)=dimensions(slot)?;
 render(bundle,key,w,h,n,1)?;
 let colors=bundle["palette"].as_array()?;if colors.len()!=16{return None}
 let mut palette=[[0;3];16];
 for (i,c) in colors.iter().enumerate(){let hex=c.as_str()?.strip_prefix('#')?;
  for channel in 0..3{palette[i][channel]=u8::from_str_radix(&hex[channel*2..channel*2+2],16).ok()?;}
 }
 let sprite=bundle["sprites"].as_array()?.iter().find(|s|s["id"].as_str()==Some(key))?;
 let mut packed=Vec::with_capacity(w*h*n/2);
 for frame in sprite["frames"].as_array()?{let pixels=frame.as_array()?;
  for pair in pixels.chunks_exact(2){let a=pair[0].as_u64()?;let b=pair[1].as_u64()?;if a>15||b>15{return None}packed.push(((a<<4)|b) as u8);}
 }
 Some((packed,palette))
}
pub(crate) fn indexed(slot:&str)->Option<(&'static [u8],&'static [[u8;3];16])>{
 #[cfg(target_os = "none")]
 { let _ = slot; return None; }
 #[cfg(not(target_os = "none"))]
 {
  type Indexed=HashMap<String,(Vec<u8>,[[u8;3];16])>;
  static ART:OnceLock<Indexed>=OnceLock::new();
  ART.get_or_init(||{
   let doc:Value=serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library");
   let mut result=HashMap::new();for b in doc["tilesets"].as_array().into_iter().flatten(){
    for (slot,key) in b["ui_icons"].as_object().into_iter().flatten(){
     if (slot.starts_with("field_")&&slot!="field_emotes")||slot=="hatch_egg"||slot=="hatch_shards"||slot=="ferry_boat"||slot=="ferry_wake"{
      if let Some(art)=key.as_str().and_then(|key|decode_indexed(b,key,slot)){result.insert(slot.clone(),art);}
     }
    }
   }result
  }).get(slot).map(|(raw,pal)|(raw.as_slice(),pal))
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn field_indices_retain_duplicate_colors_and_reject_bad_values(){
  let mut palette=vec!["#112233";16];palette[0]="#ff00ef";
  let frames=vec![vec![1;64]];let mut b=serde_json::json!({"palette":palette,"sprites":[{"id":"a","width":8,"height":8,"frames":frames}]});
  b["sprites"][0]["frames"][0][0]=serde_json::json!(2);
  let (packed,pal)=decode_indexed(&b,"a","field_heal_ball").unwrap();
  assert_eq!(packed[0],0x21);assert_eq!(pal[1],pal[2]);assert_eq!(pal[0],[255,0,239]);
  b["sprites"][0]["frames"][0][0]=serde_json::json!(16);
  assert!(decode_indexed(&b,"a","field_heal_ball").is_none());
 }
 #[test]
 fn icon_frames_keep_native_order_and_transparency() {
  for slot in ["ferry_boat","ferry_wake","hatch_egg","hatch_shards","field_grass","field_dust","field_heal_ball","field_heal_monitor","field_hof_monitor","field_streaks_outdoors","field_streaks_indoors","field_emotes","battle_ball_poke","battle_ball_great","battle_ball_ultra","battle_ball_master","battle_ball_safari","battle_ball_net","battle_ball_dive","battle_ball_nest","battle_ball_repeat","battle_ball_timer","battle_ball_luxury","battle_ball_premier","battle_ball_particles","hp_bar_hp_text","hp_bar_green","exp_bar","status_psn","status_par","status_slp","status_frz","status_brn","hp_bar_yellow","hp_bar_red","hp_bar_left_border","ball_party_summary","ball_caught","battle_back_red","battle_back_leaf","healthbox_opponent","healthbox_player","healthbox_doubles_player","healthbox_doubles_opponent","healthbox_safari","party_summary_bar","bag_swap","red_arrow","scroll_arrow","enemy_mon_shadow","party_ball","held_item","status","types","caught","keypad","storage_waveform","storage_markings","storage_cursor","storage_shadow"] {
   let (w,h,n)=dimensions(slot).unwrap();
   let frames:Vec<_>=(0..n).map(|f|{let mut p=vec![f%2+1;w*h];p[f]=0;p}).collect();
   let bundle=serde_json::json!({"palette":["#000000","#123456","#abcdef"],"sprites":[{"id":"art","width":w,"height":h,"frames":frames}],"ui_icons":{slot:"art"}});
   let decoded=decode(&serde_json::json!({"tilesets":[bundle.clone()]}));
   let raw=&decoded[slot];assert_eq!(raw.len(),w*h*n*4);
   for f in 0..n {
    let cols=1;let offset=|x,y|((f/cols*h+y)*w*cols+f%cols*w+x)*4;
    assert_eq!(raw[offset(f%w,f/w)+3],0);
    assert_eq!(&raw[offset(w-1,h-1)..offset(w-1,h-1)+4],if f%2==0{&[0x12,0x34,0x56,255]}else{&[0xab,0xcd,0xef,255]});
   }
   let mut bad=bundle;bad["sprites"][0]["width"]=serde_json::json!(w+1);
   assert!(decode(&serde_json::json!({"tilesets":[bad]})).is_empty());
  }
 }
}
