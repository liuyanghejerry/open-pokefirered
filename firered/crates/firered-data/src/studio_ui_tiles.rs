//! Native-numbered UI tiles and palette banks authored in Studio.
use serde_json::Value;
use std::{collections::HashMap,sync::OnceLock};
struct Bank {tiles:Vec<u8>,palette:Vec<u8>,maps:HashMap<String,Vec<u8>>,packed:Vec<u8>}
fn decode(bundle:&Value,slot:&str,ids:&Value)->Option<Bank>{
 let (count,banks)=match slot{"field_streaks_outdoors"=>(16,1),"field_streaks_indoors"=>(4,1),"ferry_water"=>(48,1),"hatch_trade"=>(160,4),"battle_healthbox_colors"=>(1,1),"battle_message_colors"=>(1,2),"party"=>(64,11),"summary"=>(512,7),"learn_move"=>(32,1),"learn_move_sprites"=>(12,1),"menu_info"=>(256,2),"trainer_card_0"|"trainer_card_1"|"trainer_card_2"|"trainer_card_3"|"trainer_card_4"=>(224,6),_=>return None};
 let ids=ids.as_array()?;if ids.len()!=count{return None}
 let source=bundle["tiles"].as_array()?;
 let mut tiles=Vec::with_capacity(count*64);
 for id in ids {
  let id=id.as_str()?;let t=source.iter().find(|t|t["id"].as_str()==Some(id))?;
  let pixels=t["pixels"].as_array()?;if pixels.len()!=64{return None}
  for p in pixels {let n=p.as_u64()?;if n>15{return None}tiles.push(n as u8);}
 }
 let extras=bundle["extra_palettes"].as_array()?;if extras.len()+1!=banks{return None}
 let mut palette=Vec::with_capacity(banks*64);
 for colors in std::iter::once(&bundle["palette"]).chain(extras.iter()) {
  let colors=colors.as_array()?;if colors.len()!=16{return None}
  for c in colors {
   let c=c.as_str()?.strip_prefix('#')?;if c.len()!=6||!c.is_ascii(){return None}
   for i in 0..3{palette.push(u8::from_str_radix(&c[i*2..i*2+2],16).ok()?);}
   palette.push(255);
  }
 }
 let mut maps=HashMap::new();
 for (name,entries) in bundle["ui_tilemaps"][slot].as_object().into_iter().flatten(){
  let size=match (slot,name.as_str()) {("field_streaks_outdoors"|"field_streaks_indoors","banner")=>320,("ferry_water","wb_tilemap"|"eb_tilemap")=>1024,("hatch_trade","shadow")=>2048,(s,"front"|"bg") if s.starts_with("trainer_card_")=>600,("party"|"learn_move","bg_map")=>1024,("summary","page_moves_map")=>1024,("summary","page_info_map"|"page_skills_map"|"page_moves_info_map")=>640,_=>return None};
  let entries=entries.as_array()?;if entries.len()!=size{return None}
  let mut raw=Vec::with_capacity(size*2);
  for e in entries{let e=e.as_u64()?;if e>65535||(e&1023)>=count as u64||(e>>12)>=banks as u64{return None}raw.extend_from_slice(&(e as u16).to_le_bytes());}
  maps.insert(name.clone(),raw);
 }
 let packed=tiles.chunks_exact(2).map(|p|(p[0]<<4)|p[1]).collect();
 Some(Bank{tiles,palette,maps,packed})
}
#[cfg(not(target_os = "none"))]
fn bank(slot:&str)->Option<&'static Bank>{
 static BANKS:OnceLock<HashMap<String,Bank>>=OnceLock::new();
 BANKS.get_or_init(||{
  let doc:Value=serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library");
  let mut result=HashMap::new();
  for b in doc["tilesets"].as_array().into_iter().flatten(){
   for (slot,ids) in b["ui_tile_banks"].as_object().into_iter().flatten(){
    if let Some(bank)=decode(b,slot,ids){result.insert(slot.clone(),bank);}
   }
  }result
 }).get(slot)
}
#[cfg(target_os = "none")]
fn bank(_slot:&str)->Option<&'static Bank>{None}
pub(crate) fn packed(slot:&str)->Option<&'static [u8]>{bank(slot).map(|b|b.packed.as_slice())}
pub(crate) fn tiles(slot:&str)->Option<&'static [u8]>{bank(slot).map(|b|b.tiles.as_slice())}
pub(crate) fn palette(slot:&str)->Option<&'static [u8]>{bank(slot).map(|b|b.palette.as_slice())}
pub(crate) fn layout(slot:&str,name:&str)->Option<&'static [u8]>{bank(slot)?.maps.get(name).map(Vec::as_slice)}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn indexed_tiles_and_palette_banks_preserve_native_positions(){
  for (slot,count,banks) in [("battle_healthbox_colors",1,1),("battle_message_colors",1,2),("party",64,11),("summary",512,7),("trainer_card_0",224,6),("learn_move",32,1),("learn_move_sprites",12,1),("menu_info",256,2)]{
   let tiles:Vec<_>=(0..count).map(|i|serde_json::json!({"id":format!("t{i}"),"pixels":vec![i%16;64]})).collect();
   let ids:Vec<_>=(0..count).rev().map(|i|format!("t{i}")).collect();
   let palettes:Vec<_>=(0..banks).map(|i|vec![format!("#{i:02x}3456");16]).collect();
   let b=serde_json::json!({"tiles":tiles,"palette":palettes[0],"extra_palettes":palettes[1..]});
   let result=decode(&b,slot,&serde_json::json!(ids)).unwrap();
   for i in 0..count{assert_eq!(result.tiles[i*64],((count-1-i)%16) as u8);assert_eq!(result.packed[i*32],(((count-1-i)%16)*17) as u8);}
   for i in 0..banks{assert_eq!(&result.palette[i*64..i*64+4],&[i as u8,0x34,0x56,255]);}
   assert!(decode(&b,slot,&serde_json::json!(["missing"])).is_none());
   if slot=="battle_healthbox_colors" || slot=="battle_message_colors" || slot=="learn_move_sprites" || slot=="menu_info" {continue}
   let name=if slot=="party"||slot=="learn_move"{"bg_map"}else if slot=="summary"{"page_info_map"}else{"front"};let size=if slot=="party"||slot=="learn_move"{1024}else if slot=="summary"{640}else{600};
   let entry=3|(1<<10)|((banks-1)<<12);let mut with_map=b.clone();
   with_map["ui_tilemaps"]=serde_json::json!({slot:{name:vec![entry;size]}});
   let mapped=decode(&with_map,slot,&serde_json::json!(ids)).unwrap();
   assert_eq!(mapped.maps[name].len(),size*2);
   assert_eq!(&mapped.maps[name][..2],&(entry as u16).to_le_bytes());
   with_map["ui_tilemaps"][slot][name][0]=serde_json::json!(banks<<12);
   assert!(decode(&with_map,slot,&serde_json::json!(ids)).is_none());

  }
 }
}
