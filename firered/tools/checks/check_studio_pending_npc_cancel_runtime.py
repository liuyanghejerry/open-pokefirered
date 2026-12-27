"""Saved pending OW/script actors in actual native rendering and A-button interaction."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_map_composition as comp
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)]mod studio_pending_npc_cancel_runtime{
 use super::*;
 #[test]fn sibling_identity_and_dialogue_survive_pending_cancellation(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let events:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("events.json")).unwrap()).unwrap();let mut g=FireRedGame::new_internal("Custom_Live_Npc",false).unwrap();assert_eq!(g.npcs.len(),events["objects"].as_array().unwrap().len());assert_eq!(g.npcs.len(),1);assert_eq!(g.npcs[0].local_id_num,2);assert_eq!(g.npc_by_local_id_number(2),Some(0));assert_eq!(g.npc_by_local_id_number(1),None);assert_eq!(g.local_id_number("LOCALID_LIVE_1"),Some(2));g.teleport(18,16);g.camera.position.x=0.0;g.camera.position.y=0.0;g.map_banner=None;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join("actors.png")).unwrap();let expected=std::fs::read(out.join("preview.rgba")).unwrap();
  for(i,e)in events["objects"].as_array().unwrap().iter().enumerate(){let x=e["x"].as_i64().unwrap()as i32;let y=e["y"].as_i64().unwrap()as i32;assert_eq!(g.npcs[i].home,(x,y));assert!(g.npcs[i].sprite_name.starts_with("studio_"));for py in y*16-16..y*16+16{for px in x*16..x*16+16{let a=(py as usize*240+px as usize)*4;let b=(py as usize*320+px as usize)*4;assert_eq!(&fb.data[a..a+4],&expected[b..b+4],"NPC{i} {px},{py}");}}
   let mut actor=FireRedGame::new("Custom_Live_Npc").unwrap();crate::debug_proto::run_script(&mut actor,&format!("teleport {x},{}\ntap UP\ntap A\nstep 160\n",y+1)).unwrap();assert!(actor.dialogue.as_ref().unwrap().text().contains("Pending actor"));let mut text=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);actor.draw(&mut text);text.save_png(&out.join(format!("dialogue-{i}.png"))).unwrap();
  }
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);p.add_argument('--manual-events',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);job=json.loads((a.ai/'result.json').read_text());context=json.loads((a.ai/'context.json').read_text());seed=json.loads((a.ai/'fixture-plan.json').read_text())
 with tempfile.TemporaryDirectory(prefix='studio-pending-cancel-runtime-')as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets')
  for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  for name in ('tools','docs'):(root/name).symlink_to(original/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=root
  try:
   content.save_batch(content.preview(seed)['drafts']);p=content.preview(job['plan'],context);assert p['drafts']==job['proposal']['drafts'];content.save_batch(p['drafts'])
   if a.manual_events:
    record=content.read_target('events','Custom_Live_Npc');studio.save_record('events','Custom_Live_Npc',json.loads(a.manual_events.read_text()),record['revision'])
   events=studio.read_record('events','Custom_Live_Npc')['value'];layout=content.read_target('maps','Custom_Live_Npc')['value'];image=comp.decode(content.map_preview('Custom_Live_Npc',layout,events));image.save(out/'preview.png');(out/'preview.rgba').write_bytes(image.tobytes());(out/'events.json').write_text(json.dumps(events));target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with(out/'test.log').open('w')as log:r=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_pending_npc_cancel_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime'),'STUDIO_DIALOGUE_OUTPUT':str(out)},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=r.returncode==0,actual_model_proposal_saved_unchanged=True,manual_followup=bool(a.manual_events),source_assets_unchanged=True,scope='Saved direct creation from pending new/refined OW+script/text: surviving native field actor rectangle compared to preview, sparse object_id2 numeric/name handle resolution, locations and real A-button dialogue on the surviving NPC. Owned project only.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert r.returncode==0
if __name__=='__main__':main()
