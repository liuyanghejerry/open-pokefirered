"""Actual Codex bucket-fills a pending prefab on semantic cave source."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_cave_model as model,studio_cave_mounts as mounts
import studio_custom_tile_animation_fixture as fixture
from check_studio_assistant_world import hashes
MAP='Johto_Azalea_SlowpokeWell_B1F'
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;model_root=model.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-cave-bulk-ai-') as temp:
  root=Path(temp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));subprocess.run(['git','init','-q',temp],check=True)
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  studio.ROOT=model.ROOT=root
  try:
   seed=content.preview(dict(operations=[*fixture.initial_plan()['operations'],*fixture.refinement(),fixture.op('map.mount',MAP,asset=fixture.BUNDLE)]));record=content.read_target('maps',MAP);doc=record['value']['source_document'];x,y=next((x,y) for y,row in enumerate(doc['terrain']) for x in range(doc['width']-2) if all(row[x+i] in model.FLOORS and (x+i,y) not in mounts.ANCHORS and doc.get('props',['-'*doc['width']]*doc['height'])[y][x+i]=='-' for i in range(3)))
   record['value']=next(d['value']for d in seed['drafts']if d['table']=='maps');context=dict(record,drafts=[d for d in seed['drafts']if d['table']=='assets']);(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2));(out/'fixture-plan.json').write_text(json.dumps(dict(operations=[*fixture.initial_plan()['operations'],*fixture.refinement()])))
   wanted=dict(prefab=fixture.BUNDLE+':three_lights',mode='fill',start=[x,y])
   prompt='请使用一项 cave.stamp 对当前洞穴普通地面执行连通桶填，target='+MAP+'，args='+json.dumps(wanted)+'。使用已挂载但未保存的素材草稿，保留岩壁、水域、岩台、道具、NPC与出口，不修改源地形网格，不直接写文件，只给整组审阅方案。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   expected=[fixture.op('cave.stamp',MAP,**wanted)];assert [(o['tool'],o['target'],json.loads(o['args_json'])) for o in job['plan']['operations']]==[(o['tool'],o['target'],json.loads(o['args_json'])) for o in expected]
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];assert {(d['table'],d['id']) for d in proposal['drafts']}=={('maps',MAP),('assets',fixture.BUNDLE)}
   content.save_batch(proposal['drafts']);saved=content.read_target('maps',MAP)['value']['source_document'];assert saved['terrain']==doc['terrain'] and saved['upper']==doc['upper'] and len(saved['custom_cells'])>3;(out/'saved-source.json').write_text(json.dumps(saved,ensure_ascii=False,indent=2));(out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
  finally:studio.ROOT=original;model.ROOT=model_root
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,pending_asset_promoted=True,semantic_terrain_unchanged=True,source_assets_unchanged=True,scope='Actual Codex connected bucket-fills a pending mounted animated prefab into semantic cave, retains complete source terrain and promotes pending asset; owned save only, export/runtime verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
