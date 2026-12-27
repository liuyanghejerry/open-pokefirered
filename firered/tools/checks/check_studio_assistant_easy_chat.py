"""Actual Codex creates and edits Easy Chat groups without touching native identity tables."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json','items.json','trainers.json','item_icons.json','editor/easy-chat.json','easy_chat/words.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ability-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   prompt='恰好四个操作：1 chat.group AI_VILLAGE，name=VILLAGE，words=[HELLO THERE,NICE DAY]，availability=always，hidden_words=[1]；2 record.patch easy-chat:GREETINGS path=[words,0] value=STUDIO HI；3 record.patch easy-chat:MOVE_1 path=[words,0] value=BATTLE WORD；4 record.patch easy-chat:POKEMON path=[words,0] value=FIELD MON。原位改字，不改变原始编号、其他词和其他字段。读取真实记录和工具后返回，不写文件。这些是聊天短语，不重命名实际宝可梦或战斗招式。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==4
   expected={key:studio.read_record('easy-chat',key)['value'] for key in ['GREETINGS','MOVE_1','POKEMON']}
   content.save_batch(job['proposal']['drafts'])
   for key,text in [('GREETINGS','STUDIO HI'),('MOVE_1','BATTLE WORD'),('POKEMON','FIELD MON')]:
    expected[key]['words'][0]=text;assert studio.read_record('easy-chat',key)['value']==expected[key]
   assert studio.read_record('easy-chat','AI_VILLAGE')['value']==dict(id='AI_VILLAGE',name='VILLAGE',words=['HELLO THERE','NICE DAY'],availability='always',hidden_words=[1])
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates a custom group and edits greeting/species/move phrases; unchanged four-operation plan saved to isolated overrides with native source tables unchanged.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
