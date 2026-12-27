"""Actual Codex jointly edits stable staff resources and an active timeline."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--pokemon',action='store_true');p.add_argument('--composition',action='store_true');a=p.parse_args();a.pokemon=a.pokemon or a.composition;out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;sources=[original/'assets/credits.json',original/'assets/credits_timeline.json'];before={p:p.read_bytes() for p in sources}
 reference=json.loads((original/('assets/credits_timeline.json' if a.pokemon else 'examples/studio-credits-identities/reference-timeline.json')).read_text());reference['enabled']=True
 with tempfile.TemporaryDirectory(prefix='studio-credit-timeline-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('credits.json','credits_timeline.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   draft=content.read_target('credits-timeline','overview');draft['value']=copy.deepcopy(reference);draft['value']['commands'][0]['y']=106
   pages=content.read_target('credits','overview')['value']['pages'];expected_pages=copy.deepcopy(pages)
   expected_pages[0]['names']=expected_pages[0]['names'].replace('Junichi Masuda','ALICE');expected_pages=[p for p in expected_pages if p['id']!='native_041'];expected_pages.append(dict(id='studio_team',title='Studio Team',names='\nBOB'))
   expected=copy.deepcopy(draft['value']);expected['commands'][0]['x']=12
   first_mon=next(c for c in expected['commands'] if c['kind']=='mon');first_mon['scale_from']=120;first_mon['scale_to']=100
   expected['commands']=[c for c in expected['commands'] if c.get('page')!='native_041'];at=next(i for i,c in enumerate(expected['commands']) if c['kind']=='closing' and c['screen']=='copyright')
   expected['commands'][at:at]=[dict(kind='staff',page='studio_team',duration=90,fade_in=0,fade_out=0),dict(kind='legacy',page='native_000',duration=60,fade_in=0,fade_out=0)];expected['commands'][-1]['duration']=0
   prompt='基于上下文未保存的整条片尾时间线，保留所有未要求修改的指令和参数（尤其第一个镜头的 y=106），启用时间线。请只返回2个操作：credits.replace 和 credits.timeline，完整值。将 native_000 页的 Junichi Masuda 改为 ALICE，保留空行和 id；删除 native_041 页，并从时间线移除对此页的所有引用；在页面库末尾新增 id=studio_team,title=Studio Team,names="\\nBOB"。时间线第一个地图镜头的 x 改为12；第一条 mon 的 scale_from 改为120、scale_to为100。版权 closing 之前依次插入 staff(page=studio_team,duration=90,fade_in=0,fade_out=0) 和 legacy(page=native_000,duration=60,fade_in=0,fade_out=0)。末尾按键等待 duration 改为0，其他字段保持原值。不要写文件。'
   if a.pokemon:
    first_mon.update(sprite='species:PIKACHU',cry_species='PIKACHU',cry_frame=12)
    prompt+=' 另把第一条 mon 的 sprite 设为 species:PIKACHU，cry_species 为 PIKACHU，cry_frame 为12；使用宝可梦绑定正面图并在该指令第12帧播放叫声。保留其他叫声配置。'
   if a.composition:
    first_mon.update(ring_mode='affine',ring_affine_from=32,ring_affine_to=256,layers=[dict(sprite='charizard_1',x=116,y=36,scale=100,replace=False),dict(sprite='species:VENUSAUR',x=120,y=48,scale=80,replace=True)])
    prompt+=' 第一条 mon 还需 ring_mode=affine、ring_affine_from=32、ring_affine_to=256，layers 完整设为 [{"sprite":"charizard_1","x":116,"y":36,"scale":100,"replace":false},{"sprite":"species:VENUSAUR","x":120,"y":48,"scale":80,"replace":true}]，保留其他分镜的图层。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   assert len(job['plan']['operations'])==2 and {o['tool'] for o in job['plan']['operations']}=={'credits.replace','credits.timeline'}
   drafts={(d['table'],d['id']):d for d in job['proposal']['drafts']};assert drafts['credits','overview']['value']==dict(pages=expected_pages);assert drafts['credits-timeline','overview']['value']==expected
   content.save_batch(job['proposal']['drafts']);assert json.loads((root/'assets/credits.json').read_text())==expected_pages;assert json.loads((root/'assets/credits_timeline.json').read_text())==expected
   (out/'expected-pages.json').write_text(json.dumps(expected_pages,indent=2));(out/'expected-timeline.json').write_text(json.dumps(expected,indent=2))
  finally:studio.ROOT=original
 assert all(p.read_bytes()==raw for p,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,commands=len(expected['commands']),scope='Real Codex keeps unsaved camera Y, edits map X and mon zoom, renames a stable staff page, deletes a referenced page with matching timeline migration, adds a page/staff stage and legacy stage, and configures final indefinite wait. Exact unchanged two-operation proposal saved atomically in isolation; runtime separate.')
 if a.pokemon:report.update(species_front='PIKACHU',cry_species='PIKACHU',cry_frame=12,scope=report['scope']+' Includes species-bound front art and a non-ducking delayed cry cue.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
