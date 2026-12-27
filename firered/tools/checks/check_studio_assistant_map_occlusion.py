"""Actual model fixes the selected metatile property and refreshes both snapshots."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_cave_model as model
import studio_map_occlusion_fixture as fixture
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;model_root=model.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-occlusion-ai-')as temp:
  root=Path(temp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));subprocess.run(['git','init','-q',temp],check=True)
  (root/'docs').symlink_to(original/'docs');shutil.copytree(original/'crates',root/'crates')
  studio.ROOT=model.ROOT=root
  try:
   plan,positions=fixture.seed();content.save_batch(content.preview(plan)['drafts']);(out/'fixture-plan.json').write_text(json.dumps(plan,ensure_ascii=False));(out/'positions.json').write_text(json.dumps(positions));context=content.read_target('assets',fixture.BUNDLE);(out/'context.json').write_text(json.dumps(context,ensure_ascii=False));wanted=fixture.refinement()
   prompt='修复测试场景的上层遮挡。严格三项操作：assets.metatile-properties，target=occlusion_probe，args={"metatiles":["normal"],"changes":{"layer":0}}；map.mount，target=Custom_Occlusion，args={"asset":"occlusion_probe"}；map.mount，target=Johto_Azalea_SlowpokeWell_B1F，args={"asset":"occlusion_probe"}。保留所有像素、翻转、碰撞、其他元瓦片属性及NPC和源岩层；读取当前资源再给整组审阅方案，不写文件。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);assert [(o['tool'],o['target'],json.loads(o['args_json']))for o in job['plan']['operations']]==[(o['tool'],o['target'],json.loads(o['args_json']))for o in wanted['operations']]
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts']);(out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False));assert content.read_target('assets',fixture.BUNDLE)['value']['metatiles'][0]['layer']==0
  finally:studio.ROOT=original;model.ROOT=model_root
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Exact real three-op metatile layer edit plus ordinary/source snapshot refresh; owned initial diagnostic scene and save. Runtime and browser verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
