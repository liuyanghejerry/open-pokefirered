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
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import studio_animation_preview as preview
   context=json.loads(a.context.read_text());assert context['visuals'][0]['scene']['species']=='PREVIEW_AI_MOUSE'
   (out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   prompt='请看附上的真实引擎出场预览：PREVIEW_AI_MOUSE 是同组尚未保存的新宝可梦，使用独立换色图片。请保留图片绑定、颜色、身份、模板及其余数值，只把该宝可梦 base_hp 从80改为90。使用一个 record.patch，target=species:PREVIEW_AI_MOUSE，path=["base_hp"]，value=90。不要改秘传技参数，不写文件，只给可审阅方案。notes确认附图中的角色与场景。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   revalidated=content.preview(job['plan'],context);assert revalidated['drafts']==job['proposal']['drafts']
   operations=job['plan']['operations'];assert len(operations)==1;operation=operations[0];assert operation['tool']=='record.patch' and operation['target']=='species:PREVIEW_AI_MOUSE';assert json.loads(operation['args_json'])==dict(path=['base_hp'],value=90)
   assert job['visuals'][0]['kind']=='field-animation';assert job['visuals'][0]['scene']==dict(indoor=True,species='PREVIEW_AI_MOUSE')
   assert {(d['table'],d['id']) for d in job['proposal']['drafts']}=={('assets','preview_ai_mouse_art'),('species','PREVIEW_AI_MOUSE')}
   content.save_batch(job['proposal']['drafts']);value=studio.read_record('species','PREVIEW_AI_MOUSE')['value'];assert value['base_hp']==90 and value['front_sprite'] and value['display']=='AI MOUSE'
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
   task=preview.start(studio,dict(kind='field',id='overview',value=context['value'],indoor=True,species='PREVIEW_AI_MOUSE'))
   while task['running']:time.sleep(.1);task=preview.get(task['id'])
   assert not task['error'],task['error'];assert task['result']['actor']['max_hp']==80
   frame=task['result']['frames'][task['result']['total_frames']*2//3];(out/'native-after.png').write_bytes(preview.image(task['id'],frame));(out/'native-after.json').write_text(json.dumps(task,ensure_ascii=False,indent=2))

  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex sees native-engine new-species contact sheet and pending species/art, returns exact baseHP80->90 patch; final-reference promotion saves both new resources unchanged. Fresh native preview after save reads maxHP80 at level25. Owned project only.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
