"""Ask the actual local Codex to create a cave and its dialogue/NPC as one group."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes

MAP='Custom_AI_Independent_Cave'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 return dict(operations=[op('map.create',MAP,kind='cave',width=20,height=18),
  op('cave.paint',MAP,material='~',rect=[4,8,9,11]),op('cave.paint',MAP,material='L',points=[[3,3]]),
  op('cave.terraces',MAP,repair=True),op('cave.resize',MAP,width=22,height=20),
  op('text.create','AI_Independent_Cave_Text',value='This is our new cave.$'),
  op('script.dialogue','AI_Independent_Cave_Talk',text='AI_Independent_Cave_Text'),
  op('npc.create',MAP,local_id='LOCALID_CAVE_GUIDE',graphics_id='OBJ_EVENT_GFX_BOY',x=6,y=6,script='AI_Independent_Cave_Talk')])
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-independent-cave-ai-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   wanted=plan();prompt='读取当前工具说明，严格按下列八个有序操作制作独立新洞穴及角色对话，输出一组可预览方案。不得写文件、保存、部署或修改存档：'+json.dumps(wanted,ensure_ascii=False);(out/'prompt.txt').write_text(prompt);(out/'context.json').write_text('{}');initial=hashes(root);job=assistant.start(prompt,{})
   phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   normalize=lambda p:[(o['tool'],o['target'],json.loads(o['args_json']))for o in p['operations']]
   assert normalize(job['plan'])==normalize(wanted)
   fresh=content.preview(job['plan'],{});assert fresh['drafts']==job['proposal']['drafts'];content.save_batch(fresh['drafts'])
   saved=studio.read_map(MAP);assert saved['authoring']['document']['terrain'][3][3]=='L';assert len(saved['events']['objects'])==1;assert (saved['width'],saved['height'])==(22,20)
   (out/'plan.json').write_text(json.dumps(job['plan']));(out/'saved-map.json').write_text(json.dumps(content.read_target('maps',MAP)));(out/'saved-events.json').write_text(json.dumps(content.read_target('events',MAP)))
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual eight-operation independent cave creation, water/ladder/terraces/resize and new text/script/NPC. Atomic save and source/event reload in owned checkout; browser and native gameplay checked separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
