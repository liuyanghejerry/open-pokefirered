"""Actual Codex authors lifecycle hooks for an existing browser-only map/text draft."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes
PROMPT='先读取工具，生成恰好七个操作，不写文件、不保存：1 map.create Custom_Mon_Gift，PalletTown模板，12x10，fill=12289。2-5 创建四条文本 Studio_Mon_Received="Your new friend is ready.$"、Studio_Mon_Boxed="Your friend went to the PC.$"、Studio_Mon_After="We already met.$"、Studio_Mon_Full="Make room for a friend.$"。6 script.mon-gift Studio_Mon_Gift，species EEVEE，level 25，held_item POTION，received/boxed/after/full 分别引用以上四条对应文本。7 npc.create 在 Custom_Mon_Gift，local_id LOCALID_MON_GIFT，graphics_id OBJ_EVENT_GFX_BOY，x5 y4，script Studio_Mon_Gift。保留其他内容。'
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
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial;assert len(job['plan']['operations'])==7
   assert {('maps','Custom_Mon_Gift'),('texts','Studio_Mon_Received'),('scripts','Studio_Mon_Gift'),('events','Custom_Mon_Gift')}<={(d['table'],d['id']) for d in job['proposal']['drafts']};content.save_batch(job['proposal']['drafts'])
   assert studio.read_record('scripts','Studio_Mon_Gift')['value']['stmts']['Studio_Mon_Gift'][3]==['givemon',['SPECIES_EEVEE','25','ITEM_POTION']]
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual Codex seven-operation map/texts/once-only Pokémon gift/NPC proposal saved unchanged in isolation.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
