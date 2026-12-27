"""Actual Codex edits typed field-move animation settings without source writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);p.add_argument('--context',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'move_anims.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import studio_animation_preview as preview
   context=json.loads(a.context.read_text());scene=context['visuals'][0]['scene'];assert scene['doubles'] and scene['species'][2:]==['PREVIEW_AI_MOUSE']*2 and scene['levels']==[15,25,40,60]
   entry=context['value']['entry'];assert context['value']['enabled'] and context['value']['labels'][entry][4][1]==8
   (out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   prompt='查看附上的真实双打动画预览及未保存内容。严格做两个 record.patch：1、move-animations:TACKLE，path='+json.dumps(['labels',entry,4,1])+'，把当前delay8改为12；2、species:PREVIEW_AI_MOUSE，path=["base_hp"]，当前80改为90。保留其它动画指令、已启用状态、角色身份、模板和图片绑定与颜色，不改训练师或预览等级。只返回审阅方案，不写文件。notes确认图中攻击者/目标站位、两个新角色及等级。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   revalidated=content.preview(job['plan'],context);assert revalidated['drafts']==job['proposal']['drafts']
   operations=job['plan']['operations'];assert len(operations)==2;changes={o['target']:json.loads(o['args_json']) for o in operations};assert all(o['tool']=='record.patch' for o in operations);assert changes=={'move-animations:TACKLE':dict(path=['labels',entry,4,1],value=12),'species:PREVIEW_AI_MOUSE':dict(path=['base_hp'],value=90)}
   assert job['visuals'][0]['kind']=='animation' and job['visuals'][0]['scene']==scene
   assert {(d['table'],d['id']) for d in job['proposal']['drafts']}=={('assets','preview_ai_mouse_art'),('species','PREVIEW_AI_MOUSE'),('move-animations','TACKLE')}
   content.save_batch(job['proposal']['drafts']);value=studio.read_record('species','PREVIEW_AI_MOUSE')['value'];assert value['base_hp']==90 and value['front_sprite'];program=studio.read_record('move-animations','TACKLE')['value'];assert program['enabled'] and program['labels'][entry][4][1]==12
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
   task=preview.start(studio,dict(id='TACKLE',value=program,**scene))
   while task['running']:time.sleep(.1);task=preview.get(task['id'])
   assert not task['error'],task['error'];assert task['result']['total_frames']==44 and task['result']['actors'][2]['max_hp']==122 and task['result']['actors'][3]['max_hp']==178
   frame=task['result']['frames'][20];(out/'native-after.png').write_bytes(preview.image(task['id'],frame));(out/'native-after.json').write_text(json.dumps(task,ensure_ascii=False,indent=2))

  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex sees pending native double preview with new actors and distinct levels, edits delay8->12 plus baseHP80->90; saves exact three-resource proposal with promoted art. Fresh native preview44frames and HP122/178 verifies saved values. Owned project only.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
