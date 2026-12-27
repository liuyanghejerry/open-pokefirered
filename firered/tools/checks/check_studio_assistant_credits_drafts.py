"""Exercise actual Codex image feedback with an unsaved linked credits workspace."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
import studio_credits_timeline_preview as preview,studio_credits_draft_fixture as fixture
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-credits-drafts-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'credits.json','credits_timeline.json','credits_playback.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   creation=content.preview(fixture.plan());value=fixture.value();record=studio.read_record('credits-timeline','overview')
   context=dict(table='credits-timeline',id='overview',value=value,revision=record['revision'],drafts=creation['drafts'])
   picture=preview.preview(studio,value,2,5,False,context)['image']
   context['visuals']=[dict(kind='credits-timeline',id='overview',value=value,index=2,tick=5,female=False,image=picture)]
   (out/'before.png').write_bytes(base64.b64decode(picture.split(',',1)[1]));(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   pages=next(d for d in creation['drafts'] if d['table']=='credits')['value']['pages'];page_index=len(pages)-1
   prompt='请看附上的片尾预览图（第3条指令，第5帧）。这是尚未保存的新地图、新宝可梦、独立换色图片和职员页组成的草稿组。仅提出两个 record.patch：1、target=credits-timeline:overview，path=["commands",2,"x"]，value=100，把图中角色向左移动；2、target=credits:overview，path=["pages",'+str(page_index)+',"names"]，value="\\nBOB"。保留其余分镜、图片颜色绑定、地图和宝可梦全部数据。不要写文件，只给可审阅方案。notes简述附图的角色颜色和背景。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts']
   actual={(op['tool'],op['target'],json.dumps(json.loads(op['args_json']),sort_keys=True)) for op in job['plan']['operations']}
   expected={('record.patch','credits-timeline:overview',json.dumps(dict(path=['commands',2,'x'],value=100),sort_keys=True)),('record.patch','credits:overview',json.dumps(dict(path=['pages',page_index,'names'],value='\nBOB'),sort_keys=True))}
   assert len(job['plan']['operations'])==2 and actual==expected
   assert {(d['table'],d['id']) for d in proposal['drafts']}=={('maps',fixture.MAP),('assets',fixture.ASSET),('species',fixture.MON),('credits','overview'),('credits-timeline','overview')}
   assert job['visuals'][0]['kind']=='credits-timeline' and job['visuals'][0]['index']==2 and job['visuals'][0]['tick']==5
   value=copy.deepcopy(value);value['commands'][2]['x']=100
   drafts=dict(drafts=proposal['drafts']);pending=[preview.preview(studio,value,i,5,False,drafts)['image'] for i in range(3)]
   content.save_batch(proposal['drafts']);saved=[preview.preview(studio,value,i,5)['image'] for i in range(3)];assert pending==saved;assert saved[2]!=picture
   assert studio.read_record('credits','overview')['value']['pages'][-1]['names']=='\nBOB'
   assert studio.read_record('species',fixture.MON)['value']['front_sprite'] and fixture.MAP in studio.map_registry()
   for i,image in enumerate(saved):(out/f'after-{i}.png').write_bytes(base64.b64decode(image.split(',',1)[1]))
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),source_unchanged=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,operations=2,linked_targets=5,draft_saved_pixels_identical=True,scope='Actual Codex receives a static credits composition of pending content, patches mon x and staff names, saves map/species/art/staff/timeline together in owned files. This does not prove browser interaction or native playback parity.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
