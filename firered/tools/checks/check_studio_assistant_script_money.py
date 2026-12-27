"""Actual Codex authors a full-width currency scene."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''先读取实际工具及 script_commands，生成恰好五项操作，不写文件、不保存、不修改存档：
1 map.create Custom_AI_Money，PalletTown模板，12x10，fill=12289。
2 text.create AI_Money_Approved，value=Entry approved.$
3 text.create AI_Money_Poor，value=Need 70000.$
4 script.program AI_Money_Script，stmts以下完整结构，所有参数写字符串：
AI_Money_Script: lock; faceplayer; goto_if_set FLAG_STUDIO_MONEY_DONE AI_Money_Repeat; goto_if_set FLAG_STUDIO_MONEY_REWARDED AI_Money_Check; addmoney 100000; setflag FLAG_STUDIO_MONEY_REWARDED; goto AI_Money_Check。
AI_Money_Check: showmoneybox 0 0; checkmoney 70000 FALSE; goto_if_eq VAR_RESULT 0 AI_Money_PoorBranch; removemoney 0x11170 0; msgbox AI_Money_Approved MSGBOX_DEFAULT; setflag FLAG_STUDIO_MONEY_DONE; hidemoneybox; release; end。
AI_Money_PoorBranch: msgbox AI_Money_Poor MSGBOX_DEFAULT; hidemoneybox; release; end。
AI_Money_Repeat: msgbox AI_Money_Approved MSGBOX_DEFAULT; release; end。
5 npc.create Custom_AI_Money，local_id=LOCALID_MONEY，graphics_id=OBJ_EVENT_GFX_BOY，x=5，y=4，script=AI_Money_Script。
这是一次性100000奖励与70000费用的交互；不足时不扣款，完成后不重复发钱或扣款。保留其他内容。'''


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
   assert len(job['plan']['operations'])==5
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('scripts','AI_Money_Script')['value'];commands=[row for rows in value['stmts'].values() for row in rows]
   assert ['addmoney',['100000']] in commands
   assert ['checkmoney',['70000','FALSE']] in commands
   assert ['removemoney',['0x11170','0']] in commands
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Five-operation map/text/NPC scene with a one-time 100000 reward, 70000 affordability check and hexadecimal fee; unchanged actual Codex proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
