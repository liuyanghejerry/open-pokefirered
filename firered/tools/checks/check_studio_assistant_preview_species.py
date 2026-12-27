"""Actual Codex edits typed field-move animation settings without source writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   prompt='请先读取 species:RATTATA 的图片资源。整组创建 PREVIEW_AI_MOUSE，原生模板 RATTATA，display=AI MOUSE，base_hp=80；创建独立正面图片素材 preview_ai_mouse_art。严格用4个操作：assets.copy-resource（table=species,id=RATTATA,card=0,sprite=art），assets.recolor（palette_index=0，colors={"1":"#e521bc"}），species.create，species.bind-art（slot=front,asset=preview_ai_mouse_art,sprite=art）。不修改原角色或原素材。只返回可审阅工具方案，不写文件。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text()) if a.replay else assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   revalidated=content.preview(job['plan'],{});assert revalidated['drafts']==job['proposal']['drafts']
   operations=job['plan']['operations'];assert [o['tool'] for o in operations]==['assets.copy-resource','assets.recolor','species.create','species.bind-art']
   content.save_batch(job['proposal']['drafts']);value=studio.read_record('species','PREVIEW_AI_MOUSE')['value'];assert value['base_hp']==80 and value['template_species']=='RATTATA' and value['display']=='AI MOUSE';assert value['front_sprite']
   art=content.read_target('assets','preview_ai_mouse_art')['value'];assert art['palette'][1]=='#e521bc'
   (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))

  finally:studio.ROOT=original
 assert hashes(original)==before
 report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex copies/recolors an independent native front, creates new species/stats and binds art, saves unchanged proposal in owned project. New species preview checked separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
