"""Actual Codex clears cave placements and removes an unused mounted snapshot."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_cave_model as model
from check_studio_assistant_world import hashes
MAP='Johto_Azalea_SlowpokeWell_B1F';ASSET='custom_tile_lights'
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;model_root=model.ROOT;before=hashes(original)
 seed=original/'examples/studio-cave-mounted-assets/actual-ai';seed_job=json.loads((seed/'result.json').read_text());seed_context=json.loads((seed/'context.json').read_text())
 with tempfile.TemporaryDirectory(prefix='studio-unmount-ai-')as temp:
  root=Path(temp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'crates').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True);(root/'docs').symlink_to(original/'docs')
  for crate in(original/'crates').iterdir():
   if crate.name=='firered-data':shutil.copytree(crate,root/'crates'/crate.name)
   else:(root/'crates'/crate.name).symlink_to(crate)
  studio.ROOT=model.ROOT=root
  try:
   content.save_batch(content.preview(seed_job['plan'],seed_context)['drafts'])
   with(out/'seed-export.log').open('w')as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   context=content.read_target('maps',MAP);doc=context['value']['source_document'];cells=doc['custom_cells'];xs=[c['x']for c in cells];ys=[c['y']for c in cells];rect=[min(xs),min(ys),max(xs),max(ys)];(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   prompt='清理当前洞穴自制测试地砖。严格两项操作：cave.paint，target='+MAP+'，args={"material":"clear-custom","rect":'+json.dumps(rect)+'}；map.unmount，target='+MAP+'，args={"asset":"'+ASSET+'"}。保留地形、岩台、出口、NPC及素材库原件，不删除像素素材。不要写文件，只给整组审阅方案。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(args.replay.read_text())if args.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   wanted=[('cave.paint',dict(material='clear-custom',rect=rect)),('map.unmount',dict(asset=ASSET))];assert [(o['tool'],json.loads(o['args_json']))for o in job['plan']['operations']]==wanted;assert all(o['target']==MAP for o in job['plan']['operations']);proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts']);saved=content.read_target('maps',MAP)['value']['source_document'];assert saved['custom_cells']==[]and saved['custom_tilesets']==[];assert all(saved[k]==doc[k]for k in('terrain','upper'));assert studio.studio_assets.read(root,ASSET)['value'];(out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
  finally:studio.ROOT=original;model.ROOT=model_root
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=not bool(args.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,library_preserved=True,terrain_preserved=True,source_assets_unchanged=True,scope='Actual Codex clear-custom plus map.unmount on an already exported cave; exact proposal saved in owned copy. Pixel library remains intact. Compiled cleanup verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
