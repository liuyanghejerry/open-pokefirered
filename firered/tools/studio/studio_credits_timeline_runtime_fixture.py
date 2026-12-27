"""Saved timeline pixels and actual command ownership/timing in the game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_credits_timeline_preview as preview

def expected(studio,output):
 value=studio.read_record('credits-timeline','overview')['value'];assert value['enabled'];(output/'expected-timeline.json').write_text(json.dumps(value));cases=[];resources=preview.Resources(studio)
 for index,c in enumerate(value['commands']):
  ticks=sorted({0,min(1,max(0,c['duration']-1)),max(0,c['duration']//2),max(0,c['duration']-1)})
  if c['kind']=='mon' and c.get('ring_mode')=='affine' and c.get('ring_affine_from')!=c.get('ring_affine_to') and c['duration']<=64:ticks=list(range(c['duration']))
  if c['kind']=='mon' and any(a.get('sprite','').startswith('asset:') and a.get('frame',0)==-1 for a in [c,*c.get('layers',[])]):ticks=sorted(set(ticks)|set(range(min(60,c['duration']))))
  moving=next((v for v in reversed(value['commands'][:index+1]) if v['kind']=='map'),{}).get('camera')
  if moving and c['kind'] in ('map','staff','wait') and c['duration']<=60:ticks=list(range(max(1,c['duration'])))
  if c['kind']=='closing' and c['wait']:ticks=[0,min(2,c['duration']-1)]
  for tick in ticks:
   for female in ([False,True] if c['kind'] in ('map','staff') or moving and c['kind']=='wait' else [False]):
    name=f'command-{index}-{tick}-{int(female)}';(output/(name+'.rgba')).write_bytes(preview.frame(studio,value,index,tick,female,resources=resources,check=False).tobytes());cases.append(dict(index=index,tick=tick,female=female,name=name))
 (output/'cases.json').write_text(json.dumps(cases))

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_credits_timeline {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK)}
 fn input(button:Option<GbButton>)->InputState{let mut i=InputState::new();i.begin_frame();if let Some(b)=button{i.press(b);}i}
 #[test] fn saved_commands_render_like_editor_for_maps_staff_mon_zoom_fades_and_endings(){
  let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(out().join("expected-timeline.json")).unwrap()).unwrap();assert_eq!(credits_timeline::config(),&expected);
  let cases:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(out().join("cases.json")).unwrap()).unwrap();
  for female in [false,true]{let mut screen=CreditsScreen::new_authored(female);assert!(screen.timeline.is_some());let mut time=0usize;
   for case in cases.iter().filter(|c|c["female"].as_bool()==Some(female)){
    let index=case["index"].as_u64().unwrap()as usize;let frame=case["tick"].as_u64().unwrap()as u32;
    while screen.timeline.as_ref().unwrap().index<index||(screen.timeline.as_ref().unwrap().index==index&&screen.timeline.as_ref().unwrap().frame<frame){
     let t=screen.timeline.as_ref().unwrap();let c=&expected["commands"][t.index];let skip=((c["kind"]=="wait"&&c["duration"]==0)||(c["kind"]=="closing"&&c["wait"]==true))&&t.index<index;
     assert!(screen.update(&input(skip.then_some(GbButton::A))));time+=1;assert!(time<5_000_000,"timeline stalled");
    }
    let t=screen.timeline.as_ref().unwrap();assert_eq!((t.index,t.frame),(index,frame));let mut fb=canvas();screen.draw(&mut fb);let name=case["name"].as_str().unwrap();let pixels=std::fs::read(out().join(format!("{name}.rgba"))).unwrap();
    for (p,(a,b)) in fb.data.chunks_exact(4).zip(pixels.chunks_exact(4)).enumerate(){assert_eq!(a,b,"{name}: {},{}",p%240,p/240);}
    if frame==0&&!female{fb.save_png(&out().join(format!("{name}.png"))).unwrap();}
   }
  }
 }
 #[test] fn saved_cry_cues_fire_once_at_the_authored_frame_and_draw_is_silent(){
  let expected=credits_timeline::config();let mut g=FireRedGame::new("PalletTown").unwrap();g.credits=Some(CreditsScreen::new_authored(false));
  let mut wanted=Vec::new();let mut got=Vec::new();let mut budget=0;
  while g.credits.is_some(){
   let t=g.credits.as_ref().unwrap().timeline.as_ref().unwrap();let c=&expected["commands"][t.index];
   if c["kind"]=="mon" && c["cry_species"].as_str().is_some_and(|s|s!="none") && t.frame==c["cry_frame"].as_u64().unwrap_or(0)as u32 {
    let species=c["cry_species"].as_str().unwrap();wanted.push((firered_data::cries::cry(species).unwrap().cry_id,g.sfx.frame()+1));
   }
   if t.frame==0 || (c["cry_species"].as_str().is_some_and(|s|s!="none") && t.frame==c["cry_frame"].as_u64().unwrap_or(0)as u32){let total=g.sfx.total();let mut fb=canvas();g.draw(&mut fb);g.draw(&mut fb);assert_eq!(g.sfx.total(),total,"render/preview cannot play sound");}
   let wait=(c["kind"]=="wait"&&c["duration"]==0)||(c["kind"]=="closing"&&c["wait"]==true);
   g.update(&input(wait.then_some(GbButton::A)));
   got.extend(g.sfx.fired_on(g.sfx.frame()).into_iter().filter(|e|e.source==crate::sfx::SfxSource::Cry).map(|e|{assert_eq!(e.volume,125);(e.id,e.frame)}));
   budget+=1;assert!(budget<100000);
  }
  assert_eq!(got,wanted,"one audible request for each saved cue, no repeats on redraw");
 }
 #[test] fn real_game_timeline_owns_input_does_not_enter_shot_maps_and_returns_to_field(){
  let mut g=FireRedGame::new("PalletTown").unwrap();let map=g.map.name();let tile=g.actor.tile();let flags=g.story_flags.clone();g.credits=Some(CreditsScreen::new_authored(false));assert!(g.credits.as_ref().unwrap().timeline.is_some());
  for _ in 0..12{g.update(&input(Some(GbButton::Down)));}assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert_eq!(g.story_flags,flags);
  let mut ticks=0;while g.credits.is_some(){g.update(&input(Some(GbButton::A)));ticks+=1;assert!(ticks<1024,"A should skip every finite or waiting command");}
  crate::debug_proto::run_script(&mut g,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(g.actor.tile(),tile);let mut fb=canvas();g.draw(&mut fb);fb.save_png(&out().join("field-return.png")).unwrap();
 }
}
'''
