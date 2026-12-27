"""Actual Codex edits typed field-move animation settings without source writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--context',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/field-animation.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   context=json.loads(a.context.read_text());changes=dict(context['value'],hold_frames=17)
   prompt='请检查附上的真实秘传技动画预览拼图。这是未保存的室内 PIDGEY 出场，hold_frames 当前为9。请仅把停留时间改为17帧，保留其他参数和素材；用一个 record.patch，target=field-animation:overview，path=["hold_frames"]，value=17。不要写文件，只给可审阅方案。notes中确认你看到的预览场景和宝可梦。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   operations=job['plan']['operations'];assert len(operations)==1;operation=operations[0];assert operation['tool']=='record.patch' and operation['target']=='field-animation:overview';assert json.loads(operation['args_json'])==dict(path=['hold_frames'],value=17)
   assert job['visuals'][0]['kind']=='field-animation';assert job['visuals'][0]['scene']==dict(indoor=True,species='PIDGEY')
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('field-animation','overview')['value']==changes
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))

  finally:studio.ROOT=original
 assert (original/'assets/editor/field-animation.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex receives real native-engine indoor PIDGEY contact sheet and pending hold9 draft, returns exact hold17 patch, saved unchanged in owned project. Native re-preview verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
