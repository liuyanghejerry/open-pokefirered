"""Actual Codex creates a timed animation on a pending custom map tile."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
import studio_custom_tile_animation_fixture as fixture
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);p.add_argument('--context',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-custom-tile-ai-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   if a.context:context=json.loads(a.context.read_text());draft=next(d for d in context['drafts'] if d['table']=='assets' and d['id']==fixture.BUNDLE)
   else:
    draft=content.preview(fixture.initial_plan())['drafts'][0];draft['value']['tiles'][1]['pixels'][7]=13;context=dict(table='assets',id=draft['id'],value=draft['value'],revision=draft['revision'],drafts=[draft])
   (out/'fixture-plan.json').write_text(json.dumps(fixture.initial_plan()));(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   prompt='请把当前未保存素材 custom_tile_lights 的 moving 图块制作成三帧地图动画。严格只用三项操作：assets.tile-animation，tile=moving，frames=3，period=4，phase=1；assets.paint-tile-frame，tile=moving，frame=1，color=2，rect=[0,0,7,7]；assets.paint-tile-frame，tile=moving，frame=2，color=3，rect=[0,0,7,7]。target都是 custom_tile_lights。保留 moving 第0帧、static_twin 的全部手改像素和其它地砖、组合、配色。不要写文件，只给审阅方案。notes说明装入地图后播放，已有地图需重新装入以更新快照。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [(op['tool'],op['target'],json.loads(op['args_json'])) for op in job['plan']['operations']]==[(op['tool'],op['target'],json.loads(op['args_json'])) for op in fixture.refinement()];assert job['proposal']['drafts']==content.preview(job['plan'],context)['drafts']
   expected=json.loads(json.dumps(draft['value']));expected['tiles'][0].update(frames=[[1]*64,[2]*64,[3]*64],period=4,phase=1);assert job['proposal']['drafts'][0]['value']==expected
   content.save_batch(job['proposal']['drafts']);assert studio.studio_assets.read(root,fixture.BUNDLE)['value']==expected;(out/'expected.json').write_text(json.dumps(expected,ensure_ascii=False,indent=2));(out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,manual_static_pixels_preserved=True,source_assets_unchanged=True,scope='Actual Codex creates custom tile frames/timing in pending asset, preserves manual static pixels and full prefab; exact proposal saved only in owned fixture. Field mounting/runtime separately verified.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
