"""Actual Codex authors an editable door kit and a reciprocal two-map scene."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes
ASSET='ai_door_kit';OUTSIDE='Custom_AI_Door_Outside';INSIDE='Custom_AI_Door_Inside'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 operations=[op('assets.copy-door',ASSET,map='PalletTown',block=1699),op('assets.recolor',ASSET,palette_index=1,colors={'6':'#b833dd'}),op('assets.bind-door',ASSET,metatile='metatile_0',frames=['opening_0','opening_1','opening_2'],sliding=False)]
 for name in (OUTSIDE,INSIDE):operations.extend([op('map.create',name,template='PalletTown',width=16,height=14,fill=12289),op('map.mount',name,asset=ASSET),op('map.stamp',name,prefab=ASSET+':closed',x=7,y=6)])
 operations.append(op('warp.connect',OUTSIDE,destination=INSIDE,x=7,y=6,dest_x=7,dest_y=6))
 return dict(operations=operations)
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-door-ai-')as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',temp],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   wanted=plan();prompt='读取实际内容工具，按下列十个有序操作创建门动画素材与双向入口测试场景，只提出整组方案，不写文件或保存。关闭门和三个开门预制件保留，颜色修改只改附加调色板1的索引6。参数与顺序保持一致：'+json.dumps(wanted,ensure_ascii=False);(out/'prompt.txt').write_text(prompt);(out/'context.json').write_text('{}');initial=hashes(root);job=assistant.start(prompt,{})
   phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   parsed=lambda p:[(o['tool'],o['target'],json.loads(o['args_json']))for o in p['operations']]
   assert parsed(job['plan'])==parsed(wanted);proposal=content.preview(job['plan']);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   for name in (OUTSIDE,INSIDE):assert len(studio.studio_layouts.entry(root,name)['graphics']['doors'])==1
   (out/'plan.json').write_text(json.dumps(job['plan']))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,live_model_call=True,real_codex=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual ten-operation native door copy/recolor/local binding, two authored maps with independent door snapshots and reciprocal warps; owned group save. Manual browser and actual native door traversal verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
