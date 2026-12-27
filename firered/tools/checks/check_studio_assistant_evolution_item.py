"""Actual Codex creates an evolution item and references it in the same batch."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=(*studio.studio_growth.FILES,'items.json','item_icons.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-evolution-item-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','summary'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   original_growth=content.read_target('growth','PIKACHU')['value']
   prompt='创建道具 CUSTOM_AI_EVOSTONE，模板 THUNDER_STONE，显示名称 Studio Spark。然后读取 growth:PIKACHU，在保留经验曲线、招式、机器、遗传招式、教学列表的前提下，将进化分支改为唯一 EVO_ITEM 条件 ITEM_CUSTOM_AI_EVOSTONE，目标 RAICHU。恰好生成 item.create 和 growth.replace 两个操作，按这个顺序放在一个方案中；不要直接写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [o['tool'] for o in job['plan']['operations']]==['item.create','growth.replace']
   content.save_batch(job['proposal']['drafts'])
   saved=content.read_target('growth','PIKACHU')['value']
   assert saved['evolutions']==[dict(kind='EVO_ITEM',param='ITEM_CUSTOM_AI_EVOSTONE',to='RAICHU')]
   assert {k:v for k,v in saved.items() if k!='evolutions'}=={k:v for k,v in original_growth.items() if k!='evolutions'}
   assert content.read_target('items','CUSTOM_AI_EVOSTONE')['value']['behavior']=='THUNDER_STONE'

  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex two-operation item creation and evolution condition proposal saved unchanged in isolated assets; other progression fields preserved.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
