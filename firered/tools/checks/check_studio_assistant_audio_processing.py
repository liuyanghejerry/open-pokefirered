"""Real Codex edits PCM and an unsaved loop while retaining runtime identities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,copy,io,json,shutil,struct,subprocess,tempfile,time,wave
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant,studio_audio_import as audio
from test_studio_audio_import import args,op
from check_studio_assistant_world import hashes

def replacement():
 out=io.BytesIO()
 with wave.open(out,'wb') as w:w.setnchannels(1);w.setsampwidth(2);w.setframerate(12000);w.writeframes(struct.pack('<h',-2400)*600)
 return base64.b64encode(out.getvalue()).decode()

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);encoded=replacement()
 with tempfile.TemporaryDirectory(prefix='studio-audio-processing-ai-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   target=root/'assets'/source.name
   if source.name=='editor':shutil.copytree(source,target)
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,target)
   else:target.symlink_to(source)
  studio.ROOT=root
  try:
   seed=dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_RUNTIME'}),op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_RUNTIME')]);content.save_batch(content.preview(seed)['drafts']);ids={r['name']:r['id'] for r in audio.library(root)['sounds']};draft=content.read_target('audio','MUS_STUDIO_RUNTIME');draft['value']['loop_start_frame']=120
   (root/'replacement.json').write_text(json.dumps(dict(wav_base64=encoded)));initial=hashes(root)
   prompt='只修改两段现有自制音频，保留标识、编号与全部引用。基于上下文未保存循环点120，使用 audio.edit 将 MUS_STUDIO_RUNTIME 裁切为原帧[40,400)，省略 loop_start_frame 迁移未保存循环；gain_percent=200、fade_in_frames=81、fade_out_frames=81。另用 audio.edit 修改 SE_STUDIO_RUNTIME：gain_percent=50、fade_out_frames=201，不裁切。恰好两个 audio.edit 操作，所有淡入淡出帧数相对于裁切后的音频，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==2 and {o['tool'] for o in job['plan']['operations']}=={'audio.edit'}
   result={(d['table'],d['id']):d for d in job['proposal']['drafts']};want=audio.edit(root,'MUS_STUDIO_RUNTIME',draft['value'],dict(start_frame=40,end_frame=400,gain_percent=200,fade_in_frames=81,fade_out_frames=81));assert result['audio','MUS_STUDIO_RUNTIME']['value']==want;assert result['audio','SE_STUDIO_RUNTIME']['value']==audio.edit(root,'SE_STUDIO_RUNTIME',audio.read(root,'SE_STUDIO_RUNTIME')['value'],dict(gain_percent=50,fade_out_frames=201))
   content.save_batch(job['proposal']['drafts']);assert {r['name']:r['id'] for r in audio.library(root)['sounds']}==ids
   assert audio.read(root,'MUS_STUDIO_RUNTIME')['value']['loop_start_frame']==80;assert studio.read_record('map-settings','PalletTown')['value']['music']=='MUS_STUDIO_RUNTIME';assert studio.read_record('species','PIKACHU')['value']['cry']=='SE_STUDIO_RUNTIME'
   (out/'seed-plan.json').write_text(json.dumps(seed,indent=2));(out/'replacement.json').write_text(json.dumps(dict(wav_base64=encoded)))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,numeric_ids_preserved=True,scope='Actual Codex processes BGM gain and fade envelopes after crop with unsaved loop migration, and SFX gain/fade; exact unchanged two-operation plan saved with stable IDs and map/cry references.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
