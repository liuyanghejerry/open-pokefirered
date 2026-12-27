"""Actual Codex creates and independently places a new map."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''先读取实际工具及 regions:overview，生成恰好两个操作，不写文件、不保存、不修改存档：
1 map.create Custom_AI_Placed，PalletTown模板，12x10，fill=12289。
2 region.place，target=Custom_AI_Placed，args={region:kanto,x:4000,y:-20}。
只在区域总览放置地图，不创建连接或入口；保留全部原生地图位置、区域、连接和其他内容。'''


def hashes(root):
 return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for folder in ('editor','scripts','text') for p in (root/'assets'/folder).rglob('*') if p.is_file()}
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-ai-catalog-') as tmp:
  repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root);(out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   assert len(job['plan']['operations'])==2
   content.save_batch(job['proposal']['drafts'])
   value=content.read_target('regions','overview')['value'];region=next(r for r in value['regions'] if r['id']=='kanto');assert region['positions']['Custom_AI_Placed']==dict(x=4000,y=-20)
   assert value['links']==next(d for d in job['proposal']['drafts'] if d['table']=='regions')['before']['links']
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates and independently places a map, without adding links/warps; unchanged two-operation proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
