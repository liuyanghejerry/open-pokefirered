//! Authored WAV resources share the game's song lookup and mixer inputs.
use crate::sfx::{SongName,RenderedSe,MusicLoop};
use serde::Deserialize;
use std::sync::OnceLock;
include!(concat!(env!("OUT_DIR"), "/studio_audio_files.rs"));
#[derive(Deserialize)]
struct Row {name:String,label:String,kind:String,id:u16,rate:u32,channels:u16,bits:u8,frames:u32,seconds:f32,loop_start_frame:u32,loop_frames:u32,bytes:u32}
#[derive(Deserialize)] struct Library{sounds:Vec<Row>}
struct LibraryData {names:Vec<SongName>,music:Vec<MusicLoop>,effects:Vec<RenderedSe>}
fn data()->&'static LibraryData{
 static DATA:OnceLock<LibraryData>=OnceLock::new();DATA.get_or_init(||{
  let raw = include_str!("../../../assets/editor/audio.json");
  if raw.trim() == "{\"version\":1,\"audio\":{},\"sounds\":[]}" {
   return LibraryData{names:Vec::new(),music:Vec::new(),effects:Vec::new()};
  }
  let lib:Library=serde_json::from_str(raw).expect("Studio audio library");
  let mut data=LibraryData{names:Vec::new(),music:Vec::new(),effects:Vec::new()};
  for r in lib.sounds {
   let bgm=r.kind=="bgm";
   let scaled = r.seconds * 60.0;
   let truncated = scaled as u32;
   let frames = if (truncated as f32) < scaled { truncated + 1 } else { truncated };
   data.names.push(SongName{id:r.id,name:Box::leak(r.name.clone().into_boxed_str()),label:Box::leak(r.label.clone().into_boxed_str()),rs_name:"",player:if bgm{0}else{1},priority:5,volume:127,reverb:0,voicegroup:0,frames});
   if bgm{data.music.push(MusicLoop{label:r.label,file:format!("{}.wav",r.name),name:r.name,id:r.id,rate:r.rate,bits:r.bits,channels:r.channels,frames:r.frames,seconds:r.seconds,loop_start_tick:0,loop_end_tick:0,loop_seconds:r.loop_frames as f32/r.rate as f32,loop_start_frame:r.loop_start_frame,loop_frames:r.loop_frames,tracks:0,notes:0,voicegroup:0,volume:127,bytes:r.bytes});}
   else {data.effects.push(RenderedSe{label:r.label,name:r.name,id:r.id,player:1,volume:127,voicegroup:0,rate:r.rate,bytes:r.bytes,samples:r.frames,seconds:r.seconds,peak:0,loops:false,loop_seconds:0.0,track_ticks:0,track_frames:frames,loop_ticks:0});}
  }
  data
 })
}
pub fn names()->&'static [SongName]{&data().names}
pub fn music()->&'static [MusicLoop]{&data().music}
pub fn effects()->&'static [RenderedSe]{&data().effects}
pub fn wav(label:&str)->Option<&'static [u8]>{let name=names().iter().find(|r|r.label==label)?.name;FILES.iter().find(|(key,_)|*key==name).map(|(_,raw)|*raw)}

/// Bind native song identities to authored samples without renumbering callers.
pub fn bound_source(name: &str) -> Option<&'static str> {
    let raw = include_str!("../../../assets/editor/audio-bindings.json");
    if raw.trim() == "{\"version\":1,\"bindings\":{}}" {
        return None;
    }
    #[derive(Deserialize)] struct Bindings { bindings: std::collections::HashMap<String,String> }
    static BINDINGS: OnceLock<Bindings> = OnceLock::new();
    BINDINGS.get_or_init(||serde_json::from_str(raw).expect("Studio audio bindings")).bindings.get(name).map(String::as_str)
}
