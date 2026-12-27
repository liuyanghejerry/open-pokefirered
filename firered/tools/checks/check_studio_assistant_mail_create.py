"""Actual Codex creates a mail template and binds a trade in one proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('ingame_trades.json','ingame_trade_mail.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-mail-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets/editor')
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   prompt='使用 mail.create 新建邮件模板编号 1，九段正文依次为 HELLO、A、B、C、D、E、F、G、H。随后用 record.patch 把 trades:8 的 held_item 改为 FAB_MAIL、mail_num 改为 1。整组恰好三个操作，其他内容不变，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==3
   content.save_batch(job['proposal']['drafts'])
   assert studio.read_record('trade-mail','1')['value']==dict(words=['HELLO','A','B','C','D','E','F','G','H'])
   expected=json.loads(before['ingame_trades.json']);expected['trades']['8'].update(held_item='FAB_MAIL',mail_num=1)
   assert json.loads((root/'assets/ingame_trades.json').read_text())==expected
   assert studio.read_record('trade-mail','0')['value']==json.loads(before['ingame_trade_mail.json'])['0']
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual mail.create plus two trade patches saved as one unmodified AI proposal. Native template, other trade fields and source assets unchanged.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
