"""Actual Codex creates and assigns an entry and turn-end healing ability in an isolated project."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('heal_locations.json',);before={n:(original/'assets'/n).read_bytes() for n in names}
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
   native=studio.studio_layouts.effective(root,'ViridianCity_PokemonCenter_1F',studio.map_info('ViridianCity_PokemonCenter_1F'));floor=native['blocks'][4*native['width']+7]
   prompt=f'创建完整的新治疗点场景，不修改既有地图。恰好五个操作：map.create 创建 Studio_AI_HealTown（PalletTown素材，12x10，fill=12289）；map.create 创建 Studio_AI_Clinic（ViridianCity_PokemonCenter_1F素材，12x10，fill={floor}）；npc.create 在 Clinic 的(7,2)创建 LOCALID_STUDIO_NURSE，OBJ_EVENT_GFX_NURSE，script=ViridianCity_PokemonCenter_1F_EventScript_Nurse；heal.location 创建 STUDIO_AI_CLINIC，value={{map:Studio_AI_HealTown,x:2,y:2,center:Studio_AI_Clinic,respawn:[4,6],healer:LOCALID_STUDIO_NURSE}}；heal.activate 把 Clinic 进入时激活此点。不写文件，不添加其他操作。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['map.create','map.create','npc.create','heal.location','heal.activate']
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('heal-locations','STUDIO_AI_CLINIC')['value'];assert value==dict(map='Studio_AI_HealTown',x=2,y=2,center='Studio_AI_Clinic',respawn=[4,6],healer='LOCALID_STUDIO_NURSE')
   binding=studio.read_record('map-bindings','Studio_AI_Clinic')['value']['on_transition'];assert studio.read_record('map-scripts',binding)['value']['stmts'][binding]==[['setrespawn',['HEAL_LOCATION_STUDIO_AI_CLINIC']],['end',[]]]
   (out/'saved-heal-location.json').write_text(json.dumps(value))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex unchanged five-operation proposal creates two maps, nurse NPC, heal/whiteout definition and entry activation. Saved in isolated assets with source unchanged; actual whiteout tested separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
