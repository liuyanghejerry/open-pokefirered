//! Headless, disposable rendering of a validated Studio program using the real battle renderer.
use std::{collections::HashMap,hash::{Hash,Hasher},io::{self,Read},path::PathBuf};
use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
use firered_app::{battle::Battle,double_battle::DoubleBattle,move_anim::MoveAnim};
use firered_data::{move_anims::MoveAnimsDb,Mon,Pokedex,GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT};
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
 let out=PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
 let mut input=String::new();io::stdin().take(128*1024*1024).read_to_string(&mut input)?;
 let request:serde_json::Value=serde_json::from_str(&input)?;
 if request["kind"]=="field" {return field(&request,&out);}
 let db: &'static MoveAnimsDb=Box::leak(Box::new(serde_json::from_value(request["db"].clone())?));
 let attacker=request["attacker"].as_u64().ok_or("attacker")? as usize;
 let target=request["target"].as_u64().ok_or("target")? as usize;
 let doubles=request["doubles"].as_bool().unwrap_or(false);
 if attacker>=if doubles {4}else{2}||target>=if doubles {4}else{2}{return Err("invalid actor slots".into());}
 let turn=request["turn"].as_u64().unwrap_or(0) as u32;
 let max_frames=request["max_frames"].as_u64().unwrap_or(1200).clamp(1,2000) as u32;
 if let Some(resources)=request.get("resources"){firered_data::studio_preview_resources::configure(resources.clone()).map_err(|e|io::Error::new(io::ErrorKind::InvalidInput,e))?;}
 let dex=Pokedex::shared();
 let species:[String;4]=if let Some(value)=request.get("species"){serde_json::from_value(value.clone())?}else{["CHARMANDER","RATTATA","PIDGEY","MEOWTH"].map(str::to_string)};
 let levels:[u8;4]=if let Some(value)=request.get("levels"){serde_json::from_value(value.clone())?}else{[25;4]};
 if species.iter().any(|s|s=="NONE"||dex.species(s).is_none())||levels.iter().any(|n|!(1..=100).contains(n)){return Err("invalid preview party".into());}
 let mons:Vec<Mon>=species.iter().enumerate().map(|(i,name)|Mon::new(dex,name,levels[i],&["TACKLE"])).collect();
 let mut animation=MoveAnim::new(db,"STUDIO_PREVIEW",attacker%2==0,target%2==0,turn).ok_or("preview entry missing")?;
 animation.species=[species[0].clone(),species[1].clone()];animation.move_power=request["power"].as_u64().unwrap_or(50).min(255) as u8;
 if doubles {animation.set_doubles(attacker,target,species.clone());}
 let mut single=Battle::new(dex,vec![mons[0].clone()],&species[1],levels[1],42);
 let mut double=DoubleBattle::new_trainer(dex,&[mons[0].clone(),mons[2].clone()],"","Preview",0,vec![mons[1].clone(),mons[3].clone()],42);
 if doubles {double.prepare_studio_animation_preview(animation,attacker,target);}else{single.prepare_studio_animation_preview(animation);}
 let mut fb=FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::BLACK);
 std::fs::create_dir_all(&out)?;let mut images=Vec::<String>::new();let mut indices=Vec::new();let mut seen=HashMap::<u64,usize>::new();
 let mut time=0;
 loop {
  if doubles {double.draw(&mut fb);}else{single.draw(&mut fb);}
  let mut hasher=std::collections::hash_map::DefaultHasher::new();fb.data.hash(&mut hasher);let hash=hasher.finish();
  let index=if let Some(index)=seen.get(&hash){*index}else{let index=images.len();let name=format!("frame_{index:04}.png");fb.save_png(&out.join(&name))?;images.push(name);seen.insert(hash,index);index};indices.push(index);
  let anim=if doubles {double.studio_preview_animation()}else{single.move_anim.as_mut().unwrap()};
  if anim.is_done()||time>=max_frames {break;}
  anim.tick();time+=1;
 }
 let anim=if doubles {double.studio_preview_animation()}else{single.move_anim.as_mut().unwrap()};
 let sfx:Vec<_>=anim.sfx_log.iter().map(|e|serde_json::json!({"frame":e.frame,"song":e.song,"pan":e.pan})).collect();
 let fallbacks:Vec<_>=anim.spawn_log.iter().filter(|s|s.default_lifetime).map(|s|s.name.clone()).collect();
 let terminated=anim.is_done();
 let actors=if doubles{vec![&double.player[0].mon,&double.enemy[0].mon,&double.player[1].mon,&double.enemy[1].mon]}else{vec![&single.player,&single.enemy]};
 let actors:Vec<_>=actors.iter().map(|m|serde_json::json!({"species":m.species,"display":m.display_name(),"level":m.level,"max_hp":m.max_hp})).collect();
 let result=serde_json::json!({"version":1,"width":240,"height":160,"actors":actors,"total_frames":time,"terminated":terminated,"frames":indices,"images":images,"sfx":sfx,"fallbacks":fallbacks,"renderer":"firered-app Battle/DoubleBattle + MoveAnim"});
 std::fs::write(out.join("meta.json"),serde_json::to_vec(&result)?)?;println!("{result}");Ok(())
}

fn field(request:&serde_json::Value,out:&std::path::Path)->Result<(),Box<dyn std::error::Error>>{
 let settings:firered_data::field_animation::Settings=serde_json::from_value(request["settings"].clone())?;
 firered_data::field_animation::configure_preview(settings).map_err(|e|io::Error::new(io::ErrorKind::InvalidInput,e))?;
 if let Some(resources)=request.get("resources"){firered_data::studio_preview_resources::configure(resources.clone()).map_err(|e|io::Error::new(io::ErrorKind::InvalidInput,e))?;}
 let species=request["species"].as_str().ok_or("species")?;
 if species=="NONE" || Pokedex::shared().species(species).is_none(){return Err("invalid preview species".into());}
 let indoor=request["indoor"].as_bool().ok_or("indoor")?;
 let max_frames=request["max_frames"].as_u64().unwrap_or(2000).clamp(1,2000) as u32;
 let mut game=firered_app::game::FireRedGame::studio_field_preview(indoor,species).ok_or("preview scene missing")?;
 let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
 std::fs::create_dir_all(out)?;let mut images=Vec::<String>::new();let mut frames=Vec::new();let mut seen=HashMap::<u64,usize>::new();let mut time=0;
 loop {
  game.draw(&mut fb);let mut hasher=std::collections::hash_map::DefaultHasher::new();fb.data.hash(&mut hasher);let hash=hasher.finish();
  let index=if let Some(i)=seen.get(&hash){*i}else{let i=images.len();let name=format!("frame_{i:04}.png");fb.save_png(&out.join(&name))?;images.push(name);seen.insert(hash,i);i};frames.push(index);
  if !game.studio_field_running()||time>=max_frames{break;}
  game.studio_field_tick();time+=1;
 }
 let result=serde_json::json!({"version":1,"width":240,"height":160,"total_frames":time,"terminated":!game.studio_field_running(),"frames":frames,"images":images,"sfx":[],"fallbacks":[],"renderer":"firered-app FireRedGame show-mon draw/tick","scene":{"indoor":indoor,"species":species},"actor":{"species":game.party[0].species,"display":game.party[0].display_name(),"level":game.party[0].level,"max_hp":game.party[0].max_hp}});
 std::fs::write(out.join("meta.json"),serde_json::to_vec(&result)?)?;println!("{result}");Ok(())
}
