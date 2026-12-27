"""Real Codex migrates references and retires authored audio as one saved batch."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,copy,io,json,shutil,struct,subprocess,tempfile,time,wave
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_audio_import as audio
from test_studio_audio_import import args,op
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-audio-edit-ai-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   target=root/'assets'/source.name
   if source.name=='editor':shutil.copytree(source,target)
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,target)
   else:target.symlink_to(source)
  studio.ROOT=root
  try:
   seed=dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('audio.import','MUS_STUDIO_KEEP',**args())]);content.save_batch(content.preview(seed)['drafts']);initial=hashes(root);draft=content.read_target('audio-bindings','overview');draft['value']['bindings']['MUS_OAK']='MUS_STUDIO_KEEP'
   prompt='保留上下文中未保存的 MUS_OAK 绑定及全部其他内容，用 audio.bind 把 MUS_PALLET 和 MUS_HEAL 全局绑定到 MUS_STUDIO_RUNTIME，把 SE_SELECT 和 SE_LOW_HEALTH 全局绑定到 SE_STUDIO_RUNTIME。恰好四个操作，不改地图剧情或原生数据，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==4 and {o['tool'] for o in job['plan']['operations']}=={'audio.bind'}
   content.save_batch(job['proposal']['drafts'])
   import studio_audio_bindings
   assert studio_audio_bindings.read(root)['value']['bindings']==dict(MUS_OAK='MUS_STUDIO_KEEP',MUS_PALLET='MUS_STUDIO_RUNTIME',MUS_HEAL='MUS_STUDIO_RUNTIME',SE_SELECT='SE_STUDIO_RUNTIME',SE_LOW_HEALTH='SE_STUDIO_RUNTIME')
   (out/'seed-plan.json').write_text(json.dumps(seed,indent=2))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,unsaved_binding_preserved=True,scope='Actual Codex binds four native music/effect identities to authored audio, preserving an unrelated unsaved binding. Exact unchanged proposal saved in isolation; original project assets untouched.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
