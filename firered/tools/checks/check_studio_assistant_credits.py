"""Real editor Codex staff-page proposal, including an unsaved user edit."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/credits.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-credits-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name=='credits_timeline.json':(root/'assets'/source.name).write_text(json.dumps(dict(enabled=False,commands=[])))
   elif source.name=='credits.json':shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   draft=content.read_target('credits','overview');draft['value']['pages'][3]['names']=draft['value']['pages'][3]['names'].replace('Masao Taya','USER DRAFT')
   pages=copy.deepcopy(draft['value']['pages']);pages[0]['title']=pages[0]['title'].replace('Director','Game Director');pages[0]['names']=pages[0]['names'].replace('Junichi Masuda','ALICE')
   expected=[dict(id='studio_team',title='Studio Team',names='\nBOB'),pages[1],pages[0],*pages[2:-1],dict(id='special_thanks',title='Special Thanks',names='\nCAROL')]
   prompt='编辑职员表，基于上下文中未保存的用户草稿，保留 USER DRAFT 修改及所有未要求修改的文本和空行。只返回一个 credits.replace 操作，完整 pages 列表。把原第1页的 Director 改为 Game Director、Junichi Masuda 改为 ALICE（保留空行）；交换原第1、2页；删除原来的最后一页；开头新增 title="Studio Team", names="\\nBOB" 的页面，结尾新增 title="Special Thanks", names="\\nCAROL" 的页面。新开头页的 id 用 studio_team，结尾页的 id 用 special_thanks；原有页面的 id 全部保留，不因改名或换序改变。不要写文件。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==1 and job['plan']['operations'][0]['tool']=='credits.replace'
   assert job['proposal']['drafts'][0]['value']==dict(pages=expected)
   content.save_batch(job['proposal']['drafts']);assert json.loads((root/'assets/credits.json').read_text())==expected
   (out/'expected-pages.json').write_text(json.dumps(expected,indent=2))
  finally:studio.ROOT=original
 assert (original/'assets/credits.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,pages=len(expected),scope='Actual Codex preserves unsaved user text, edits title/name, inserts two pages, deletes one and reorders two. Unchanged single credits.replace proposal saved in isolation; runtime tested separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
