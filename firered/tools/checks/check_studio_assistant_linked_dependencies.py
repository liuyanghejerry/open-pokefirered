"""Actual Codex continues a staged scene with one placement operation and a complete new-record group."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
import studio_linked_scene_fixture as fixture
from check_studio_assistant_script_catalog import hashes
PROMPT='''先读取工具和当前未保存上下文。用户已搭建 Custom_Linked_Scene，包括入场脚本、新道具赠送、训练师及其新宝可梦和招式。现在只用恰好一个 region.place 操作，把该地图放入 kanto，x=4000，y=-20；不重建其他内容、不改连接或原生地图位置、不写文件或保存。生成可应用方案，由编辑器带入必要依赖。'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);native_before={n:(original/'assets'/n).read_bytes() for n in (*studio.studio_species.FILES,'items.json','move_anims.json','trainers.json','item_icons.json')}
 with tempfile.TemporaryDirectory(prefix='studio-ai-linked-') as tmp:
  repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','move_anims.json','trainers.json','item_icons.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   staged=content.preview(fixture.plan());context=dict(drafts=staged['drafts']);(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2));initial=hashes(root);(out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,context);phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial;assert len(job['plan']['operations'])==1 and job['plan']['operations'][0]['tool']=='region.place'
   promoted={(d['table'],d['id']) for d in job['proposal']['drafts']};assert promoted=={(d['table'],d['id']) for d in staged['drafts']}|{('regions','overview')}
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('map-bindings',fixture.MAP)['value']['on_resume']==fixture.ENTRY
  finally:studio.ROOT=original
 assert before==hashes(original);assert all((original/'assets'/n).read_bytes()==raw for n,raw in native_before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual Codex one-operation placement on user-like unsaved entry/gift/trainer/custom-species/move/item scene; required new records promoted and unchanged model proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
