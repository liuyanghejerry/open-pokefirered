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
   seed=dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('audio.import','MUS_STUDIO_KEEP',**args()),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_RUNTIME'}),op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_RUNTIME')]);content.save_batch(content.preview(seed)['drafts']);keep=audio.read(root,'MUS_STUDIO_KEEP');initial=hashes(root)
   prompt='删除已保存的两段自制音频 MUS_STUDIO_RUNTIME 和 SE_STUDIO_RUNTIME。先将 PalletTown 的 music 改为 MUS_NONE，并将 PIKACHU 的 cry 改回 PIKACHU，然后用 record.remove 删除 audio:两段标识。保留 MUS_STUDIO_KEEP 及其他内容，恰好四个操作，整组预览，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,dict(drafts=[]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==4
   content.save_batch(job['proposal']['drafts'])
   assert audio.read(root,'MUS_STUDIO_RUNTIME')['value'] is None and audio.read(root,'SE_STUDIO_RUNTIME')['value'] is None
   assert not audio.wav_path(root,'MUS_STUDIO_RUNTIME').exists() and not audio.wav_path(root,'SE_STUDIO_RUNTIME').exists()
   assert audio.read(root,'MUS_STUDIO_KEEP')==keep
   assert studio.read_record('map-settings','PalletTown')['value']['music']=='MUS_NONE' and studio.read_record('species','PIKACHU')['value']['cry']=='PIKACHU'
   assert {r['name'] for r in audio.library(root)['retired']}=={'MUS_STUDIO_RUNTIME','SE_STUDIO_RUNTIME'}
   (out/'seed-plan.json').write_text(json.dumps(seed,indent=2))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,remaining_resource_unchanged=True,scope='Actual Codex migrates map music and species cry, retires both audio resources and removes WAVs using its exact unchanged four-operation proposal. Remaining audio is byte-for-byte unchanged; original project assets untouched.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
