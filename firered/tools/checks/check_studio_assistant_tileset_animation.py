"""Actual Codex refines pending native terrain animation and saves exact proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-map-animation-ai-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   op=lambda tool,**args:dict(tool=tool,target='ai_flower_animation',args_json=json.dumps(args));creation=dict(operations=[op('assets.copy-tileset-animation',slot='general/Flower')]);draft=content.preview(creation)['drafts'][0];draft['value']['sprites'][0]['frames'][0][7]=13
   context=dict(table='assets',id=draft['id'],value=draft['value'],revision=draft['revision'],drafts=[draft]);(out/'fixture-plan.json').write_text(json.dumps(creation));(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   prompt='请精修当前尚未保存的花朵地图动画 ai_flower_animation。只用两项工具操作：assets.paint-sprite，sprite=animation，frame=1，color=14，rect=[2,3,4,5]；随后 assets.bind-tileset-animation，slot=general/Flower，sprite=animation。target都是 ai_flower_animation。保留第0帧索引7已手改为13的像素、其余帧、全部配色及元数据。不写文件，只返回可审阅方案。notes说明游戏保留地图调色板和原生节奏，编辑器配色与FPS仅预览。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [v['tool'] for v in job['plan']['operations']]==['assets.paint-sprite','assets.bind-tileset-animation'];assert job['proposal']['drafts']==content.preview(job['plan'],context)['drafts']
   expected=json.loads(json.dumps(draft['value']));expected['tileset_animations']={'general/Flower':'animation'}
   for y in range(3,6):
    for x in range(2,5):expected['sprites'][0]['frames'][1][y*16+x]=14
   assert len(job['proposal']['drafts'])==1 and job['proposal']['drafts'][0]['value']==expected
   content.save_batch(job['proposal']['drafts']);assert studio.studio_assets.read(root,draft['id'])['value']==expected
   (out/'expected.json').write_text(json.dumps(expected,ensure_ascii=False,indent=2));(out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,manual_pixel_preserved=True,source_assets_unchanged=True,scope='Actual Codex indexed frame paint and global Flower binding; exact pending edit group saved only in owned fixture. Runtime and browser verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
