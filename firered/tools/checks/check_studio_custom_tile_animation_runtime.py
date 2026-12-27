"""Save actual reviewed animation art and exercise the real field dispatcher."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content
import studio_custom_tile_animation_fixture as fixture
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)] mod studio_authored_custom_tile_animation_runtime {
 use super::*;
 #[test] fn saved_custom_frames_sync_neighbours_without_animated_static_aliasing(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("expected.json")).unwrap()).unwrap();let mut g=FireRedGame::new("Custom_Animated_Tiles").unwrap();let map=g.map.name();let actor=g.actor.tile();let flags=g.story_flags.clone();let original=g.map.tile(0).unwrap().to_owned();
  assert!(g.events.connections.iter().any(|c|c.map_name.as_deref()==Some("Custom_Animated_Neighbour")));let a=&expected["Custom_Animated_Tiles"]["animation"];let key=a["key"].as_str().unwrap();let cycle=a["period"].as_u64().unwrap()*a["frames"].as_array().unwrap().len()as u64;let period=a["period"].as_u64().unwrap();let phase=a["phase"].as_u64().unwrap();let first=if phase==0{period}else{phase};let mut frame=0;let mut writes=0;let mut shots=Vec::new();
  for tick in 1..=cycle*3 {
   g.tick_tileset_anims();let counter=tick%cycle;assert_eq!(g.tileset_anim_counters.get(key),Some(&(counter as u16)),"one clock tick regardless of neighbour count");
   if counter%period==phase {frame=counter/period;writes+=1;}
   for name in ["Custom_Animated_Tiles","Custom_Animated_Neighbour"]{
    let m=if name==map{&g.map}else{g.registry.find(name).unwrap()};let a=&expected[name]["animation"];assert_eq!(a["key"].as_str(),Some(key));let tid=a["tile"].as_u64().unwrap()as u16;let want=a["frames"][frame as usize].as_array().unwrap().iter().map(|i|i.as_u64().unwrap()as u8).collect::<Vec<_>>();assert_eq!(&m.tile(tid).unwrap()[..],want,"{name} tick{tick}");
    let id=expected[name]["static_tile"].as_u64().unwrap()as u16;let pixels=expected[name]["static_pixels"].as_array().unwrap().iter().map(|i|i.as_u64().unwrap()as u8).collect::<Vec<_>>();assert_ne!(tid,id);assert_eq!(&m.tile(id).unwrap()[..],pixels,"static twin changed in {name}");
   }
   if [first,first+period,first+2*period].contains(&tick){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("field-{tick}.png"))).unwrap();shots.push(fb.data);}
  }
  assert_eq!(writes,a["frames"].as_array().unwrap().len()*3);assert_ne!(shots[0],shots[1]);assert_ne!(shots[1],shots[2]);assert_eq!(g.map.tile(0).unwrap(),&original);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),actor);assert_eq!(g.story_flags,flags);
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--job',type=Path,required=True);p.add_argument('--context',type=Path,required=True);p.add_argument('--manual',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);job=json.loads(a.job.read_text());context=json.loads(a.context.read_text())
 with tempfile.TemporaryDirectory(prefix='studio-terrain-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=root
  try:
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   if a.manual:content.save_batch(content.preview(dict(operations=[fixture.op('assets.replace',fixture.BUNDLE,value=json.loads(a.manual.read_text()))]))['drafts'])
   content.save_batch(content.preview(dict(operations=fixture.map_operations()))['drafts']);expected={}
   for name in [fixture.MAP,fixture.NEIGHBOUR]:
    layer=studio.studio_layouts.entry(root,name);graphics=layer['graphics'];animation=graphics['animations'][0];compiled=studio.studio_assets.compile_mounts(studio.map_info(name),layer.get('extra',[]),layer['custom_tilesets']);pack=compiled['packs'][0];mtid=pack['metatiles']['static_twin'];tile=compiled['metatiles'][mtid-compiled['start']]['entries'][0]&1023;native_count=len(studio.map_info(name)['tiles'].read_bytes())//64;pixels=graphics['tiles'][tile-native_count] if tile>=native_count else list(studio.map_info(name)['tiles'].read_bytes()[tile*64:(tile+1)*64]);expected[name]=dict(animation=animation,static_tile=tile,static_pixels=pixels)
   (out/'expected.json').write_text(json.dumps(expected));(out/'map-plan.json').write_text(json.dumps(dict(operations=fixture.map_operations())))
   target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_authored_custom_tile_animation_runtime','--','--nocapture'],env={**os.environ,'STUDIO_DIALOGUE_OUTPUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=result.returncode==0,actual_codex_proposal_saved_unchanged=True,manual_followup=bool(a.manual),source_assets_unchanged=True,scope='Saved exact actual-Codex custom tile frames/timing; deterministic tool-created two-map mounted scene. Real field dispatcher three complete cycles, shared neighbour clocks, static-twin isolation and actual field PNGs; unchanged native tile/actor/story.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
