"""Actual Codex authors lifecycle hooks for an existing browser-only map/text draft."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes
PROMPT='先读取工具和资源标识，生成恰好四个操作，不写文件、不保存：1 map.create Custom_Operand_Test，PalletTown模板，12x10，fill=12289。2 item.create STUDIO_OPERAND_TOKEN，POTION模板，changes={display:"CHECK TOKEN",heal:35,description:"Restores 35 HP."}。3 script.program Studio_Operand_Gift，根标签同名，指令依次为 giveitem ITEM_STUDIO_OPERAND_TOKEN 1；setvar VAR_STUDIO_OPERAND_DONE 1；end。4 npc.create 在 Custom_Operand_Test，local_id=LOCALID_OPERAND，graphics_id=OBJ_EVENT_GFX_BOY，x=5，y=4，script=Studio_Operand_Gift。指令参数都写字符串，使用同组新道具的准确符号。'
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-ai-operands-') as tmp:
  repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates')
  (root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in ('items.json','item_icons.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   context=dict(drafts=[]);(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2));initial=hashes(root);(out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,context);phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial;assert len(job['plan']['operations'])==4
   assert {('maps','Custom_Operand_Test'),('items','STUDIO_OPERAND_TOKEN'),('scripts','Studio_Operand_Gift'),('events','Custom_Operand_Test')}<={(d['table'],d['id']) for d in job['proposal']['drafts']};content.save_batch(job['proposal']['drafts'])
   assert studio.read_record('scripts','Studio_Operand_Gift')['value']['stmts']['Studio_Operand_Gift'][0][1][0]=='ITEM_STUDIO_OPERAND_TOKEN'
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual Codex four-operation map/new item/typed script/NPC proposal passes symbolic validation and saves unchanged in isolation.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
