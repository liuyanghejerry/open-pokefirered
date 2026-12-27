"""Actual Codex creates an authored map, move, species, item and new-game configuration in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--story',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json','items.json','trainers.json','item_icons.json','editor/new-game.json',*studio.studio_species.FILES);before={n:(original/'assets'/n).read_bytes() for n in names}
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
   prompt='恰好五个操作依次创建并连接：1 map.create Custom_AI_Start，PalletTown模板，12x10，fill=12289；2 species.create AI_START_MON，RATTATA模板，display=FIRST MON；3 move.create AI_START_MOVE，TACKLE模板，display=FIRST STRIKE，power=45；4 item.create AI_START_SUPPLY，POTION模板，display=START SUPPLY，heal=35，description=Restores 35 HP.；5 new-game.configure overview，先读取完整默认配置，enabled=true，intro=skip，identity={name:LEAF,rival:GARY,female:true}，spawn={map:Custom_AI_Start,x:3,y:3,facing:left}，money=4321，coins=17，party=[{species:AI_START_MON,level:8,moves:[AI_START_MOVE],held_item:POTION}]，bag=[{item:AI_START_SUPPLY,quantity:3},{item:TM27,quantity:2},{item:TM_CASE,quantity:7}]，pc_items=[{item:POTION,quantity:5}]。不写文件，不修改任何存档。读取实际工具及模板，保留无关字段。'
   if args.story:prompt+=' 最后一个配置还必须含 story={flags:[{name:FLAG_SYS_POKEDEX_GET,value:true},{name:FLAG_SYS_POKEMON_GET,value:true},{name:FLAG_SYS_B_DASH,value:true},{name:FLAG_STUDIO_READY,value:true}],vars:[{name:VAR_STARTER_MON,value:1},{name:VAR_STUDIO_CHAPTER,value:23}]}。读取开局 choices 校验原生标识。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==5
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('new-game','overview')['value'];assert value['enabled'] and value['intro']=='skip' and value['spawn']==dict(map='Custom_AI_Start',x=3,y=3,facing='left')
   assert value['party']==[dict(species='AI_START_MON',level=8,moves=['AI_START_MOVE'],held_item='POTION')]
   assert value['money']==4321 and value['coins']==17 and value['identity']==dict(name='LEAF',rival='GARY',female=True)
   assert value['bag']==[dict(item='AI_START_SUPPLY',quantity=3),dict(item='TM27',quantity=2),dict(item='TM_CASE',quantity=7)] and value['pc_items']==[dict(item='POTION',quantity=5)]
   if args.story:
    assert value['story']==dict(flags=[dict(name=n,value=True) for n in ['FLAG_SYS_POKEDEX_GET','FLAG_SYS_POKEMON_GET','FLAG_SYS_B_DASH','FLAG_STUDIO_READY']],vars=[dict(name='VAR_STARTER_MON',value=1),dict(name='VAR_STUDIO_CHAPTER',value=23)])
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,initial_story_verified=args.story,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates map/species/move/item and configures a linked NEW GAME; unchanged five-operation proposal saved in isolation, no user saves.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
