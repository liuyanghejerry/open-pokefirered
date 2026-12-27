"""Actual Codex creates free-form cutaway art and binds fixed/animated frames."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=hashes(original)
 bundle=dict(version=1,id='credits_custom',name='Custom Cutaway',palette=['#000000','#12abcd','#fedcba','#e87654']+['#000000']*12,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='wide',name='Wide',width=17,height=9,fps=6,frames=[[0]+[i]*152 for i in (1,2,3)])])
 cfg=dict(enabled=True,commands=[copy.deepcopy(studio.studio_credits_timeline.TEMPLATES[k]) for k in ('map','mon','closing')]);cfg['commands'][0]['y']=9;cfg['commands'][2]['wait']=True
 expected=copy.deepcopy(cfg);expected['commands'][1].update(sprite='asset:credits_custom/wide',frame=-1,layers=[dict(sprite='asset:credits_custom/wide',x=140,y=50,scale=200,replace=False,frame=1)])
 with tempfile.TemporaryDirectory(prefix='studio-credits-pixels-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   target=root/'assets'/source.name
   if source.name=='editor':shutil.copytree(source,target)
   elif source.name=='credits_timeline.json':shutil.copy2(source,target)
   else:target.symlink_to(source)
  studio.ROOT=root
  try:
   draft=content.read_target('credits-timeline','overview');draft['value']=cfg
   prompt='创建独立的片尾自制像素精灵并绑定时间线，保留上下文未保存的地图 y=9 及其他未要求修改的参数。只返回 assets.replace(target=credits_custom) 与 credits.timeline(target=overview) 两个操作，不写文件。素材集完整字段 version=1,id=credits_custom,name=Custom Cutaway,palette=[#000000,#12abcd,#fedcba,#e87654，再补12个#000000]，tiles/metatiles/prefabs为空数组。sprites只有一个：id=wide,name=Wide,width=17,height=9,fps=6,frames为3个153像素索引数组，每帧首像素0，其余152个像素分别为1、2、3。时间线原mon的sprite改为asset:credits_custom/wide、frame=-1（自动动画）；layers完整设为[{sprite:asset:credits_custom/wide,x:140,y:50,scale:200,replace:false,frame:1}]。保留时间线所有其余字段及指令。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   drafts={(d['table'],d['id']):d for d in job['proposal']['drafts']};assert len(job['plan']['operations'])==2;assert drafts['assets','credits_custom']['value']==bundle;assert drafts['credits-timeline','overview']['value']==expected
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('credits-timeline','overview')['value']==expected;assert studio.studio_assets.read(root,'credits_custom')['value']==bundle
   (out/'expected-bundle.json').write_text(json.dumps(bundle));(out/'expected-timeline.json').write_text(json.dumps(expected))
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates an arbitrary 17x9 three-frame sprite, uses automatic animation and a fixed second-frame overlay, preserves unsaved map context, and saves unchanged two-operation proposal in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
