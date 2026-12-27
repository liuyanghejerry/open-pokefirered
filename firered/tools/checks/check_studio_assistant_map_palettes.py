"""Actual model edits native map palettes while retaining mounted animation and source rock grids."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_cave_model as model
import studio_custom_tile_animation_fixture as fixture
from check_studio_assistant_world import hashes
MAP='Custom_Map_Palettes';CAVE='Johto_Azalea_SlowpokeWell_B1F'
def seed():return dict(operations=[*fixture.initial_plan()['operations'],*fixture.refinement(),fixture.op('map.create',MAP,template='PalletTown',width=20,height=18,fill=0x3001),fixture.op('map.mount',MAP,asset=fixture.BUNDLE),fixture.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=7,y=6)])
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;mr=model.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-map-palettes-ai-')as tmp:
  root=Path(tmp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs');subprocess.run(['git','init','-q',tmp],check=True);studio.ROOT=model.ROOT=root
  try:
   initial=seed();content.save_batch(content.preview(initial)['drafts']);context=content.read_target('maps',MAP);(out/'context.json').write_text(json.dumps(context));(out/'fixture-plan.json').write_text(json.dumps(initial));wanted=[fixture.op('map.palette',MAP,bank=0,colors={'13':'#b8d7a1','14':'#789b76'}),fixture.op('map.palette',CAVE,bank=8,colors={'1':'#b88e75','2':'#765b66'})];prompt='读取地图原生色板及当前地图，严格使用两项 map.palette 修改：'+json.dumps(wanted)+'。保留所有其他颜色、透明索引0、地图尺寸／碰撞／事件、自制三帧地砖及其素材快照，洞穴保留源地形与岩台。不要改素材库或全局原作色板，不写文件，只给整组审阅方案。';(out/'prompt.txt').write_text(prompt);originals={name:content.read_target('maps',name)['value']for name in [MAP,CAVE]};initial_hash=hashes(root);job=assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial_hash;assert [(o['tool'],o['target'],json.loads(o['args_json']))for o in job['plan']['operations']]==[(o['tool'],o['target'],json.loads(o['args_json']))for o in wanted];proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   for name in [MAP,CAVE]:
    v=content.read_target('maps',name)['value'];assert v['blocks']==originals[name]['blocks'];assert v.get('custom_tilesets',[])==originals[name].get('custom_tilesets',[])
    if name==CAVE:assert v['source_document']['terrain']==originals[name]['source_document']['terrain']and v['source_document']['upper']==originals[name]['source_document']['upper']
   (out/'plan.json').write_text(json.dumps(job['plan']))
  finally:studio.ROOT=original;model.ROOT=mr
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual two-op map-local palette patches on ordinary map with mounted animation and semantic cave; owned save, geometry/source/custom snapshot preserved. Browser/export/runtime verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
