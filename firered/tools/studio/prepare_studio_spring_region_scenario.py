import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from pathlib import Path
import argparse
import studio_content_tools as content
import studio_authoring as authoring
parser=argparse.ArgumentParser(description='Prepare read-only region assertions for the real Spring chapter proposal')
parser.add_argument('--evidence-dir',required=True)
args=parser.parse_args()
p=Path(args.evidence_dir)
plan=json.loads((p/'proposal.json').read_text())
context=json.loads((p/'context.json').read_text())
preview=content.preview(plan,context)
draft=next(d for d in preview['drafts'] if d['table']=='project' and d['id']=='content')
ops=draft['value']['operations']
assert ops[:len(context['value']['operations'])]==context['value']['operations'], 'Prior chapter changed'
state=authoring.plan(ops,with_state=True)['state']
atlas=state['world_map']
region=next(r for r in atlas['regions'] if r['id']=='spring')
path=next(l for l in region['locations'] if 'Studio_AI_SpringPath' in l['maps'])
garden=next(l for l in region['locations'] if 'Studio_AI_SpringGarden' in l['maps'])
assert garden['fly']==dict(enabled=True,map='Studio_AI_SpringGarden',x=3,y=5,flag='FLAG_STUDIO_SPRING_DONE')
s=json.load(open('firered/examples/ai-map-local-movement/scenario.json'))
s['start']['bag']={'POTION':3,'TOWN_MAP':1}
for step in s['steps']:
 e=step.get('expect',{})
 if e.get('map')=='Studio_AI_SpringPath':e.update(world_region='spring',map_section=path['id'])
 if e.get('map')=='Studio_AI_SpringGarden':e.update(world_region='spring',map_section=garden['id'])
 if 'FLAG_STUDIO_SPRING_DONE' in e.get('flags',{}):e['fly_unlocked']={garden['id']:e['flags']['FLAG_STUDIO_SPRING_DONE']}
def tap(button,wait=30):return [{'kind':'tap','button':button},{'kind':'wait','frames':wait}]
# Ordinary START/BAG inputs; TOWN_MAP is a starting test-fixture key item.
menu=tap('Start',120)+tap('Down')+tap('Down')+tap('A',120)+[{'kind':'assert','expect':{'menu':'Bag'}}]+tap('Left',120)+tap('A')+tap('A',120)+[{'kind':'assert','expect':{'menu':'TownMap','menu_region':'spring','world_region':'spring','map_section':garden['id'],'fly_unlocked':{garden['id']:False}}},{'kind':'screenshot'}]+tap('A')+[{'kind':'assert','expect':{'map':'Studio_AI_SpringGarden','menu':'TownMap'}}]+tap('B')+tap('B')+[{'kind':'assert','expect':{'idle':True}}]
# After first arrival and reload, before engaging the keeper.
pos=next(i for i,t in enumerate(s['steps']) if t['kind']=='face')
s['steps'][pos:pos]=menu
s['steps'].append({'kind':'assert','expect':{'world_region':'spring','map_section':garden['id'],'fly_unlocked':{garden['id']:True}}})
(p/'scenario.json').write_text(json.dumps(s,ensure_ascii=False,indent=2)+'\n')
print('Prepared',len(s['steps']),'steps; locations',path['id'],garden['id'])
