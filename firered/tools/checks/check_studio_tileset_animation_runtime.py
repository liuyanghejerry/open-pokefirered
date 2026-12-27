"""Save actual reviewed animation art and exercise the real field dispatcher."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_terrain
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)] mod studio_authored_terrain_animation_runtime {
 use super::*;
 #[test] fn saved_frames_update_current_map_and_visible_connected_maps_at_original_cadence(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let expected:Vec<Vec<u8>>=serde_json::from_slice(&std::fs::read(out.join("frames.json")).unwrap()).unwrap();
  let mut g=FireRedGame::new("Route1").unwrap();let names=g.events.connections.iter().filter_map(|c|c.map_name.clone()).filter(|n|g.registry.find(n).is_some_and(|m|{let (p,s)=m.tileset_keys();p=="general"||s=="general"})).collect::<Vec<_>>();assert!(!names.is_empty());
  let mut frame=0;let mut cues=0;
  for counter in 1..=640 {g.tick_tileset_anims();let counter=counter%640;if counter%16==2{frame=(counter/16)%5;cues+=1;}
   // Before the first scheduled write, the map retains its base tiles.
   if cues==0{continue}
   for tile in 0..4 {let want=&expected[frame][tile*64..tile*64+64];assert_eq!(&g.map.tile((508+tile)as u16).unwrap()[..],want,"current c{counter} tile{tile}");for name in &names{assert_eq!(&g.registry.find(name).unwrap().tile((508+tile)as u16).unwrap()[..],want,"neighbour {name} c{counter} tile{tile}");}}
  }assert_eq!(cues,40);
 }
 #[test] fn saved_authored_flower_draws_in_actual_field_and_other_animation_stays_native(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let mut g=FireRedGame::new("Custom_Animation_Field").unwrap();let map=g.map.name();let tile=g.actor.tile();let flags=g.story_flags.clone();let mut shots=Vec::new();
  for counter in 1..=18 {g.tick_tileset_anims();if counter==2||counter==18 {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("field-{counter}.png"))).unwrap();shots.push(fb.data);}}
  assert_ne!(shots[0],shots[1]);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert_eq!(g.story_flags,flags);
  let raw=include_bytes!("../../../assets/tileset_anims.bin");let doc:serde_json::Value=serde_json::from_str(include_str!("../../../assets/tileset_anims.json")).unwrap();let water=doc["tilesets"]["general"]["anims"].as_array().unwrap().iter().find(|a|a["name"]=="Water_Current_LandWatersEdge").unwrap();let start=water["blob_offset"].as_u64().unwrap()as usize+water["frame_bytes"].as_u64().unwrap()as usize;let tid=water["tile_offset"].as_u64().unwrap()as u16;assert_eq!(&g.map.tile(tid).unwrap()[..],&raw[start..start+64]);
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--job',type=Path,required=True);p.add_argument('--context',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);job=json.loads(a.job.read_text());context=json.loads(a.context.read_text())
 with tempfile.TemporaryDirectory(prefix='studio-terrain-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=root
  try:
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts']);bundle=studio.studio_assets.read(root,'ai_flower_animation')['value'];sprite=bundle['sprites'][0];frames=sprite['frames'];w=sprite['width'];decoded=[[pixels[(tile//(w//8)*8+y)*w+tile%(w//8)*8+x] for tile in range(4) for y in range(8) for x in range(8)] for pixels in frames];(out/'frames.json').write_text(json.dumps(decoded))
   info=studio.map_info('PalletTown');entries,_=studio_terrain.definitions(info);flower=next(id for id,row in entries.items() if any(508<=(e&1023)<512 for e in row));content.save_batch(content.preview(dict(operations=[dict(tool='map.create',target='Custom_Animation_Field',args_json=json.dumps(dict(template='PalletTown',width=20,height=20,fill=0x3000|flower)))]))['drafts']);(out/'flower-metatile.json').write_text(json.dumps(dict(id=flower)))
   target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_authored_terrain_animation_runtime','--','--nocapture'],env={**os.environ,'STUDIO_DIALOGUE_OUTPUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=result.returncode==0,actual_codex_proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Saved actual-Codex Flower art in real field dispatcher:640 counters,40 writes, current and connected-map raw pixels, actual field PNGs, unchanged world/actor/story, native unbound water. Diagnostic flower-filled map was tool-created, not model-authored.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
