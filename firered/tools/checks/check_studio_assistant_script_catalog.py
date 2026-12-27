"""Actual Codex authors a saved scene using interpreter-supported commands absent from native samples."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''先读取实际工具和 script_commands，生成恰好五个操作的方案，不写文件、不保存、不修改存档：
1 map.create Custom_AI_Catalog，PalletTown 模板，12x10，fill=12289。
2 script.program map-scripts:AI_Catalog_Entry，完整结构如下（参数都写字符串）：
AI_Catalog_Entry: setvar VAR_STUDIO_DELAY 3; setorcopyvar VAR_STUDIO_VALUE 17; setorcopyvar VAR_STUDIO_COPY VAR_STUDIO_VALUE; checkflag FLAG_STUDIO_READY; copyvar VAR_STUDIO_FLAG VAR_RESULT; call_if_gt VAR_STUDIO_COPY 10 AI_Catalog_Add; goto_if_gt VAR_STUDIO_COPY 17 AI_Catalog_Done; setvar VAR_STUDIO_BAD 1; end。
AI_Catalog_Add: addvar VAR_STUDIO_COPY 1; return。
AI_Catalog_Done: addmoney 1000 0; getgamestat VAR_STUDIO_STAT GAME_STAT_SAVED_GAME; delayvar VAR_STUDIO_DELAY; fadeout（零参数）; fadescreen FADE_FROM_BLACK; setflag FLAG_STUDIO_ENTRY_DONE; end。
3 map.bind-script Custom_AI_Catalog，tag=on_resume，script=AI_Catalog_Entry。
4 script.program AI_Catalog_Npc，完整结构：setmonmove 0 0 MOVE_TACKLE; checkflag FLAG_STUDIO_READY; copyvar VAR_STUDIO_NPC_FLAG VAR_RESULT; setflag FLAG_STUDIO_NPC_DONE; end。
5 npc.create Custom_AI_Catalog，local_id=LOCALID_CATALOG，graphics_id=OBJ_EVENT_GFX_BOY，x=5，y=4，script=AI_Catalog_Npc。保留其他内容。'''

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
   entry=studio.read_record('map-scripts','AI_Catalog_Entry')['value'];npc=studio.read_record('scripts','AI_Catalog_Npc')['value'];used={op for value in (entry,npc) for rows in value['stmts'].values() for op,args in rows}
   assert set(studio.studio_script_flow.UNSAMPLED_FORMS)<=used,used
   assert entry['stmts']['AI_Catalog_Entry'][1:3]==[['setorcopyvar',['VAR_STUDIO_VALUE','17']],['setorcopyvar',['VAR_STUDIO_COPY','VAR_STUDIO_VALUE']]]
  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Five-operation map/entry script/NPC scene uses all nine formerly omitted supported commands; unchanged actual Codex proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
