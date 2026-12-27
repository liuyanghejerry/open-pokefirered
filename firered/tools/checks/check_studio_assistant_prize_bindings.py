"""Actual Codex edits three native named records; test saves are isolated."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json','items.json','trainers.json','item_icons.json','prizes.json');before={n:(original/'assets'/n).read_bytes() for n in names}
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
   prompt='用恰好10项操作创建完整奖品大厅：1 map.create Custom_AI_PrizeHall，template=PalletTown，10x8，fill=0x3001；2 text.create AI_Prize_Closed，value=The counter is closed.$；3 script.dialogue AI_Prize_Fallback，text=AI_Prize_Closed；4-6 npc.create 同新地图，local_id分别为LOCALID_PRIZE_MONS/LOCALID_PRIZE_ITEMS/LOCALID_PRIZE_TMS，graphics_id=OBJ_EVENT_GFX_GENTLEMAN，坐标分别(3,3)/(5,3)/(7,3)，script都为AI_Prize_Fallback；7 prizes.replace 新地图，mons={RATTATA:{coins:50,level:12}},items={POTION:20},tms={TM13:70},order={mons:[RATTATA],items:[POTION],tms:[TM13]}；8-10 npc.bind-prize 新地图，三个local_id分别kind=mons/items/tms。使用当前工具，不写文件，不生成图片。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==10
   content.save_batch(job['proposal']['drafts'])
   key='Custom_AI_PrizeHall';r=studio.read_record('prizes',key)['value'];assert r['mons']=={'RATTATA':dict(coins=50,level=12)} and r['items']=={'POTION':20} and r['tms']=={'TM13':70}
   e=studio.read_record('events',key)['value'];assert [n['prize_counter'] for n in e['objects']]==['mons','items','tms'];assert all(n['script']=='AI_Prize_Fallback' for n in e['objects'])
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates a custom map, fallback dialogue, three NPCs, prize config and three explicit counter bindings; unchanged ten-operation plan saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
