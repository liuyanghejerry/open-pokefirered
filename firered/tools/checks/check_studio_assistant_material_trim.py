"""Actual Codex trims native tails, mounts custom art and adds a dialogue NPC."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes
import studio_custom_tile_animation_fixture as art
ASSET='ai_trim_kit';MAP='Custom_AI_Material_Trim'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 kit=art.bundle();kit['id']=ASSET;kit['tiles'][0]['pixels']=[(i*3+i//8)%4 for i in range(64)]
 return dict(operations=[op('map.create',MAP,template='CeladonCity_DepartmentStore_Elevator',width=12,height=12,fill=12289),op('map.trim-materials',MAP),op('assets.replace',ASSET,value=kit),op('map.mount',MAP,asset=ASSET),op('map.stamp',MAP,prefab=ASSET+':three_lights',x=2,y=3),op('text.create','Studio_Trim_Hello',value='Our new materials work.$'),op('script.dialogue','Studio_Trim_Talk',text='Studio_Trim_Hello'),op('npc.create',MAP,local_id='LOCALID_TRIM_TEST',graphics_id='OBJ_EVENT_GFX_WOMAN_1',x=3,y=6,script='Studio_Trim_Talk')])
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-trim-ai-')as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   wanted=plan();prompt='读取实际内容工具，按下列八个有序操作新建地图、清理素材尾部、挂载并绘制自制素材，再绑定NPC对话。只提出方案，不写文件或保存。参数与顺序保持一致：'+json.dumps(wanted,ensure_ascii=False);(out/'prompt.txt').write_text(prompt);(out/'context.json').write_text('{}');initial=hashes(root);job=assistant.start(prompt,{})
   phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   parsed=lambda p:[(o['tool'],o['target'],json.loads(o['args_json']))for o in p['operations']]
   assert parsed(job['plan'])==parsed(wanted);proposal=content.preview(job['plan']);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   assert studio.studio_layouts.entry(root,MAP)['material_trim']['secondary_count']==0
   assert len(studio.read_map(MAP)['events']['objects'])==1
   (out/'plan.json').write_text(json.dumps(job['plan']))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,live_model_call=True,real_codex=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual eight-operation new native-template map, stable-ID material tail trim, unique custom tiles, mounting/stamping and dialogue NPC; owned group save. Browser and native rendering/animation/dialogue verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
