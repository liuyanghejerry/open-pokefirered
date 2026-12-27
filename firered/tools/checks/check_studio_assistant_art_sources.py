"""Actual assistant chooses native artwork from user-facing catalog labels."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--result',type=Path);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/tilesets.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-ai-art-sources-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   prompt='先用 python3 firered/tools/studio_content_tools.py art-sources 查询可复制原图目录。为“物品 PC 背景”创建 ai_source_pc，为“宝可梦摘要图块组”创建 ai_source_summary。每份只复制一次，再将主调色板索引 1 改为 #2468ac；暂不绑定、不保存、不写文件。返回按此顺序排列的四个工具操作。资源类别和标识从目录确认，不将图片文件路径当作 slot。'
   (out/'prompt.txt').write_text(prompt)
   if args.result:
    job=json.loads(args.result.read_text());assert job['kind']=='codex' and not job['running']
   else:
    job=assistant.start(prompt,{});phase=None
    while job['running']:
     if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
     time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   ops=job['plan']['operations'];assert len(ops)==4
   for target,tool,slot in [('ai_source_pc','assets.copy-screen','item_pc_bg'),('ai_source_summary','assets.copy-ui-tiles','summary')]:
    own=[v for v in ops if v['target']==target]
    assert [v['tool'] for v in own]==[tool,'assets.recolor']
    assert json.loads(own[0]['args_json'])['slot']==slot
   content.save_batch(job['proposal']['drafts'])
   for id in ('ai_source_pc','ai_source_summary'):
    b=content.read_target('assets',id)['value'];assert b['palette'][1]=='#2468ac';(out/(id+'.json')).write_text(json.dumps(b))
  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,generation_result=str(args.result) if args.result else str(out/'result.json'),replayed_saved_proposal=bool(args.result),proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex selects correct copy tools and source IDs from task labels; four-operation copy/recolor plan saved unchanged in isolated assets. Does not assert command trace or skill selection.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
