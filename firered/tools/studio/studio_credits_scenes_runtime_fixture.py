"""Cross-check saved scene configuration against the real credits compositor."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_credits_runtime_fixture as staff
import studio_credits_scenes as scenes

def expected(studio,output):
 value=studio.read_record('credits-scenes','overview')['value'];(output/'expected-playback.json').write_text(json.dumps(value))
 staff.expected(studio,output);pages=studio.read_record('credits','overview')['value']['pages'];frames=[];seen=set();grounds=set()
 for page in range(len(pages)):
  scene,ordinal=scenes.select(value,page);ticks=[0]
  if scene and scene['sprite'] not in seen:
   seen.add(scene['sprite'])
   if scene['sprite'] in ('player_male','player_female','rival'):ticks=list(range(0,scene['frame_ticks']*7,scene['frame_ticks']))
   ticks.extend([255,4294967295])
  if scene:
   ground=scene['ground']
   if ground=='cycle':ground=['city','dirt','grass'][ordinal%3]
   if ground!='none' and ground not in grounds and value['scroll_speed']:
    grounds.add(ground);ticks.extend((8*f+value['scroll_speed']-1)//value['scroll_speed'] for f in range(9))
  for tick in dict.fromkeys(ticks):
   name=f'scene-{page}-{tick}';(output/(name+'.rgba')).write_bytes(scenes.frame(studio,value,page,tick).tobytes());frames.append(dict(page=page,tick=tick,name=name))
 (output/'frames.json').write_text(json.dumps(frames))

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_credits_scenes {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0))}
 fn tick(g:&mut FireRedGame,b:Option<GbButton>){let mut input=InputState::new();input.begin_frame();if let Some(b)=b{input.press(b);}g.update(&input);}
 #[test] fn saved_config_and_full_composites_match_editor_preview_at_scene_and_pose_boundaries(){
  let cfg:firered_data::credits::CreditsPlayback=serde_json::from_slice(&std::fs::read(out().join("expected-playback.json")).unwrap()).unwrap();assert_eq!(firered_data::credits::playback(),&cfg);
  let cases:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(out().join("frames.json")).unwrap()).unwrap();
  for c in cases{let page=c["page"].as_u64().unwrap()as usize;let clock=c["tick"].as_u64().unwrap()as u32;let name=c["name"].as_str().unwrap();let mut fb=canvas();CreditsScreen{timeline:None,page,frame:0,scroll:clock}.draw(&mut fb);
   let expected=std::fs::read(out().join(format!("{name}.rgba"))).unwrap();let text=std::fs::read(out().join(format!("text-{page}.rgba"))).unwrap();let mut checked=0;
   for p in 0..240*160{if text[p*4+3]!=0{continue}assert_eq!(&fb.data[p*4..p*4+4],&expected[p*4..p*4+4],"{name}: {},{}",p%240,p/240);checked+=1;}assert!(checked>30000);
   if clock==0&&page<14{fb.save_png(&out().join(format!("{name}.png"))).unwrap();}
  }
 }
 #[test] fn configured_staff_and_copyright_timing_then_skip_and_return(){
  let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(out().join("expected-playback.json")).unwrap()).unwrap();let hold=expected["page_frames"].as_u64().unwrap();let copyright=expected["copyright_frames"].as_u64().unwrap();let mut g=FireRedGame::new("PalletTown").unwrap();g.credits=Some(CreditsScreen::new());let count=firered_data::credits::pages().len();
  if count>0{for _ in 1..hold{tick(&mut g,None);}assert_eq!(g.credits.as_ref().unwrap().page,0);tick(&mut g,None);assert_eq!(g.credits.as_ref().unwrap().page,1);for _ in 1..count{tick(&mut g,Some(GbButton::A));}}
  assert_eq!(g.credits.as_ref().unwrap().page,count);for _ in 1..copyright{tick(&mut g,None);}assert_eq!(g.credits.as_ref().unwrap().page,count);tick(&mut g,None);assert_eq!(g.credits.as_ref().unwrap().page,count+1);
  let mut fb=canvas();g.draw(&mut fb);assert_eq!(fb.data,firered_data::credits_image("credits_the_end").unwrap().pixels);tick(&mut g,Some(GbButton::B));assert!(g.credits.is_none());let before=g.actor.tile();crate::debug_proto::run_script(&mut g,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(g.actor.tile(),before);g.draw(&mut fb);fb.save_png(&out().join("field-return.png")).unwrap();
 }
}
'''
