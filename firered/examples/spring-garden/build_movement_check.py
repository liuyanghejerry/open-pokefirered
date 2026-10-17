"""Build a separate gardener pose check, leaving the chapter quest unchanged."""
import json,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parents[1]/'tools'))
import studio_content_tools as content
import studio_runtime_scenario

def main():
    plan=json.loads((HERE/'proposal-combined.json').read_text())
    ops=json.loads(plan['operations'][0]['args_json'])['operations']
    moves=[]
    for direction in ['up','left','right','down']:
        moves.extend([f'walk_in_place_slow_{direction}']*2 + [f'face_{direction}','delay_8'])
    moves+=['face_down','step_end']
    ops.extend([dict(action='create',table='movements',id='Studio_GardenerPoseCheck_Movement',value=moves),dict(action='create',table='scripts',id='Studio_GardenerPoseCheck',value=dict(runnable=True,gap=None,stmts={'Studio_GardenerPoseCheck':[['lock',[]],['applymovement',['STUDIO_SPRING_KEEPER','Studio_GardenerPoseCheck_Movement']],['waitmovement',['0']],['release',[]],['end',[]]]}))])
    events=next(o['value'] for o in ops if o['table']=='events' and o['id']=='Studio_AI_SpringGarden')
    next(n for n in events['objects'] if n['local_id']=='STUDIO_SPRING_KEEPER')['script']='Studio_GardenerPoseCheck'
    plan['operations'][0]['args_json']=json.dumps(dict(operations=ops),ensure_ascii=False)
    plan['summary']='Separate actual-game gardener pose verification'
    plan['notes']=['Test-only variant: garden interaction performs a four-direction pose sequence instead of the quest. Do not use as the chapter package.']
    content.preview(plan)
    observation=dict(tile=[3,4],facing='down',frame=0,frames=9,hidden=False,flip=False)
    scenario=dict(version=1,start=dict(map='Studio_AI_SpringGarden',x=3,y=5),steps=[dict(kind='assert',expect=dict(npcs={'STUDIO_SPRING_KEEPER':observation},tile=[3,5])),dict(kind='face',direction='up'),dict(kind='tap',button='A')])
    for _ in range(80):scenario['steps'] += [dict(kind='wait',frames=4),dict(kind='screenshot')]
    scenario['steps'].append(dict(kind='assert',expect=dict(npcs={'STUDIO_SPRING_KEEPER':observation},tile=[3,5],idle=True)))
    studio_runtime_scenario.validate(scenario)
    for name,v in [('proposal-movement-check.json',plan),('playthrough-movement-check.json',scenario)]: (HERE/name).write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
    print('Validated separate pose scenario and proposal.')
def verify_trace(path):
    rows=[r for r in json.loads(Path(path).read_text()) if 'state' in r]
    npcs=[r['state']['npcs']['STUDIO_SPRING_KEEPER'] for r in rows]
    assert {n['frame'] for n in npcs}==set(range(9)), 'Not all nine frames were observed'
    assert all(n['frames']==9 and n['tile']==[3,4] and not n['hidden'] for n in npcs)
    assert all(r['state']['tile']==[3,5] for r in rows), 'Player moved during pose check'
    assert all(n['flip']==(n['facing']=='right') for n in npcs)
    assert {n['facing'] for n in npcs}=={'up','down','left','right'}
    assert npcs[-1]['frame']==0 and npcs[-1]['facing']=='down'
    print('Observed all nine frames, four directions, correct east mirroring and unchanged NPC/player tiles.')

if __name__=='__main__':
    if len(sys.argv)==3 and sys.argv[1]=='--verify-trace':verify_trace(sys.argv[2])
    else:main()
