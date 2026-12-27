"""Actual Codex edits typed field-move animation settings without source writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'credits_timeline.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import copy,studio_credits_camera_fixture as fixture
   expected=fixture.value();expected['commands'][0]['ground_speed']=3
   base=copy.deepcopy(expected);base['commands'][0]['camera']=[];base['commands'][3]['camera']=[]
   record=studio.read_record('credits-timeline','overview');context=dict(table='credits-timeline',id='overview',value=base,revision=record['revision'],drafts=[dict(table='credits-timeline',id='overview',value=base,revision=record['revision'])])
   prompt='为当前未保存片尾时间线加入分段镜头，用一个 credits.timeline 完整值操作。仅修改第1条和第4条地图指令的 camera 字段，其余所有数据保持不变，尤其第1条 ground_speed=3。camera分别原样设为：第1条 '+json.dumps(expected['commands'][0]['camera'])+'；第4条 '+json.dumps(expected['commands'][3]['camera'])+'。frame表示进入这个地图镜头后累计帧，cx/cy为原生世界像素中心，zoom为百分比。不要写文件，只给审阅方案。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   revalidated=content.preview(job['plan'],context);assert revalidated['drafts']==job['proposal']['drafts']
   operations=job['plan']['operations'];assert len(operations)==1 and operations[0]['tool']=='credits.timeline' and json.loads(operations[0]['args_json'])==expected
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('credits-timeline','overview')['value']==expected
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2));(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))

  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex adds two camera-keyframe tracks to a pending timeline while preserving manual ground_speed3 and all other commands; exact plan saved in owned files with source hashes unchanged.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
